"""Build, render and check the solvability report.

Outputs (both deterministic and byte-stable for a given set of inputs):

* ``data/solvability/report.v1.json`` (schema ``lupine.solvability.report.v1``)
* ``docs/solvability/latest.md`` (a human digest of the same content)

The report embeds the commit of every input root, the hash of the ontology
and of the engine's own registry files, and the caller-supplied ``as_of``
date. It never reads the clock, so ``--check`` can regenerate it and compare
bytes.
"""

from __future__ import annotations

import json
from collections import Counter, defaultdict
from pathlib import Path
from typing import Any

from . import __version__
from . import facets as F
from .assess import (
    assess_all,
    assessment_to_dict,
    load_policy,
    load_questions,
    unchecked_sources,
    validate_questions,
)
from .catalog import Catalog, build_catalog
from .lineage import sha256_file
from .model import ANSWERABLE_NOW, BLOCKED, GATED, RUNNABLE, UNVERIFIED_VERDICT, VERDICT_RANK, VERDICTS, Assessment
from .ontology import Ontology, load_ontology
from .resolve import Context
from .sources import SourceSet, git_fingerprint, readiness

REPORT_SCHEMA = "lupine.solvability.report.v1"
ADVISORY = (
    "Planning aid. A verdict says whether the inputs to answer a question are in hand; it is not "
    "evidence, it is not a result, and it never changes a claim, ledger or readiness status. "
    "Status changes still need a new EvidenceBundle through the ingester."
)
MATRIX_PROPERTIES = (
    "a0", "B0", "B0_prime", "C11", "C12", "C44", "E_coh", "E_vac", "gamma_100", "gamma_110",
    "gamma_111", "SFE", "H_form", "E_mig", "E_schottky", "E_ads", "MCA", "T_c", "T_melt",
    "alpha_300K", "omega_phonon", "forces", "band_gap",
)


def json_text(doc: Any) -> str:
    return json.dumps(doc, ensure_ascii=False, indent=2, sort_keys=True) + "\n"


def coverage_matrix(catalog: Catalog) -> dict[str, dict[str, dict[str, Any]]]:
    matrix: dict[str, dict[str, dict[str, Any]]] = defaultdict(dict)
    calc_props = {
        p: sorted({s for r in catalog.query("capability", properties=p) if r.certified for s in r.facet_values("structures")})
        for p in MATRIX_PROPERTIES
    }
    certified_calcs = {
        p: [r for r in catalog.query("capability", properties=p) if r.certified] for p in MATRIX_PROPERTIES
    }

    def has_calc(prop: str, cls: str) -> bool:
        # A calculator counts for a class only when it is structure-agnostic
        # or lists a structure of that class (no hcp surface calculator, say).
        wanted = F.class_structures(cls)
        return any(
            not r.facet_values("structures") or (wanted & set(r.facet_values("structures")))
            for r in certified_calcs[prop]
        )

    classes = sorted(set(catalog.facet_values("reference", "class")) | set(catalog.facet_values("prediction", "class")))
    for cls in classes:
        for prop in MATRIX_PROPERTIES:
            refs = [r for r in catalog.query("reference", property=prop, **{"class": cls}) if r.certified]
            refs_any = catalog.query("reference", property=prop, **{"class": cls})
            preds = [r for r in catalog.query("prediction", property=prop, **{"class": cls}) if r.certified]
            bound = [r for r in catalog.query("bound", property=prop, **{"class": cls}) if r.certified]
            if not (refs_any or preds or bound):
                continue
            cell = {
                "reference_materials": len({m for r in refs for m in r.facet_values("material")}),
                "uncertified_reference_materials": len(
                    {m for r in refs_any if not r.certified for m in r.facet_values("material")}
                    - {m for r in refs for m in r.facet_values("material")}
                ),
                "prediction_materials": len({m for r in preds for m in r.facet_values("material")}),
                "prediction_models": len({m for r in preds for m in r.facet_values("model")}),
                "bound_materials": len({m for r in bound for m in r.facet_values("material")}),
                "calculator": has_calc(prop, cls),
            }
            if calc_props[prop]:
                cell["calculator_structures"] = calc_props[prop]
            matrix[cls][prop] = cell
    return {k: dict(sorted(v.items())) for k, v in sorted(matrix.items())}


def chain_rollup(assessments: list[Assessment], ontology: Ontology) -> list[dict[str, Any]]:
    rows = []
    for c in ontology.raw.get("discoveryChains", []):
        cid = c["id"]
        bound = [a for a in assessments if cid in a.question.bindings.get("chains", [])]
        by_verdict = Counter(a.verdict for a in bound)
        best = min((a.verdict for a in bound), key=lambda v: VERDICT_RANK[v], default=None)
        concept = ontology.get(cid)
        rows.append(
            {
                "id": cid,
                "capability": c.get("capability", ""),
                "class": c.get("class", ""),
                "ontology_readiness": c.get("readiness"),
                "acceptance_tests": concept.links.get("acceptanceTests", []) if concept else [],
                "questions": [a.question.id for a in bound],
                "by_verdict": {v: by_verdict[v] for v in VERDICTS if by_verdict[v]},
                "best_verdict": best,
            }
        )
    return rows


