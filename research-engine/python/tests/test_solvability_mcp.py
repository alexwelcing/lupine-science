"""Tests for tools/solvability/mcp_server.py.

A synthetic mini Rhizo tree, ledger ontology and registry directory are
built under tmp_path, and the Engine is given a pre-built Catalog (set on
``engine.__dict__['catalog']`` so the cached property never scans). The
tests cover initialize version negotiation, tools/list, tools/call for every
tool, notifications (no response), JSON-RPC error codes (-32601, -32602,
-32700, -32600, -32603) and the stdio loop, including malformed messages
that must not end the server.
"""

from __future__ import annotations

import hashlib
import io
import json
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.engine import Engine  # noqa: E402
from tools.solvability.mcp_server import (  # noqa: E402
    PROTOCOL_VERSIONS,
    SERVER_INFO,
    TOOLS,
    handle,
    serve,
)
from tools.solvability.model import Resource  # noqa: E402
from tools.solvability.sources import LEDGER_ONTOLOGY, LEDGER_PROVENANCE, SourceSet  # noqa: E402

EXPECTED_TOOLS = {
    "check_readiness",
    "search_terms",
    "get_term",
    "check_answerable",
    "list_questions",
    "assess_question",
    "explain_blockers",
    "query_catalog",
    "coverage_matrix",
    "find_link_path",
}

RAW_ONTOLOGY: dict[str, Any] = {
    "errorTypes": [{"id": "T1", "name": "Reference-method bias"}],
    "emblems": [{"id": "E1", "name": "Strong correlation", "types": ["T1"]}],
    "materialClasses": [{"id": "MC6", "name": "2D magnets", "dominantErrorTypes": ["T1"], "chain": "C2"}],
    "discoveryChains": [
        {"id": "C1", "class": "Battery materials", "capability": "Barrier-accurate MLIPs", "readiness": "M"},
        {"id": "C2", "class": "Magnets", "capability": "Spin-aware MLIPs", "readiness": "M"},
    ],
    "acceptanceTests": [
        {"id": "Z1", "chain": "C1", "test": "Barrier MAE <= 40 meV"},
        {"id": "Z2", "chain": "C2", "test": "Anisotropy ordering"},
    ],
    "dataLevers": [],
    "killCriteria": [],
    "excludedClasses": [{"name": "Conventional steels, simple metals", "reason": "Fail A1"}],
}

QUESTIONS = {
    "schema": "lupine.solvability.questions.v1",
    "questions": [
        {
            "id": "z2-panel",
            "title": "Z2 panel",
            "question": "Is the Z2 panel ready?",
            "kind": "campaign",
            "stage": "prepared",
            "value": "confirmatory",
            "effort": "M",
            "bindings": {"chains": ["C2"], "acceptanceTests": ["Z2"], "materialClasses": ["MC6"]},
            "sources": ["data/candidates/panel.json"],
            "requirements": [
                {"id": "panel", "kind": "artifact", "path": "data/candidates/panel.json", "why": "panel"},
                {"id": "owner", "kind": "approval", "decision": "Owner authorizes Z2", "why": "gate"},
            ],
        },
        {
            "id": "c44-cu",
            "title": "C44 for Cu",
            "question": "Can CHGNet predict C44 for Cu?",
            "kind": "binding",
            "stage": "idea",
            "bindings": {"chains": ["C1"]},
            "requirements": [
                {"id": "refs", "kind": "reference", "property": "C44", "materials": ["Cu"], "why": "refs"},
                {
                    "id": "preds",
                    "kind": "prediction",
                    "property": "C44",
                    "materials": ["Cu"],
                    "models": ["chgnet"],
                    "why": "preds",
                },
            ],
        },
    ],
}

VOCABULARY = {
    "schema": "lupine.solvability.vocabulary.v1",
    "terms": [
        {
            "id": "capability:calc.elastic.cubic",
            "kind": "capability",
            "label": "cubic elastic constants",
            "facets": {"capability": ["calc.elastic.cubic"], "produces": ["C11", "C12", "C44"]},
        }
    ],
}

POLICY = {
    "schema": "lupine.solvability.policy.v1",
    "autonomy_limit_usd": 10,
    "compute_tiers": {
        "none": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "disk"}
    },
}


