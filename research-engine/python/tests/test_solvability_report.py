"""Tests for tools/solvability/report.py and tools/solvability/sqlout.py.

A synthetic SourceSet is built under tmp_path: a minimal Rhizo tree (the
three marker directories plus gcp/mlip-cell-runner/policies/cost-basis.json
for the policy pointers), a ledger ontology with its PROVENANCE.sha256, and
a registry directory. ``build_catalog`` is monkeypatched in report.py to
return a synthetic Catalog. The tests check byte-stable regeneration,
staleness detection, the Markdown digest format, validation against
schemas/solvability-report.v1.schema.json, the absence of local paths, and
that the D1 SQL executes (with quotes escaped) in sqlite3. A real-data test
runs only when LUPINE_RHIZO_ROOT is set.
"""

from __future__ import annotations

import hashlib
import json
import os
import sqlite3
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from jsonschema import Draft202012Validator  # noqa: E402

from tools.solvability import report as report_module  # noqa: E402
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.model import Resource  # noqa: E402
from tools.solvability.report import (  # noqa: E402
    build_report,
    check_outputs,
    json_text,
    render_markdown,
    write_outputs,
)
from tools.solvability.sources import LEDGER_ONTOLOGY, LEDGER_PROVENANCE, SourceSet  # noqa: E402
from tools.solvability.sqlout import D1_SCHEMA, report_to_sql  # noqa: E402

REPORT_SCHEMA = ROOT / "schemas" / "solvability-report.v1.schema.json"
RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")
LEDGER_ENV = os.environ.get("LUPINE_LEDGER_ROOT")
COST_BASIS = "gcp/mlip-cell-runner/policies/cost-basis.json"

RAW_ONTOLOGY: dict[str, Any] = {
    "errorTypes": [{"id": "T1", "name": "Reference-method bias"}],
    "emblems": [{"id": "E1", "name": "Strong correlation", "types": ["T1"]}],
    "materialClasses": [
        {"id": "MC4", "name": "Battery materials", "dominantErrorTypes": ["T1"], "chain": "C1"},
        {"id": "MC6", "name": "2D magnets", "dominantErrorTypes": ["T1"], "chain": "C2"},
    ],
    "discoveryChains": [
        {"id": "C1", "class": "Battery materials", "capability": "Barrier-accurate MLIPs", "readiness": "M"},
        {"id": "C2", "class": "Magnets", "capability": "Spin-aware MLIPs", "readiness": "M"},
        {"id": "C3", "class": "Alloys", "capability": "HEA | screening"},
    ],
    "acceptanceTests": [
        {"id": "Z1", "chain": "C1", "test": "Barrier MAE <= 40 meV"},
        {"id": "Z2", "chain": "C2", "test": "Anisotropy ordering"},
        {"id": "Z3", "chain": "C3", "test": "Phase stability"},
    ],
    "dataLevers": [],
    "killCriteria": [],
    "excludedClasses": [{"name": "Conventional steels, simple metals", "reason": "Fail A1"}],
}


