"""Command-line interface for the solvability engine.

Usage (from the Rhizo root after the port, or from research-engine/ in the
lupine-science staging copy)::

    python -m tools.solvability readiness  --rhizo-root R [--ledger-root L]
    python -m tools.solvability report     --rhizo-root R --ledger-root L --as-of 2026-11-28
    python -m tools.solvability report     --check        # regenerate and compare bytes
    python -m tools.solvability list       [--verdict runnable] [--chain C1]
    python -m tools.solvability assess     z2-soc-mae-ranking
    python -m tools.solvability ask        "Can CHGNet predict C44 for perovskites?"
    python -m tools.solvability terms      [query]
    python -m tools.solvability catalog    --kind reference --property C44
    python -m tools.solvability path       question:z2-soc-mae-ranking concept:MC6
    python -m tools.solvability diff       old-report.json new-report.json
    python -m tools.solvability mcp        # read-only MCP server on stdio
    python -m tools.solvability d1-schema  # the D1 table the --out-sql rows target

Exit codes: 0 ok; 1 stale output, readiness blockers or a failed check;
2 input or generation error. Roots come from flags or $LUPINE_RHIZO_ROOT,
$LUPINE_LEDGER_ROOT and $LUPINE_SOLVABILITY_EXTRA_ROOTS; there are no
default local paths.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path
from typing import Any

from .engine import Engine
from .lineage import load_json
from .report import build_report, check_outputs, json_text, write_outputs
from .sources import ENGINE_ROOT, discover
from .sqlout import D1_SCHEMA, report_to_sql

DEFAULT_JSON = ENGINE_ROOT / "data" / "solvability" / "report.v1.json"
DEFAULT_MD = ENGINE_ROOT / "docs" / "solvability" / "latest.md"
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def _common(parser: argparse.ArgumentParser) -> None:
    parser.add_argument("--rhizo-root", help="lupine-rhizo checkout (default: $LUPINE_RHIZO_ROOT)")
    parser.add_argument("--ledger-root", help="lupine-ledger checkout (default: $LUPINE_LEDGER_ROOT)")
    parser.add_argument(
        "--extra-root",
        action="append",
        default=[],
        metavar="NAME=PATH",
        help="an additional source root (repeatable), e.g. lupine=../lupine",
    )
    parser.add_argument("--registry-dir", help="directory holding questions/vocabulary/policy")


def parse_args(argv: list[str] | None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(prog="python -m tools.solvability", description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)

    p = sub.add_parser("readiness", help="pre-flight: are the inputs present and sound?")
    _common(p)

    p = sub.add_parser("report", help="assess every registered question and write the report")
    _common(p)
    p.add_argument("--as-of", help="report date YYYY-MM-DD (default with --check: the existing report's)")
    p.add_argument("--out-json", default=str(DEFAULT_JSON))
    p.add_argument("--out-md", default=str(DEFAULT_MD))
    p.add_argument("--no-md", action="store_true", help="skip the Markdown digest")
    p.add_argument("--out-sql", help="also write D1 INSERT statements to this file")
    p.add_argument("--d1", action="store_true", help="omit BEGIN/COMMIT for wrangler d1 execute")
    p.add_argument("--check", action="store_true", help="fail if generated files differ")

    p = sub.add_parser("list", help="list assessed questions in rank order")
    _common(p)
    p.add_argument("--verdict")
    p.add_argument("--chain")
    p.add_argument("--json", action="store_true")

    p = sub.add_parser("assess", help="full assessment of one registered question")
    _common(p)
    p.add_argument("question_id")

    p = sub.add_parser("ask", help="free-text answerability check")
    _common(p)
    p.add_argument("text")
    p.add_argument("--json", action="store_true")

    p = sub.add_parser("terms", help="search the vocabulary")
    _common(p)
    p.add_argument("query", nargs="?", default="")
    p.add_argument("--limit", type=int, default=25)

    p = sub.add_parser("catalog", help="query catalog resources")
    _common(p)
    p.add_argument("--kind", required=True)
    for facet in ("property", "material", "class", "model", "capability", "method"):
        p.add_argument(f"--{facet}")
    p.add_argument("--limit", type=int, default=40)

    p = sub.add_parser("path", help="shortest link path between two graph nodes")
    _common(p)
    p.add_argument("start")
    p.add_argument("goal")

    p = sub.add_parser("diff", help="verdict transitions between two reports")
    p.add_argument("old")
    p.add_argument("new")

    p = sub.add_parser("mcp", help="serve read-only tools over MCP stdio")
    _common(p)

    sub.add_parser("d1-schema", help="print the D1 table definition")
    return parser.parse_args(argv)


def _engine(args: argparse.Namespace) -> Engine:
    sources = discover(args.rhizo_root, args.ledger_root, args.extra_root, args.registry_dir)
    return Engine(sources)


def _print(doc: Any) -> None:
    sys.stdout.write(json_text(doc))


def cmd_report(args: argparse.Namespace) -> int:
    json_path, md_path = Path(args.out_json), (None if args.no_md else Path(args.out_md))
    as_of = args.as_of
    if as_of is None and args.check and json_path.is_file():
        as_of = load_json(json_path).get("as_of")
    if not as_of or not DATE_RE.match(as_of):
        print("report: --as-of YYYY-MM-DD is required (the engine never reads the clock)", file=sys.stderr)
        return 2
    sources = discover(args.rhizo_root, args.ledger_root, args.extra_root, args.registry_dir)
    if sources.rhizo is None:
        print("report: no Rhizo root; pass --rhizo-root or set LUPINE_RHIZO_ROOT", file=sys.stderr)
        return 2
    report = build_report(sources, as_of)
    if args.check:
        stale = check_outputs(report, json_path, md_path)
        for path in stale:
            print(f"stale generated file: {path}", file=sys.stderr)
        if stale:
            print("run `python -m tools.solvability report` to refresh", file=sys.stderr)
            return 1
        print(json.dumps({"check": "ok", "questions": report["summary"]["questions"]}))
        return 0
    written = write_outputs(report, json_path, md_path)
    if args.out_sql:
        Path(args.out_sql).write_text(report_to_sql(report, transaction=not args.d1), encoding="utf-8")
        written.append(Path(args.out_sql))
    summary = {
        "written": [p.name for p in written],
        "by_verdict": report["summary"]["by_verdict"],
        "ready": report["readiness"]["ready"],
    }
    print(json.dumps(summary, sort_keys=True))
    if not report["readiness"]["ready"]:
        for b in report["readiness"]["blockers"]:
            print(f"readiness blocker: {b}", file=sys.stderr)
        return 1
    return 0


def cmd_diff(args: argparse.Namespace) -> int:
    old = {q["id"]: q for q in load_json(Path(args.old))["questions"]}
    new = {q["id"]: q for q in load_json(Path(args.new))["questions"]}
    changes = []
    for qid in sorted(set(old) | set(new)):
        a, b = old.get(qid), new.get(qid)
        if a is None or b is None:
            changes.append({"id": qid, "change": "added" if a is None else "removed"})
        elif a["verdict"] != b["verdict"] or a["coverage"] != b["coverage"]:
            changes.append(
                {
                    "id": qid,
                    "from": a["verdict"],
                    "to": b["verdict"],
                    "coverage": [a["coverage"], b["coverage"]],
                }
            )
    _print({"changes": changes})
    return 0


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    try:
        if args.command == "d1-schema":
            sys.stdout.write(D1_SCHEMA)
            return 0
        if args.command == "diff":
            return cmd_diff(args)
        if args.command == "report":
            return cmd_report(args)
        engine = _engine(args)
        if args.command == "mcp":
            from .mcp_server import serve

            return serve(engine)
        if engine.sources.rhizo is None:
            print("no Rhizo root; pass --rhizo-root or set LUPINE_RHIZO_ROOT", file=sys.stderr)
            return 2
        if args.command == "readiness":
            ready = engine.readiness()
            _print(ready)
            return 0 if ready["ready"] else 1
        if args.command == "list":
            rows = engine.list_questions(args.verdict, args.chain)
            if args.json:
                _print(rows)
            else:
                for r in rows:
                    nxt = f" -> {r['next_step']}" if r["next_step"] else ""
                    print(f"{r['rank']:>3}  {r['verdict']:<15} {r['coverage']:.2f}  {r['id']}{nxt}")
            return 0
        if args.command == "assess":
            found = engine.assessment(args.question_id)
            if found is None:
                print(f"unknown question {args.question_id}", file=sys.stderr)
                return 2
            _print(found)
            return 0
        if args.command == "ask":
            result = engine.ask(args.text)
            if args.json:
                _print(result)
            else:
                print(f"verdict: {result['verdict']}  coverage: {result['coverage']:.2f}")
                for e in result["entities"]:
                    print(f"  {e['status']:<12} {e['term']}  ({e['text']}; {e['certified']}/{e['resources']} certified)")
                for b in result["blockers"]:
                    print(f"  {b}")
                for c in result["caveats"]:
                    print(f"  note: {c}")
                for r in result["related_questions"]:
                    print(f"  related: {r['id']} [{r['verdict']}]")
            return 0
        if args.command == "terms":
            terms = engine.vocabulary.search(args.query, args.limit) if args.query else list(
                engine.vocabulary.terms.values()
            )[: args.limit]
            _print([t.to_dict() for t in terms])
            return 0
        if args.command == "catalog":
            facets = {
                k: getattr(args, k.replace("class", "class_") if k == "class" else k, None)
                for k in ("property", "material", "model", "capability", "method")
            }
            facets["class"] = getattr(args, "class", None)
            facets = {k: v for k, v in facets.items() if v}
            if "property" in facets:
                from .facets import canonical_property

                facets["property"] = canonical_property(facets["property"]) or facets["property"]
            hits = engine.catalog.query(args.kind, **facets)
            _print({"total": len(hits), "resources": [r.to_dict() for r in hits[: args.limit]]})
            return 0
        if args.command == "path":
            hops = engine.graph.path(args.start, args.goal)
            _print({"path": hops})
            return 0 if hops is not None else 1
    except (ValueError, KeyError, OSError) as exc:
        print(f"{args.command} failed: {type(exc).__name__}: {exc}", file=sys.stderr)
        return 2
    return 2
