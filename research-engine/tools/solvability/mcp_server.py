"""Read-only MCP server (stdio) over the solvability engine.

Any MCP client (Claude Code, Claude Desktop, an agent harness) can ask the
engine the same questions the CLI answers. Every tool is read-only: none of
them writes a file, a status or a record. Transport is newline-delimited
JSON-RPC 2.0 on stdin/stdout, stdlib only.

Suggested order for an agent, mirroring an answerability-first workflow:
``check_readiness`` -> ``search_terms`` -> ``check_answerable`` ->
``list_questions`` / ``assess_question`` -> ``explain_blockers``.

Client config (Claude Code, from the Rhizo root after the port)::

    {"mcpServers": {"lupine-solvability": {
        "command": "python", "args": ["-m", "tools.solvability", "mcp"],
        "env": {"LUPINE_LEDGER_ROOT": "../lupine-ledger"}}}}
"""

from __future__ import annotations

import json
import sys
from typing import Any, TextIO

from . import __version__
from .engine import Engine
from .report import coverage_matrix

PROTOCOL_VERSIONS = ("2025-06-18", "2025-03-26", "2024-11-05")
SERVER_INFO = {"name": "lupine-solvability", "version": __version__}
INSTRUCTIONS = (
    "Read-only tools that say which Lupine research questions can be answered with the data, "
    "references, models, calculators and gates already in the Rhizo tree, and what blocks the "
    "rest. Call check_readiness first. Use check_answerable for a new free-text question and "
    "list_questions / assess_question for registered ones. A verdict is a planning aid, never "
    "evidence: do not report it as a result or a status change."
)


def _schema(props: dict[str, Any], required: list[str] | None = None) -> dict[str, Any]:
    return {"type": "object", "properties": props, "required": required or [], "additionalProperties": False}


TOOLS: list[dict[str, Any]] = [
    {
        "name": "check_readiness",
        "description": "Can this engine answer anything at all? Reports missing roots, adapter failures and registry problems as blockers, and unknowable facts as unverified.",
        "inputSchema": _schema({}),
    },
    {
        "name": "search_terms",
        "description": "Search the closed vocabulary (ontology concepts, properties, classes, materials, models, calculators) by name or synonym.",
        "inputSchema": _schema({"query": {"type": "string"}, "limit": {"type": "integer", "minimum": 1, "maximum": 100}}, ["query"]),
    },
    {
        "name": "get_term",
        "description": "One vocabulary term with its synonyms, facets and ontology ids.",
        "inputSchema": _schema({"term_id": {"type": "string"}}, ["term_id"]),
    },
    {
        "name": "check_answerable",
        "description": "Cheap pre-flight for a free-text research question: which named terms the catalog covers, the joint reference/prediction/calculator check per property, the blockers, a verdict, and overlapping registered questions.",
        "inputSchema": _schema({"question": {"type": "string", "minLength": 1}}, ["question"]),
    },
    {
        "name": "list_questions",
        "description": "Registered research questions in rank order, optionally filtered by verdict (answerable_now, runnable, gated, unverified, blocked) or discovery chain (C1-C11).",
        "inputSchema": _schema({"verdict": {"type": "string"}, "chain": {"type": "string"}}),
    },
    {
        "name": "assess_question",
        "description": "Full assessment of one registered question: every requirement with its status, evidence paths, blockers and next steps.",
        "inputSchema": _schema({"question_id": {"type": "string"}}, ["question_id"]),
    },
    {
        "name": "explain_blockers",
        "description": "Just the blockers and the cheapest next steps for one registered question.",
        "inputSchema": _schema({"question_id": {"type": "string"}}, ["question_id"]),
    },
    {
        "name": "query_catalog",
        "description": "Catalog resources of one kind (reference, prediction, bound, capability, model, gate, claim, manifest, panel, measurement, formal, hypothesis) filtered by facets.",
        "inputSchema": _schema(
            {
                "kind": {"type": "string"},
                "property": {"type": "string"},
                "material": {"type": "string"},
                "class": {"type": "string"},
                "model": {"type": "string"},
                "capability": {"type": "string"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 200},
            },
            ["kind"],
        ),
    },
    {
        "name": "coverage_matrix",
        "description": "Per (class, property): certified reference materials, predicted materials and models, bound materials, and whether a calculator exists.",
        "inputSchema": _schema({"class": {"type": "string"}}),
    },
    {
        "name": "find_link_path",
        "description": "Shortest recorded link path between two nodes, e.g. question:<id> and concept:MC6, or property:C44 and concept:Z2.",
        "inputSchema": _schema({"start": {"type": "string"}, "goal": {"type": "string"}}, ["start", "goal"]),
    },
]