def write_json(path: Path, doc: Any) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def questions_doc(extra: list[dict[str, Any]] | None = None) -> dict[str, Any]:
    questions: list[dict[str, Any]] = [
        {
            "id": "now-q",
            "title": "Answerable from disk",
            "question": "Is the panel on disk?",
            "kind": "integrity",
            "stage": "open",
            "value": "integrity",
            "effort": "S",
            "bindings": {"chains": ["C1"]},
            "sources": ["docs/plan.md"],
            "requirements": [
                {"id": "panel", "kind": "artifact", "path": "data/candidates/panel.json", "why": "panel"},
                {"id": "refs", "kind": "reference", "property": "C44", "materials": ["Cu"], "why": "refs"},
            ],
        },
        {
            "id": "gpu-q",
            "title": "Runnable on the GPU tier",
            "question": "Can the cells run?",
            "kind": "campaign",
            "stage": "planned",
            "bindings": {"chains": ["C1"], "acceptanceTests": ["Z1"]},
            "requirements": [
                {"id": "cells", "kind": "compute", "tier": "cloud_gpu", "gpu_hours": 5, "why": "cells"},
            ],
        },
        {
            "id": "owner-q",
            "title": "Z2 | spin-orbit ranking",
            "question": "Does the owner's gate hold?",
            "kind": "campaign",
            "stage": "prepared",
            "value": "confirmatory",
            "ledger_status": "Abstained",
            "notes": "Quoted: 'owner note required'.",
            "bindings": {"chains": ["C2"], "materialClasses": ["MC6"]},
            "requirements": [
                {"id": "panel", "kind": "artifact", "path": "data/candidates/panel.json", "why": "panel"},
                {
                    "id": "owner",
                    "kind": "approval",
                    "decision": 'Owner\'s sign-off on Z2 ("go")',
                    "cost_usd": 146.5,
                    "why": "gate",
                },
            ],
        },
        {
            "id": "lost-q",
            "title": "Needs the lupine monorepo",
            "question": "Is the paper2 table recoverable?",
            "kind": "integrity",
            "stage": "unrecovered",
            "requirements": [
                {
                    "id": "table",
                    "kind": "artifact",
                    "path": "paper2/table.csv",
                    "root": "lupine",
                    "why": "table",
                },
            ],
        },
        {
            "id": "blocked-q",
            "title": "Blocked on references",
            "question": "Can we bind C44 for Au?",
            "kind": "binding",
            "stage": "idea",
            "effort": "L",
            "bindings": {"chains": ["C2"]},
            "requirements": [
                {"id": "refs", "kind": "reference", "property": "C44", "materials": ["Au"], "why": "refs"},
                {"id": "doc", "kind": "artifact", "path": "docs/missing.md", "why": "doc"},
                {
                    "id": "opt",
                    "kind": "artifact",
                    "path": "docs/also-missing.md",
                    "optional": True,
                    "why": "opt",
                },
            ],
        },
    ]
    return {"schema": "lupine.solvability.questions.v1", "questions": questions + (extra or [])}


POLICY_DOC: dict[str, Any] = {
    "schema": "lupine.solvability.policy.v1",
    "autonomy_limit_usd": {"from": COST_BASIS, "pointer": "/owner_note_gate/usd", "basis": "owner note gate"},
    "compute_tiers": {
        "none": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "disk"},
        "cloud_gpu": {
            "available": True,
            "usd_per_vcpu_hour": 0,
            "usd_per_gpu_hour": {"from": COST_BASIS, "pointer": "/gpu_estimate/usd_per_gpu_hour"},
            "max_memory_gb": 24,
            "basis": "synthetic GPU tier",
        },
    },
}

VOCABULARY_DOC: dict[str, Any] = {"schema": "lupine.solvability.vocabulary.v1", "terms": []}


def make_sources(tmp_path: Path, questions: dict[str, Any] | None = None) -> SourceSet:
    rhizo = tmp_path / "rhizo"
    for marker in ("registry/claims", "campaigns/v1", "data/candidates"):
        (rhizo / marker).mkdir(parents=True, exist_ok=True)
    write_json(
        rhizo / COST_BASIS,
        {
            "owner_note_gate": {"usd": 20.0},
            "authoritative_ledger": {"usd_per_vcpu_hour": 0.05},
            "gpu_estimate": {"usd_per_gpu_hour": 0.8},
        },
    )
    write_json(rhizo / "data/candidates/panel.json", {"panel": ["CrI3"]})
    (rhizo / "docs").mkdir(exist_ok=True)
    (rhizo / "docs/plan.md").write_text("# Plan\n", encoding="utf-8")
    ledger = tmp_path / "ledger"
    onto = write_json(ledger / LEDGER_ONTOLOGY, RAW_ONTOLOGY)
    (ledger / LEDGER_PROVENANCE).write_text(
        f"{hashlib.sha256(onto.read_bytes()).hexdigest()}  {LEDGER_ONTOLOGY}\n# source: synthetic\n",
        encoding="utf-8",
    )
    registry = tmp_path / "registry"
    write_json(registry / "questions.v1.json", questions or questions_doc())
    write_json(registry / "vocabulary.v1.json", VOCABULARY_DOC)
    write_json(registry / "policy.v1.json", POLICY_DOC)
    return SourceSet(rhizo=rhizo, ledger=ledger, extras={}, registry_dir=registry)