def write_json(path: Path, doc: Any) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def synthetic_catalog() -> Catalog:
    def res(kind: str, rid: str, **facets: Any) -> Resource:
        return Resource(id=f"{kind}:test:{rid}", kind=kind, path=f"data/{kind}/{rid}.json", facets=facets)

    return Catalog(
        [
            res("reference", "c44-cu", property="C44", material="Cu", **{"class": "metals-fcc"}),
            res("reference", "c44-ag", property="C44", material="Ag", **{"class": "metals-fcc"}),
            res(
                "prediction",
                "c44-cu",
                property="C44",
                material="Cu",
                model="chgnet",
                **{"class": "metals-fcc"},
            ),
            res("capability", "elastic", capability="calc.elastic.cubic", properties=["C11", "C12", "C44"]),
            res("model", "chgnet", model="chgnet"),
            res("claim", "z2", claim_id="z2", outcome="abstained"),
            res("manifest", "z2", campaign_id="z2", registered="true"),
            res("panel", "z2", material="CrI3"),
            res("formal", "bound", declaration="Lupine.bound"),
        ]
    )


@pytest.fixture()
def engine(tmp_path: Path) -> Engine:
    rhizo = tmp_path / "rhizo"
    for marker in ("registry/claims", "campaigns/v1", "data/candidates"):
        (rhizo / marker).mkdir(parents=True)
    write_json(rhizo / "data/candidates/panel.json", {"panel": ["CrI3"]})
    ledger = tmp_path / "ledger"
    onto = write_json(ledger / LEDGER_ONTOLOGY, RAW_ONTOLOGY)
    (ledger / LEDGER_PROVENANCE).write_text(
        f"{hashlib.sha256(onto.read_bytes()).hexdigest()}  {LEDGER_ONTOLOGY}\n# source: synthetic\n",
        encoding="utf-8",
    )
    registry = tmp_path / "registry"
    write_json(registry / "questions.v1.json", QUESTIONS)
    write_json(registry / "vocabulary.v1.json", VOCABULARY)
    write_json(registry / "policy.v1.json", POLICY)
    eng = Engine(SourceSet(rhizo=rhizo, ledger=ledger, extras={}, registry_dir=registry))
    eng.__dict__["catalog"] = synthetic_catalog()
    return eng


def call(
    engine: Engine, name: str, arguments: dict[str, Any] | None = None, msg_id: int = 7
) -> dict[str, Any]:
    response = handle(
        engine,
        {
            "jsonrpc": "2.0",
            "id": msg_id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments or {}},
        },
    )
    assert response is not None
    assert response["id"] == msg_id
    assert "result" in response, response
    return response["result"]


def payload(result: dict[str, Any]) -> Any:
    assert result["isError"] is False, result
    assert [c["type"] for c in result["content"]] == ["text"]
    data = json.loads(result["content"][0]["text"])
    if isinstance(data, dict):
        assert result["structuredContent"] == data
    else:
        assert "structuredContent" not in result
    return data


# ---------------------------------------------------------------------------
# Lifecycle
# ---------------------------------------------------------------------------


@pytest.mark.parametrize("version", PROTOCOL_VERSIONS)
def test_initialize_echoes_supported_version(engine: Engine, version: str) -> None:
    response = handle(
        engine, {"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": version}}
    )
    assert response is not None
    result = response["result"]
    assert result["protocolVersion"] == version
    assert result["serverInfo"] == SERVER_INFO
    assert result["capabilities"] == {"tools": {"listChanged": False}}
    assert "check_readiness" in result["instructions"]


@pytest.mark.parametrize("params", [{"protocolVersion": "1999-01-01"}, {}, None])
def test_initialize_falls_back_to_latest(engine: Engine, params: dict[str, Any] | None) -> None:
    message: dict[str, Any] = {"jsonrpc": "2.0", "id": "init", "method": "initialize"}
    if params is not None:
        message["params"] = params
    response = handle(engine, message)
    assert response is not None
    assert response["id"] == "init"
    assert response["result"]["protocolVersion"] == PROTOCOL_VERSIONS[0]


@pytest.mark.parametrize(
    "method", ["notifications/initialized", "notifications/cancelled", "notifications/progress"]
)
def test_notifications_get_no_response(engine: Engine, method: str) -> None:
    assert handle(engine, {"jsonrpc": "2.0", "method": method}) is None


def test_ping(engine: Engine) -> None:
    assert handle(engine, {"jsonrpc": "2.0", "id": 3, "method": "ping"}) == {
        "jsonrpc": "2.0",
        "id": 3,
        "result": {},
    }


def test_unknown_method(engine: Engine) -> None:
    response = handle(engine, {"jsonrpc": "2.0", "id": 4, "method": "resources/list"})
    assert response is not None
    assert response["error"]["code"] == -32601
    assert "resources/list" in response["error"]["message"]


def test_unknown_tool(engine: Engine) -> None:
    response = handle(
        engine, {"jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": {"name": "rm_rf"}}
    )
    assert response is not None
    assert response["error"]["code"] == -32602