def call_tool(engine: Engine, name: str, args: dict[str, Any]) -> Any:
    if name == "check_readiness":
        return engine.readiness()
    if name == "search_terms":
        return [t.to_dict() for t in engine.vocabulary.search(str(args["query"]), int(args.get("limit", 20)))]
    if name == "get_term":
        term = engine.vocabulary.get(str(args["term_id"]))
        if term is None:
            raise KeyError(f"unknown term {args['term_id']}")
        return term.to_dict()
    if name == "check_answerable":
        return engine.ask(str(args["question"]))
    if name == "list_questions":
        return engine.list_questions(args.get("verdict"), args.get("chain"))
    if name in ("assess_question", "explain_blockers"):
        found = engine.assessment(str(args["question_id"]))
        if found is None:
            raise KeyError(f"unknown question {args['question_id']}")
        if name == "explain_blockers":
            return {k: found[k] for k in ("id", "verdict", "coverage", "blockers", "next_steps", "unblock")}
        return found
    if name == "query_catalog":
        from .facets import canonical_property

        facets = {k: args[k] for k in ("property", "material", "class", "model", "capability") if args.get(k)}
        if "property" in facets:
            facets["property"] = canonical_property(facets["property"]) or facets["property"]
        hits = engine.catalog.query(str(args["kind"]), **facets)
        limit = int(args.get("limit", 40))
        return {"total": len(hits), "resources": [r.to_dict() for r in hits[:limit]]}
    if name == "coverage_matrix":
        matrix = coverage_matrix(engine.catalog)
        if args.get("class"):
            return {args["class"]: matrix.get(args["class"], {})}
        return matrix
    if name == "find_link_path":
        return {"path": engine.graph.path(str(args["start"]), str(args["goal"]))}
    raise KeyError(f"unknown tool {name}")


def handle(engine: Engine, message: dict[str, Any]) -> dict[str, Any] | None:
    method = message.get("method")
    msg_id = message.get("id")
    is_request = "id" in message

    def ok(result: Any) -> dict[str, Any]:
        return {"jsonrpc": "2.0", "id": msg_id, "result": result}

    def err(code: int, text: str) -> dict[str, Any]:
        return {"jsonrpc": "2.0", "id": msg_id, "error": {"code": code, "message": text}}

    params_value = message.get("params")
    if params_value is not None and not isinstance(params_value, dict):
        return err(-32602, "params must be an object") if is_request else None

    if method == "initialize":
        requested = (message.get("params") or {}).get("protocolVersion")
        version = requested if requested in PROTOCOL_VERSIONS else PROTOCOL_VERSIONS[0]
        return ok(
            {
                "protocolVersion": version,
                "capabilities": {"tools": {"listChanged": False}},
                "serverInfo": SERVER_INFO,
                "instructions": INSTRUCTIONS,
            }
        )
    if method in ("notifications/initialized", "notifications/cancelled"):
        return None
    if method == "ping":
        return ok({})
    if method == "tools/list":
        return ok({"tools": TOOLS})
    if method == "tools/call":
        params = message.get("params") or {}
        name = str(params.get("name", ""))
        arguments = params.get("arguments") or {}
        if not isinstance(arguments, dict):
            return err(-32602, "arguments must be an object")
        if name not in {t["name"] for t in TOOLS}:
            return err(-32602, f"unknown tool {name}")
        try:
            result = call_tool(engine, name, arguments)
        except (KeyError, ValueError, OSError) as exc:
            text = engine.sources.redact(f"{type(exc).__name__}: {exc}")
            return ok({"content": [{"type": "text", "text": text}], "isError": True})
        text = json.dumps(result, ensure_ascii=False, sort_keys=True, indent=2)
        payload: dict[str, Any] = {"content": [{"type": "text", "text": text}], "isError": False}
        if isinstance(result, dict):
            payload["structuredContent"] = result
        return ok(payload)
    if not is_request:
        return None
    return err(-32601, f"method not found: {method}")


def serve(engine: Engine, stdin: TextIO | None = None, stdout: TextIO | None = None) -> int:
    reader = stdin or sys.stdin
    writer = stdout or sys.stdout
    for line in reader:
        line = line.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError as exc:
            response: dict[str, Any] | None = {
                "jsonrpc": "2.0",
                "id": None,
                "error": {"code": -32700, "message": f"parse error: {exc}"},
            }
        else:
            if not isinstance(message, dict):
                response = {
                    "jsonrpc": "2.0",
                    "id": None,
                    "error": {"code": -32600, "message": "batch requests are not supported"},
                }
            else:
                try:
                    response = handle(engine, message)
                except Exception as exc:  # noqa: BLE001 - one bad message must not end the server
                    response = (
                        {
                            "jsonrpc": "2.0",
                            "id": message.get("id"),
                            "error": {"code": -32603, "message": f"internal error: {type(exc).__name__}: {exc}"},
                        }
                        if "id" in message
                        else None
                    )
        if response is not None:
            writer.write(json.dumps(response, ensure_ascii=False) + "\n")
            writer.flush()
    return 0