def synthetic_catalog(errors: list[str] | None = None) -> Catalog:
    def res(kind: str, rid: str, certified: bool = True, **facets: Any) -> Resource:
        return Resource(
            id=f"{kind}:test:{rid}",
            kind=kind,
            path=f"data/{kind}/{rid}.json",
            facets=facets,
            certified=certified,
            certification="recorded" if certified else "no citation",
        )

    fcc = {"class": "metals-fcc"}
    resources = [
        res("reference", "c44-cu", property="C44", material="Cu", **fcc),
        res("reference", "c44-ag", property="C44", material="Ag", **fcc),
        res("reference", "c44-au", False, property="C44", material="Au", **fcc),
        res("prediction", "c44-cu", property="C44", material="Cu", model="chgnet", **fcc),
        res("prediction", "c44-ag", property="C44", material="Ag", model="mace-mp-small", **fcc),
        res("bound", "c44-cu", property="C44", material="Cu", model="chgnet", **fcc),
        res(
            "capability",
            "elastic",
            capability="calc.elastic.cubic",
            properties=["C11", "C12", "C44"],
            structures=["bcc", "fcc"],
        ),
        res("model", "chgnet", model="chgnet"),
        res("claim", "z2", claim_id="z2", outcome="abstained"),
        res("manifest", "z2", campaign_id="z2", registered="true"),
        res("panel", "z2", material="CrI3"),
        res("formal", "bound", declaration="Lupine.bound"),
    ]
    adapter = {
        "resources": len(resources),
        "kinds": {"reference": 3},
        "unmapped": [],
        "unmapped_total": 0,
        "errors": errors or [],
        "scanned": 4,
    }
    return Catalog(resources, {"synthetic": adapter})


@pytest.fixture()
def patched(monkeypatch: pytest.MonkeyPatch) -> dict[str, Any]:
    state: dict[str, Any] = {"errors": [], "fingerprint": {"commit": None, "dirty": None}}
    monkeypatch.setattr(report_module, "build_catalog", lambda sources: synthetic_catalog(state["errors"]))
    monkeypatch.setattr(report_module, "git_fingerprint", lambda path: dict(state["fingerprint"]))
    return state


def schema_errors(doc: dict[str, Any]) -> list[str]:
    validator = Draft202012Validator(json.loads(REPORT_SCHEMA.read_text(encoding="utf-8")))
    return [f"{list(e.absolute_path)}: {e.message}" for e in validator.iter_errors(doc)]


# ---------------------------------------------------------------------------
# Content
# ---------------------------------------------------------------------------


def test_build_is_byte_stable(tmp_path: Path, patched: dict[str, Any]) -> None:
    sources = make_sources(tmp_path)
    first = build_report(sources, "2026-11-28")
    second = build_report(sources, "2026-11-28")
    assert json_text(first) == json_text(second)
    assert render_markdown(first) == render_markdown(second)
    assert report_to_sql(first) == report_to_sql(second)
    assert json_text(json.loads(json_text(first))) == json_text(first)


def test_as_of_is_the_only_date(tmp_path: Path, patched: dict[str, Any]) -> None:
    sources = make_sources(tmp_path)
    a = build_report(sources, "2026-11-28")
    b = build_report(sources, "2027-01-02")
    assert b["as_of"] == "2027-01-02"
    b["as_of"] = a["as_of"]
    assert json_text(a) == json_text(b)


def test_report_validates_against_schema(tmp_path: Path, patched: dict[str, Any]) -> None:
    patched["fingerprint"] = {"commit": "a" * 40, "dirty": False}
    report = build_report(make_sources(tmp_path), "2026-11-28")
    assert schema_errors(report) == []