# ---------------------------------------------------------------------------
# tools/list
# ---------------------------------------------------------------------------


def test_tools_list(engine: Engine) -> None:
    response = handle(engine, {"jsonrpc": "2.0", "id": 6, "method": "tools/list"})
    assert response is not None
    tools = response["result"]["tools"]
    names = [t["name"] for t in tools]
    assert len(names) == len(set(names))
    assert set(names) == EXPECTED_TOOLS
    for tool in TOOLS:
        schema = tool["inputSchema"]
        assert schema["type"] == "object"
        assert schema["additionalProperties"] is False
        assert set(schema["required"]) <= set(schema["properties"])
        assert tool["description"]


# ---------------------------------------------------------------------------
# tools/call
# ---------------------------------------------------------------------------


def test_check_readiness(engine: Engine) -> None:
    data = payload(call(engine, "check_readiness"))
    assert data["ready"] is True
    assert data["blockers"] == []
    assert data["facts"]["rhizo_present"] is True
    assert data["facts"]["ledger_present"] is True
    assert data["facts"]["catalog"]["reference"] == 2


def test_search_terms(engine: Engine) -> None:
    data = payload(call(engine, "search_terms", {"query": "cubic elastic constants", "limit": 3}))
    assert isinstance(data, list)
    assert len(data) <= 3
    assert data[0]["id"] == "capability:calc.elastic.cubic"


def test_get_term(engine: Engine) -> None:
    data = payload(call(engine, "get_term", {"term_id": "property:C44"}))
    assert data["id"] == "property:C44"
    assert data["facets"] == {"property": ["C44"]}
    assert "C44" in data["symbols"]
    missing = call(engine, "get_term", {"term_id": "property:nope"})
    assert missing["isError"] is True
    assert missing["content"][0]["text"].startswith("KeyError")


def test_check_answerable(engine: Engine) -> None:
    data = payload(call(engine, "check_answerable", {"question": "Can CHGNet predict C44 for Cu?"}))
    assert data["verdict"] == "answerable_now"
    assert [r["id"] for r in data["related_questions"]] == ["c44-cu"]


def test_list_questions(engine: Engine) -> None:
    data = payload(call(engine, "list_questions"))
    assert [(q["rank"], q["id"], q["verdict"]) for q in data] == [
        (1, "c44-cu", "answerable_now"),
        (2, "z2-panel", "gated"),
    ]
    assert data[1]["next_step"] == "Owner decision: Owner authorizes Z2"
    assert data[0]["next_step"] is None
    gated = payload(call(engine, "list_questions", {"verdict": "gated"}))
    assert [q["id"] for q in gated] == ["z2-panel"]
    chain = payload(call(engine, "list_questions", {"chain": "C1"}))
    assert [q["id"] for q in chain] == ["c44-cu"]
    assert payload(call(engine, "list_questions", {"verdict": "blocked"})) == []


def test_assess_question(engine: Engine) -> None:
    data = payload(call(engine, "assess_question", {"question_id": "z2-panel"}))
    assert data["verdict"] == "gated"
    assert [r["status"] for r in data["requirements"]] == ["met", "needs_approval"]
    assert data["blockers"] == ["APPROVAL: owner | awaiting: Owner authorizes Z2"]
    missing = call(engine, "assess_question", {"question_id": "nope"})
    assert missing["isError"] is True


def test_explain_blockers(engine: Engine) -> None:
    data = payload(call(engine, "explain_blockers", {"question_id": "z2-panel"}))
    assert set(data) == {"id", "verdict", "coverage", "blockers", "next_steps", "unblock"}
    assert data["coverage"] == 0.5
    assert data["next_steps"][0]["kind"] == "approval"


def test_query_catalog(engine: Engine) -> None:
    data = payload(
        call(engine, "query_catalog", {"kind": "reference", "property": "elastic_constant_C44", "limit": 1})
    )
    assert data["total"] == 2
    assert len(data["resources"]) == 1
    assert data["resources"][0]["kind"] == "reference"
    cu = payload(call(engine, "query_catalog", {"kind": "reference", "material": "Cu"}))
    assert [r["id"] for r in cu["resources"]] == ["reference:test:c44-cu"]
    assert payload(call(engine, "query_catalog", {"kind": "hypothesis"})) == {"total": 0, "resources": []}


def test_coverage_matrix(engine: Engine) -> None:
    data = payload(call(engine, "coverage_matrix"))
    cell = data["metals-fcc"]["C44"]
    assert cell["reference_materials"] == 2
    assert cell["prediction_materials"] == 1
    assert cell["calculator"] is True
    one = payload(call(engine, "coverage_matrix", {"class": "metals-fcc"}))
    assert set(one) == {"metals-fcc"}
    assert payload(call(engine, "coverage_matrix", {"class": "perovskites"})) == {"perovskites": {}}