def build_report(sources: SourceSet, as_of: str) -> dict[str, Any]:
    catalog = build_catalog(sources)
    ontology = load_ontology(sources)
    policy = load_policy(sources.registry_dir, sources.rhizo)
    questions, _doc = load_questions(sources.registry_dir)

    problems = validate_questions(questions, ontology, sources.cited_exists)
    ctx = Context(catalog=catalog, sources=sources, policy=policy)
    assessments = assess_all(questions, ctx, ontology)
    ready = readiness(sources, catalog.counts())
    for name, entry in catalog.adapter_report.items():
        for err in entry.get("errors", []):
            ready["blockers"].append(f"adapter {name} failed: {err}")
    ready["unverified"].extend(unchecked_sources(questions, sources))
    if problems:
        ready["blockers"].append(f"{len(problems)} question-registry problem(s); see registry_problems")
    ready["ready"] = not ready["blockers"]

    by_verdict = Counter(a.verdict for a in assessments)
    registry_files = {
        name: sha256_file(sources.registry_dir / name)
        for name in ("questions.v1.json", "vocabulary.v1.json", "policy.v1.json")
    }
    return {
        "schema": REPORT_SCHEMA,
        "as_of": as_of,
        "advisory": ADVISORY,
        "engine": {"version": __version__, "registry": registry_files},
        "sources": {
            "rhizo": git_fingerprint(sources.rhizo),
            "ledger": git_fingerprint(sources.ledger),
            "extras": {k: git_fingerprint(v) for k, v in sorted(sources.extras.items())},
            "ontology": {
                "source": ontology.source,
                "sha256": ontology.sha256,
                "verified": ontology.verified,
                "verification": ontology.verification,
            },
        },
        "readiness": ready,
        "registry_problems": problems,
        "catalog": {"counts": catalog.counts(), "adapters": catalog.adapter_report},
        "summary": {
            "questions": len(assessments),
            "by_verdict": {v: by_verdict[v] for v in VERDICTS},
            "answerable_now": [a.question.id for a in assessments if a.verdict == ANSWERABLE_NOW],
            "runnable": [a.question.id for a in assessments if a.verdict == RUNNABLE],
            "gated": [a.question.id for a in assessments if a.verdict == GATED],
            "unverified": [a.question.id for a in assessments if a.verdict == UNVERIFIED_VERDICT],
            "blocked": [a.question.id for a in assessments if a.verdict == BLOCKED],
            "mean_coverage": round(sum(a.coverage for a in assessments) / len(assessments), 4)
            if assessments else 0.0,
        },
        "chains": chain_rollup(assessments, ontology),
        "coverage_matrix": coverage_matrix(catalog),
        "questions": [assessment_to_dict(a, ontology) for a in assessments],
    }


# ---------------------------------------------------------------------------
# Markdown digest
# ---------------------------------------------------------------------------

VERDICT_TITLES = {
    ANSWERABLE_NOW: "Answerable now (no new compute)",
    RUNNABLE: "Runnable (inputs in hand; compute inside the autonomy budget)",
    GATED: "Gated on an owner decision",
    UNVERIFIED_VERDICT: "Unverified (an input cannot be checked from what this run was given)",
    BLOCKED: "Blocked (cheapest unblocking steps first)",
}


def _cell(text: Any) -> str:
    return str(text).replace("|", "\\|").replace("\n", " ")