def test_schema_rejects_drift(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    broken = json.loads(json_text(report))
    broken["questions"][0]["verdict"] = "probably"
    broken["questions"][1]["requirements"][0]["status"] = "fine"
    broken["summary"]["extra"] = 1
    broken["as_of"] = "28 Nov 2026"
    errors = schema_errors(broken)
    assert len(errors) >= 4


def test_summary_verdicts_and_ranks(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    ranked = [(q["rank"], q["id"], q["verdict"]) for q in report["questions"]]
    assert ranked == [
        (1, "now-q", "answerable_now"),
        (2, "gpu-q", "runnable"),
        (3, "owner-q", "gated"),
        (4, "lost-q", "unverified"),
        (5, "blocked-q", "blocked"),
    ]
    summary = report["summary"]
    assert summary["by_verdict"] == {
        "answerable_now": 1,
        "runnable": 1,
        "gated": 1,
        "unverified": 1,
        "blocked": 1,
    }
    assert summary["blocked"] == ["blocked-q"]
    assert summary["mean_coverage"] == round((1.0 + 1.0 + 0.5 + 0.0 + 0.0) / 5, 4)
    gpu = report["questions"][1]
    assert gpu["unblock"]["compute_usd"] == 4.0
    owner = report["questions"][2]
    assert owner["ledger_status"] == "Abstained"
    assert owner["next_steps"][0]["cost_usd"] == 146.5
    assert report["readiness"]["ready"] is True
    assert report["registry_problems"] == []


def test_chain_rollup(tmp_path: Path, patched: dict[str, Any]) -> None:
    chains = {c["id"]: c for c in build_report(make_sources(tmp_path), "2026-11-28")["chains"]}
    assert list(chains) == ["C1", "C2", "C3"]
    assert chains["C1"]["questions"] == ["now-q", "gpu-q"]
    assert chains["C1"]["by_verdict"] == {"answerable_now": 1, "runnable": 1}
    assert chains["C1"]["best_verdict"] == "answerable_now"
    assert chains["C1"]["acceptance_tests"] == ["Z1"]
    assert chains["C2"]["best_verdict"] == "gated"
    assert chains["C3"]["best_verdict"] is None
    assert chains["C3"]["ontology_readiness"] is None
    assert chains["C3"]["by_verdict"] == {}


def test_coverage_matrix(tmp_path: Path, patched: dict[str, Any]) -> None:
    matrix = build_report(make_sources(tmp_path), "2026-11-28")["coverage_matrix"]
    assert list(matrix) == ["metals-fcc"]
    assert matrix["metals-fcc"]["C44"] == {
        "reference_materials": 2,
        "uncertified_reference_materials": 1,
        "prediction_materials": 2,
        "prediction_models": 2,
        "bound_materials": 1,
        "calculator": True,
        "calculator_structures": ["bcc", "fcc"],
    }


def test_fingerprints_and_registry_hashes(tmp_path: Path, patched: dict[str, Any]) -> None:
    sources = make_sources(tmp_path)
    report = build_report(sources, "2026-11-28")
    for name, digest in report["engine"]["registry"].items():
        assert digest == "sha256:" + hashlib.sha256((sources.registry_dir / name).read_bytes()).hexdigest()
    onto = report["sources"]["ontology"]
    assert onto["source"] == f"ledger:{LEDGER_ONTOLOGY}"
    assert onto["verified"] is True
    assert onto["verification"] == "matches PROVENANCE.sha256"
    assert report["sources"]["rhizo"] == {"commit": None, "dirty": None}
    (sources.ledger / LEDGER_PROVENANCE).write_text("0" * 64 + f"  {LEDGER_ONTOLOGY}\n", encoding="utf-8")
    tampered = build_report(sources, "2026-11-28")["sources"]["ontology"]
    assert tampered["verified"] is False
    assert tampered["verification"].startswith("PROVENANCE.sha256 records")


def test_registry_problems_and_adapter_errors_block_readiness(
    tmp_path: Path, patched: dict[str, Any]
) -> None:
    bad = {
        "id": "bad-q",
        "title": "Bad bindings",
        "question": "Is this sound?",
        "kind": "chain",
        "stage": "idea",
        "bindings": {"chains": ["C9"]},
        "sources": ["docs/nowhere.md", "lupine:paper2/x.md"],
        "requirements": [
            {"id": "panel", "kind": "artifact", "path": "data/candidates/panel.json", "why": "w"}
        ],
    }
    patched["errors"] = ["ValueError: boom"]
    report = build_report(make_sources(tmp_path, questions_doc([bad])), "2026-11-28")
    assert report["registry_problems"] == [
        "bad-q: binding chains=C9 is not an ontology id",
        "bad-q: cited source docs/nowhere.md does not exist",
    ]
    blockers = report["readiness"]["blockers"]
    assert "adapter synthetic failed: ValueError: boom" in blockers
    assert "2 question-registry problem(s); see registry_problems" in blockers
    assert report["readiness"]["ready"] is False
    assert schema_errors(report) == []
    assert "## Registry problems" in render_markdown(report)


def test_no_local_paths_in_any_output(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    for text in (json_text(report), render_markdown(report), report_to_sql(report)):
        assert str(tmp_path) not in text
        assert str(Path.home()) + "/" not in text


# ---------------------------------------------------------------------------
# Writing and checking
# ---------------------------------------------------------------------------


def test_write_then_check_detects_staleness(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    out = tmp_path / "out"
    json_path, md_path = out / "data" / "report.v1.json", out / "docs" / "latest.md"
    assert write_outputs(report, json_path, md_path) == [json_path, md_path]
    assert check_outputs(report, json_path, md_path) == []
    json_path.write_text(
        json_path.read_text(encoding="utf-8").replace('"gated"', '"blocked"', 1), encoding="utf-8"
    )
    assert check_outputs(report, json_path, md_path) == [str(json_path)]
    write_outputs(report, json_path, md_path)
    md_path.unlink()
    assert check_outputs(report, json_path, md_path) == [str(md_path)]
    assert check_outputs(report, json_path, None) == []
    newer = build_report(make_sources(tmp_path), "2026-11-29")
    assert check_outputs(newer, json_path, None) == [str(json_path)]


def test_write_without_markdown(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    json_path = tmp_path / "only" / "report.v1.json"
    assert write_outputs(report, json_path, None) == [json_path]
    assert json.loads(json_path.read_text(encoding="utf-8")) == json.loads(json_text(report))


# ---------------------------------------------------------------------------
# Markdown digest
# ---------------------------------------------------------------------------


def test_markdown_format(tmp_path: Path, patched: dict[str, Any]) -> None:
    patched["fingerprint"] = {"commit": "0123456789abcdef" * 2 + "01234567", "dirty": False}
    md = render_markdown(build_report(make_sources(tmp_path), "2026-11-28"))
    lines = md.split("\n")
    assert md.endswith("\n")
    assert not md.endswith("\n\n")
    assert [i for i, line in enumerate(lines) if line != line.rstrip()] == []
    assert "\t" not in md
    assert lines[0] == "# Solvability report"
    assert "lupine-rhizo `0123456789ab`" in md
    assert "lupine-ledger `not supplied`" not in md
    assert "**owner-q**: Z2 \\| spin-orbit ranking" in md
    assert "HEA \\| screening" in md
    for heading in (
        "## Summary",
        "## Answerable now (no new compute)",
        "## Runnable (inputs in hand; compute inside the autonomy budget)",
        "## Gated on an owner decision",
        "## Unverified (an input cannot be checked from what this run was given)",
        "## Blocked (cheapest unblocking steps first)",
        "## Discovery chains",
        "## Coverage matrix",
        "## How to read this",
    ):
        assert heading in lines, heading
    assert "| metals-fcc | C44 | 2 (+1 uncertified) | 2 (2) | 1 | yes |" in lines
    assert "Nothing required: run the analysis" in md
    table_rows = [line for line in lines if line.startswith("| ")]
    widths = {}
    for line in table_rows:
        cells = line.replace("\\|", "").count("|")
        widths.setdefault(cells, 0)
        widths[cells] += 1
    assert set(widths) <= {3, 6, 7}


def test_markdown_omits_empty_verdict_sections(tmp_path: Path, patched: dict[str, Any]) -> None:
    only = questions_doc()
    only["questions"] = [q for q in only["questions"] if q["id"] == "blocked-q"]
    md = render_markdown(build_report(make_sources(tmp_path, only), "2026-11-28"))
    assert "## Blocked (cheapest unblocking steps first)" in md
    assert "## Answerable now" not in md
    assert "## Registry problems" not in md


# ---------------------------------------------------------------------------
# D1 SQL
# ---------------------------------------------------------------------------


def test_sql_executes_and_round_trips(tmp_path: Path, patched: dict[str, Any]) -> None:
    patched["fingerprint"] = {"commit": "b" * 40, "dirty": False}
    report = build_report(make_sources(tmp_path), "2026-11-28")
    sql = report_to_sql(report)
    lines = sql.splitlines()
    assert lines[0] == "BEGIN TRANSACTION;"
    assert lines[-1] == "COMMIT;"
    inserts = [line for line in lines if line.startswith("INSERT OR REPLACE INTO solvability_assessments")]
    assert len(inserts) == len(report["questions"])
    assert all(sqlite3.complete_statement(line) for line in lines)
    assert "Owner''s sign-off" in sql

    db = sqlite3.connect(":memory:")
    db.executescript(D1_SCHEMA)
    db.executescript(sql)
    db.executescript(sql)  # idempotent: INSERT OR REPLACE on (cycle_date, question_id)
    rows = db.execute(
        "SELECT question_id, rank, verdict, coverage, blockers_json, next_steps_json, unblock_json, "
        "chain_ids_json, rhizo_commit, content_hash, cycle_date FROM solvability_assessments ORDER BY rank"
    ).fetchall()
    assert len(rows) == len(report["questions"])
    for row, q in zip(rows, report["questions"], strict=True):
        qid, rank, verdict, coverage, blockers, steps, unblock, chains, commit, digest, cycle = row
        assert (qid, rank, verdict, coverage) == (q["id"], q["rank"], q["verdict"], q["coverage"])
        assert json.loads(blockers) == q["blockers"]
        assert json.loads(steps) == q["next_steps"]
        assert json.loads(unblock) == q["unblock"]
        assert json.loads(chains) == q["bindings"].get("chains", [])
        assert commit == "b" * 40
        assert digest.startswith("sha256:")
        assert len(digest) == 71
        assert cycle == "2026-11-28"
    owner = next(r for r in rows if r[0] == "owner-q")
    assert 'Owner\'s sign-off on Z2 ("go")' in json.loads(owner[4])[0]


def test_sql_without_transaction_and_null_commit(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    sql = report_to_sql(report, transaction=False)
    assert "BEGIN" not in sql
    assert "COMMIT" not in sql
    db = sqlite3.connect(":memory:")
    db.executescript(D1_SCHEMA)
    db.executescript(sql)
    commits = {row[0] for row in db.execute("SELECT rhizo_commit FROM solvability_assessments")}
    assert commits == {None}


def test_sql_content_hash_tracks_the_row(tmp_path: Path, patched: dict[str, Any]) -> None:
    report = build_report(make_sources(tmp_path), "2026-11-28")
    base = report_to_sql(report, transaction=False).splitlines()
    changed = json.loads(json_text(report))
    changed["questions"][0]["blockers"] = ["INCOMPLETE: x | y"]
    moved = report_to_sql(changed, transaction=False).splitlines()
    assert base[0] == moved[0] and base[0].startswith("DELETE FROM solvability_assessments")
    assert base[1] != moved[1]
    assert base[1].rsplit("'sha256:", 1)[1] != moved[1].rsplit("'sha256:", 1)[1]
    assert base[2:] == moved[2:]


# ---------------------------------------------------------------------------
# Real data
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_real_report_validates_and_has_no_local_paths() -> None:
    from tools.solvability.sources import discover

    sources = discover(RHIZO_ENV, LEDGER_ENV)
    report = build_report(sources, "2026-11-28")
    assert schema_errors(report) == []
    text = json_text(report)
    md = render_markdown(report)
    for root in (sources.rhizo, sources.ledger):
        if root is not None:
            assert str(root.resolve()) not in text
            assert str(root.resolve()) not in md
    assert [line for line in md.split("\n") if line != line.rstrip()] == []


def test_coverage_matrix_calculator_respects_structures() -> None:
    from tools.solvability.report import coverage_matrix

    def res(kind: str, rid: str, **facets: Any) -> Resource:
        return Resource(id=f"{kind}:t:{rid}", kind=kind, path=f"data/{rid}.json", facets=facets)

    catalog = Catalog(
        [
            res("reference", "c44-cu", property="C44", material="Cu", **{"class": "metals-fcc"}),
            res("reference", "c44-mg", property="C44", material="Mg", **{"class": "metals-hcp"}),
            res("reference", "c44-x", property="C44", material="X", **{"class": "li-ion-conductors"}),
            res("capability", "cubic", capability="calc.elastic.cubic", properties=["C44"], structures=["fcc"]),
        ]
    )
    matrix = coverage_matrix(catalog)
    assert matrix["metals-fcc"]["C44"]["calculator"] is True
    # No hcp calculator, and a class with no structure type is not covered by a cubic-only one.
    assert matrix["metals-hcp"]["C44"]["calculator"] is False
    assert matrix["li-ion-conductors"]["C44"]["calculator"] is False