def test_find_link_path(engine: Engine) -> None:
    data = payload(call(engine, "find_link_path", {"start": "question:z2-panel", "goal": "concept:MC6"}))
    assert data["path"] == [
        {"source": "question:z2-panel", "relationship": "binds.materialClasses", "target": "concept:MC6"}
    ]
    two = payload(call(engine, "find_link_path", {"start": "question:z2-panel", "goal": "concept:T1"}))
    assert two["path"][0]["source"] == "question:z2-panel"
    assert two["path"][-1]["target"] == "concept:T1"
    assert payload(call(engine, "find_link_path", {"start": "question:nope", "goal": "concept:MC6"})) == {
        "path": None
    }


def test_tool_argument_errors_are_tool_errors(engine: Engine) -> None:
    missing = call(engine, "search_terms", {})
    assert missing["isError"] is True
    bad_limit = call(engine, "search_terms", {"query": "C44", "limit": "many"})
    assert bad_limit["isError"] is True
    assert bad_limit["content"][0]["text"].startswith("ValueError")


def test_every_tool_is_read_only(engine: Engine, tmp_path: Path) -> None:
    before = sorted((p.relative_to(tmp_path).as_posix(), p.stat().st_mtime_ns) for p in tmp_path.rglob("*"))
    args = {
        "check_readiness": {},
        "search_terms": {"query": "C44"},
        "get_term": {"term_id": "property:C44"},
        "check_answerable": {"question": "C44 for Cu?"},
        "list_questions": {},
        "assess_question": {"question_id": "z2-panel"},
        "explain_blockers": {"question_id": "z2-panel"},
        "query_catalog": {"kind": "reference"},
        "coverage_matrix": {},
        "find_link_path": {"start": "question:z2-panel", "goal": "concept:Z2"},
    }
    assert set(args) == EXPECTED_TOOLS
    for name, arguments in sorted(args.items()):
        assert call(engine, name, arguments)["isError"] is False, name
    after = sorted((p.relative_to(tmp_path).as_posix(), p.stat().st_mtime_ns) for p in tmp_path.rglob("*"))
    assert before == after


def test_non_object_arguments_are_rejected(engine: Engine) -> None:
    message = {
        "jsonrpc": "2.0",
        "id": 9,
        "method": "tools/call",
        "params": {"name": "search_terms", "arguments": ["C44"]},
    }
    response = handle(engine, message)
    assert response is not None
    assert (
        response.get("error", {}).get("code") == -32602 or response.get("result", {}).get("isError") is True
    )


# ---------------------------------------------------------------------------
# stdio loop
# ---------------------------------------------------------------------------


def run(engine: Engine, lines: list[str]) -> list[dict[str, Any]]:
    out = io.StringIO()
    assert serve(engine, io.StringIO("\n".join(lines) + "\n"), out) == 0
    return [json.loads(line) for line in out.getvalue().splitlines()]


def test_serve_round_trip(engine: Engine) -> None:
    responses = run(
        engine,
        [
            json.dumps(
                {
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "initialize",
                    "params": {"protocolVersion": "2025-03-26"},
                }
            ),
            json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            "",
            "   ",
            json.dumps({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
            "{not json",
            json.dumps([{"jsonrpc": "2.0", "id": 3, "method": "ping"}]),
            json.dumps(
                {"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {"name": "check_readiness"}}
            ),
            json.dumps({"jsonrpc": "2.0", "id": 5, "method": "no/such"}),
        ],
    )
    assert [r["id"] for r in responses] == [1, 2, None, None, 4, 5]
    assert responses[0]["result"]["protocolVersion"] == "2025-03-26"
    assert len(responses[1]["result"]["tools"]) == len(EXPECTED_TOOLS)
    assert responses[2]["error"]["code"] == -32700
    assert responses[3]["error"]["code"] == -32600
    assert responses[4]["result"]["isError"] is False
    assert responses[5]["error"]["code"] == -32601
    assert all(r["jsonrpc"] == "2.0" for r in responses)


def test_serve_survives_a_malformed_request(engine: Engine) -> None:
    responses = run(
        engine,
        [
            json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": ["2025-06-18"]}),
            json.dumps({"jsonrpc": "2.0", "id": 2, "method": "ping"}),
        ],
    )
    assert [r["id"] for r in responses] == [1, 2]
    assert "error" in responses[0]
    assert responses[1]["result"] == {}