def render_markdown(report: dict[str, Any]) -> str:
    lines: list[str] = []
    add = lines.append
    src = report["sources"]
    rhizo = src["rhizo"].get("commit") or ("this commit" if src["rhizo"].get("self") else "unknown")
    ledger = src["ledger"].get("commit") or "not supplied"
    s = report["summary"]
    add("# Solvability report")
    add("")
    add(f"As of {report['as_of']}. Generated by the solvability engine {report['engine']['version']} from")
    add(f"lupine-rhizo `{rhizo[:12]}` and lupine-ledger `{ledger[:12]}` (ontology")
    add(f"`{src['ontology']['sha256'][:19]}`, {src['ontology']['verification']}).")
    add("")
    add(f"> {report['advisory']}")
    add("")
    add("## Summary")
    add("")
    add(f"{s['questions']} registered questions; mean coverage {s['mean_coverage']:.2f}.")
    add("")
    add("| Verdict | Questions |")
    add("| --- | --- |")
    for v in VERDICTS:
        add(f"| {v} | {s['by_verdict'][v]} |")
    add("")
    r = report["readiness"]
    add(f"Readiness: {'ready' if r['ready'] else 'NOT ready'}.")
    for b in r["blockers"]:
        add(f"- Blocker: {b}")
    for u in r["unverified"]:
        add(f"- Unverified: {u}")
    add("")

    by_verdict: dict[str, list[dict[str, Any]]] = defaultdict(list)
    for q in report["questions"]:
        by_verdict[q["verdict"]].append(q)
    for verdict in VERDICTS:
        items = by_verdict.get(verdict, [])
        if not items:
            continue
        add(f"## {VERDICT_TITLES[verdict]}")
        add("")
        add("| # | Question | Chain | Coverage | What remains |")
        add("| --- | --- | --- | --- | --- |")
        for q in items:
            chains = ", ".join(q["bindings"].get("chains", [])) or "-"
            required = [st for st in q["next_steps"] if not st.get("optional")]
            optional = [st for st in q["next_steps"] if st.get("optional")]
            if required:
                first = required[0]
                more = f" (+{len(required) - 1} more)" if len(required) > 1 else ""
                cost = f", ~${first['cost_usd']:,.2f}" if first.get("cost_usd") else ""
                remains = f"{first['action']} [{first['kind']}, {first['effort']}{cost}]{more}"
            else:
                remains = "Nothing required: run the analysis"
            if optional:
                remains += f" (optional: {optional[0]['action']}" + (
                    f" +{len(optional) - 1} more)" if len(optional) > 1 else ")"
                )
            add(
                f"| {q['rank']} | **{_cell(q['id'])}**: {_cell(q['title'])} | {chains} | "
                f"{q['coverage']:.2f} | {_cell(remains)} |"
            )
        add("")

    add("## Discovery chains")
    add("")
    add("| Chain | Capability | Ontology readiness | Questions | Best verdict |")
    add("| --- | --- | --- | --- | --- |")
    for c in report["chains"]:
        add(
            f"| {c['id']} | {_cell(c['capability'])} | {_cell(c['ontology_readiness'] or '-')} | "
            f"{len(c['questions'])} | {c['best_verdict'] or 'no registered question'} |"
        )
    add("")
    add("## Coverage matrix")
    add("")
    add("Each cell is certified reference materials / predicted materials (models) / bound materials;")
    add("`calc` marks a property some calculator can produce. Only non-empty cells are listed.")
    add("")
    add("| Class | Property | References | Predictions | Bound | calc |")
    add("| --- | --- | --- | --- | --- | --- |")
    for cls, props in report["coverage_matrix"].items():
        for prop, cell in props.items():
            unc = cell.get("uncertified_reference_materials", 0)
            ref = f"{cell['reference_materials']}" + (f" (+{unc} uncertified)" if unc else "")
            add(
                f"| {cls} | {prop} | {ref} | {cell['prediction_materials']} ({cell['prediction_models']}) | "
                f"{cell['bound_materials']} | {'yes' if cell['calculator'] else 'no'} |"
            )
    add("")
    if report["registry_problems"]:
        add("## Registry problems")
        add("")
        for p in report["registry_problems"]:
            add(f"- {p}")
        add("")
    add("## How to read this")
    add("")
    add("- **answerable_now**: every input is on disk and certified; the work left is analysis.")
    add("- **runnable**: inputs are in hand; compute is still needed but fits the autonomy budget.")
    add("- **gated**: technically ready; an owner decision or a spend above the limit is outstanding.")
    add(
        "- **unverified**: an input cannot be checked from what this run was given (a missing root, "
        "unrecorded compute hours or tier, or unknown tier availability)."
    )
    add("- **blocked**: an input is missing or uncertified; the first step listed is the cheapest.")
    add("")
    return "\n".join(lines).rstrip() + "\n"


# ---------------------------------------------------------------------------
# Writing and checking
# ---------------------------------------------------------------------------


def write_outputs(report: dict[str, Any], json_path: Path, md_path: Path | None) -> list[Path]:
    written = []
    json_path.parent.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json_text(report), encoding="utf-8")
    written.append(json_path)
    if md_path is not None:
        md_path.parent.mkdir(parents=True, exist_ok=True)
        md_path.write_text(render_markdown(report), encoding="utf-8")
        written.append(md_path)
    return written


def check_outputs(report: dict[str, Any], json_path: Path, md_path: Path | None) -> list[str]:
    stale = []
    if not json_path.is_file() or json_path.read_text(encoding="utf-8") != json_text(report):
        stale.append(str(json_path))
    if md_path is not None and (
        not md_path.is_file() or md_path.read_text(encoding="utf-8") != render_markdown(report)
    ):
        stale.append(str(md_path))
    return stale


__all__ = ["build_report", "render_markdown", "write_outputs", "check_outputs", "json_text", "F"]
