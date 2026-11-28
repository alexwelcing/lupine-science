"""Assess registered research questions: verdict, coverage, blockers, next steps.

The registry ``data/solvability/questions.v1.json`` lists each open research
item with the typed requirements it needs. :func:`assess_question` resolves
every requirement and folds the results:

* **coverage** is ``met / required`` over non-optional requirements, the same
  1/n grade an answerability check reports over a question's entities;
* the **verdict** is the first rule that fires: any unmet or uncertified
  input -> ``blocked``; any input this run cannot see -> ``unverified``; any
  owner decision outstanding -> ``gated``; any compute still to spend ->
  ``runnable``; otherwise ``answerable_now``;
* **blockers** use the line format ``INCOMPLETE: <requirement> | <what is
  missing>`` so a scheduler can consume them as gap records;
* **next steps** are the remediations of every non-met requirement, cheapest
  first, with known costs summed. Compute steps come after the other steps
  (compute is spent once its preconditions hold), and a remediation's
  ``after`` list moves a step behind the steps it depends on. Requirements
  in the same missing root share one ``checkout:<root>`` step (``also``
  lists them); an authored remediation for one of them follows the
  checkout, since the work it names may be missing there too;
* the **autonomy limit** applies to a question's total met compute spend, so
  splitting a job across requirements cannot hide an over-limit total. A
  spend capped by an approved ceiling (``budget_from``) is already approved
  and is not counted again;
* **optional steps**: when a question can proceed (answerable_now or
  runnable), the authored remediations of its non-met optional requirements
  (output markers such as an ingested bundle) are listed after the required
  steps with ``optional: true``. They never count toward ``unblock``.

Questions are ranked by (verdict, unblock effort, number of steps, known
cost, execution effort, value, chain priority, id). The ranking is a
planning order, not a scientific judgement.
"""

from __future__ import annotations

import re
from dataclasses import replace
from pathlib import Path
from typing import Any

from .lineage import load_json, resolve_pointer
from .model import (
    ANSWERABLE_NOW,
    BLOCKED,
    EFFORT_RANK,
    GATED,
    MET,
    NEEDS_APPROVAL,
    REMEDIATION_KINDS,
    REQUIREMENT_KINDS,
    RUNNABLE,
    UNCERTIFIED,
    UNMET,
    UNVERIFIED,
    UNVERIFIED_VERDICT,
    VERDICT_RANK,
    Assessment,
    Question,
    Remediation,
    Requirement,
)
from .ontology import Ontology
from .resolve import REQUIRED_SPEC, Context, _climbs, approved_spend, authored_checkout, resolve

QUESTIONS_SCHEMA = "lupine.solvability.questions.v1"
POLICY_SCHEMA = "lupine.solvability.policy.v1"

VALUE_RANK = {
    "confirmatory": 4,
    "replication": 3,
    "descriptive": 2,
    "integrity": 2,
    "formal": 1,
    "infrastructure": 1,
}
QUESTION_KINDS = ("campaign", "hypothesis", "binding", "integrity", "formal", "chain", "capability")
STAGES = (
    "idea",
    "planned",
    "draft",
    "prepared",
    "registered",
    "queued",
    "running",
    "deferred",
    "open",
    "abstained",
    "stopped",
    "unrecovered",
)
BINDING_KEYS = ("errorTypes", "emblems", "materialClasses", "chains", "acceptanceTests", "dataLevers", "killCriteria")
REQUIREMENT_META = ("id", "kind", "why", "optional", "remediation")
ID_RE = re.compile(r"^[a-z0-9][a-z0-9.-]*$")


class RegistryError(ValueError):
    pass


def _resolve_refs(value: Any, rhizo: Path | None, trail: str) -> Any:
    """Replace {"from": path, "pointer": ptr} values with the referenced number."""
    if isinstance(value, dict) and "from" in value and "pointer" in value:
        if rhizo is None:
            raise RegistryError(f"policy {trail} reads {value['from']} but no Rhizo root was given")
        target = rhizo / str(value["from"])
        if not target.is_file():
            raise RegistryError(f"policy {trail} reads {value['from']}, which does not exist")
        resolved = resolve_pointer(load_json(target), str(value["pointer"]))
        if not isinstance(resolved, (int, float)):
            raise RegistryError(f"policy {trail}: {value['from']}{value['pointer']} is not a number")
        return resolved
    if isinstance(value, dict):
        return {k: _resolve_refs(v, rhizo, f"{trail}.{k}") for k, v in value.items()}
    return value


def load_policy(registry_dir: Path, rhizo: Path | None = None) -> dict[str, Any]:
    policy = load_json(registry_dir / "policy.v1.json")
    if policy.get("schema") != POLICY_SCHEMA:
        raise RegistryError(f"policy.v1.json schema must be {POLICY_SCHEMA}")
    resolved = dict(policy)
    resolved["autonomy_limit_usd"] = _resolve_refs(policy.get("autonomy_limit_usd", 0), rhizo, "autonomy_limit_usd")
    resolved["compute_tiers"] = _resolve_refs(policy.get("compute_tiers", {}), rhizo, "compute_tiers")
    return resolved


def parse_question(raw: dict[str, Any]) -> Question:
    requirements = []
    for item in raw.get("requirements", []):
        spec = {k: v for k, v in item.items() if k not in REQUIREMENT_META}
        requirements.append(
            Requirement(
                id=str(item["id"]),
                kind=str(item["kind"]),
                spec=spec,
                why=str(item.get("why", "")),
                remediation=Remediation.from_dict(item.get("remediation")),
                optional=bool(item.get("optional", False)),
            )
        )
    return Question(
        id=str(raw["id"]),
        title=str(raw["title"]),
        question=str(raw["question"]),
        kind=str(raw["kind"]),
        stage=str(raw["stage"]),
        requirements=requirements,
        bindings={str(k): [str(v) for v in vals] for k, vals in sorted((raw.get("bindings") or {}).items())
                  if vals},
        sources=[str(s) for s in raw.get("sources", [])],
        ledger_status=raw.get("ledger_status"),
        value=str(raw.get("value", "descriptive")),
        effort=str(raw.get("effort", "M")),
        notes=str(raw.get("notes", "")),
        terms=[str(t) for t in raw.get("terms", [])],
    )


def load_questions(registry_dir: Path) -> tuple[list[Question], dict[str, Any]]:
    doc = load_json(registry_dir / "questions.v1.json")
    if doc.get("schema") != QUESTIONS_SCHEMA:
        raise RegistryError(f"questions.v1.json schema must be {QUESTIONS_SCHEMA}")
    questions = [parse_question(q) for q in doc.get("questions", [])]
    return questions, doc


def validate_questions(
    questions: list[Question], ontology: Ontology | None, sources_check: Any = None
) -> list[str]:
    """Return a list of registry problems (empty when the registry is sound)."""
    problems: list[str] = []
    seen: set[str] = set()
    for q in questions:
        if not ID_RE.match(q.id):
            problems.append(f"{q.id}: id must match {ID_RE.pattern}")
        if q.id in seen:
            problems.append(f"{q.id}: duplicate question id")
        seen.add(q.id)
        if q.kind not in QUESTION_KINDS:
            problems.append(f"{q.id}: unknown kind {q.kind!r}")
        if q.stage not in STAGES:
            problems.append(f"{q.id}: unknown stage {q.stage!r}")
        if q.value not in VALUE_RANK:
            problems.append(f"{q.id}: unknown value {q.value!r}")
        if q.effort not in EFFORT_RANK:
            problems.append(f"{q.id}: unknown effort {q.effort!r}")
        if not q.requirements:
            problems.append(f"{q.id}: no requirements")
        elif all(r.optional for r in q.requirements):
            problems.append(f"{q.id}: every requirement is optional")
        req_ids: set[str] = set()
        for r in q.requirements:
            if r.kind not in REQUIREMENT_KINDS:
                problems.append(f"{q.id}/{r.id}: unknown requirement kind {r.kind!r}")
            if r.id in req_ids:
                problems.append(f"{q.id}/{r.id}: duplicate requirement id")
            req_ids.add(r.id)
            if r.remediation and r.remediation.effort not in EFFORT_RANK:
                problems.append(f"{q.id}/{r.id}: unknown remediation effort {r.remediation.effort!r}")
            if r.remediation and r.remediation.kind not in REMEDIATION_KINDS:
                problems.append(f"{q.id}/{r.id}: unknown remediation kind {r.remediation.kind!r}")
            problems.extend(f"{q.id}/{r.id}: {p}" for p in _spec_problems(r))
        all_ids = {r.id for r in q.requirements}
        kinds = {r.id: r.kind for r in q.requirements}
        capped: dict[str, str] = {}
        for r in q.requirements:
            for dep in (r.remediation.after if r.remediation else ()):
                if dep == r.id or dep not in all_ids:
                    problems.append(f"{q.id}/{r.id}: remediation.after names {dep!r}, not another requirement")
            if r.kind == "compute" and "budget_from" in r.spec:
                src = str(r.spec["budget_from"])
                approval = next((x for x in q.requirements if x.id == src), None)
                if kinds.get(src) != "approval":
                    problems.append(f"{q.id}/{r.id}: budget_from names {src!r}, not an approval requirement")
                elif not isinstance(approval.spec.get("cost_usd"), (int, float)) or isinstance(
                    approval.spec["cost_usd"], bool
                ) or approval.spec["cost_usd"] <= 0:
                    problems.append(f"{q.id}/{r.id}: budget_from approval {src!r} records no positive cost_usd")
                elif approval.optional:
                    problems.append(
                        f"{q.id}/{r.id}: budget_from approval {src!r} is optional; "
                        "the ceiling it gates must be a scored requirement"
                    )
                if not r.spec.get("hours_unknown"):
                    problems.append(f"{q.id}/{r.id}: budget_from applies only with hours_unknown")
                if src in capped:
                    problems.append(
                        f"{q.id}/{r.id}: budget_from {src!r} already caps {capped[src]}; "
                        "one approved ceiling caps one compute requirement"
                    )
                capped.setdefault(src, r.id)
            if r.kind == "compute" and not r.spec.get("tier") and any(
                r.spec.get(k) for k in ("budget_from", "vcpu_hours", "gpu_hours")
            ):
                problems.append(f"{q.id}/{r.id}: a compute with budget_from or recorded hours needs a tier")
        if _after_cycle(q.requirements):
            problems.append(f"{q.id}: remediation.after has a cycle")
        for key in sorted(set(q.bindings) - set(BINDING_KEYS)):
            problems.append(f"{q.id}: unknown binding key {key!r}")
        if ontology is not None:
            for key, ids in q.bindings.items():
                for cid in ids:
                    if not ontology.valid(cid):
                        problems.append(f"{q.id}: binding {key}={cid} is not an ontology id")
        if sources_check is not None:
            for ref in q.sources:
                if not sources_check(ref):
                    problems.append(f"{q.id}: cited source {ref} does not exist")
    return problems


def unchecked_sources(questions: list[Question], sources: Any) -> list[str]:
    """Readiness notes for cited sources in roots this run was not given:
    validate_questions counts them as present because their absence cannot
    be shown, so readiness says they were not checked."""
    roots = sources.unchecked_roots(ref for q in questions for ref in q.sources)
    return [f"cited sources in root(s) {', '.join(roots)} not checked: root not given"] if roots else []


def _spec_problems(req: Requirement) -> list[str]:
    """Spec errors that would make a requirement resolve as malformed:
    missing required fields, bad regexes, bad globs, malformed pins."""
    out: list[str] = []
    for key in REQUIRED_SPEC.get(req.kind, ()):
        if not any(req.spec.get(a) for a in key.split("|")):
            out.append(f"needs {key.replace('|', ' or ')}")
    glob = req.spec.get("glob")
    if glob is not None and not (
        isinstance(glob, str) and glob or isinstance(glob, list) and glob and all(isinstance(g, str) and g for g in glob)
    ):
        out.append("glob must be a non-empty string or a non-empty list of strings")
    excl = req.spec.get("exclude_materials_of")
    if excl is not None and not (isinstance(excl, list) and excl and all(isinstance(x, str) and x for x in excl)):
        out.append("exclude_materials_of must be a non-empty list of repository paths")
    specs = [req.spec]
    if isinstance(req.spec.get("record"), dict):
        specs.append(req.spec["record"])
    for spec in specs:
        if spec is not req.spec or req.kind == "artifact":
            for key in ("path", "glob"):
                values = spec.get(key)
                for value in values if isinstance(values, list) else [values] if isinstance(values, str) else []:
                    if _climbs(value):
                        out.append(f"{key} {value} climbs out of its root ('..' or an absolute path)")
        for key in ("must_contain", "must_not_contain"):
            if key in spec:
                try:
                    re.compile(str(spec[key]))
                except re.error as exc:
                    out.append(f"{key} is not a valid regex ({exc})")
        pins = spec.get("pins")
        if pins is not None:
            if not isinstance(pins, list) or not pins:
                out.append("pins must be a non-empty list")
            else:
                for i, pin in enumerate(pins):
                    if not isinstance(pin, dict) or "hash_pointer" not in pin or not (
                        ("path" in pin) ^ ("path_pointer" in pin)
                    ):
                        out.append(f"pins[{i}] needs hash_pointer and exactly one of path, path_pointer")
        sup = spec.get("skip_superseded")
        if sup is not None and not (
            isinstance(sup, dict) and "id_pointer" in sup and "supersedes_pointer" in sup
        ):
            out.append("skip_superseded needs id_pointer and supersedes_pointer")
    return out


def _after_cycle(requirements: list[Requirement]) -> bool:
    deps = {r.id: set(r.remediation.after) if r.remediation else set() for r in requirements}
    state: dict[str, int] = {}

    def visit(node: str) -> bool:
        if state.get(node) == 1:
            return True
        if state.get(node) == 2 or node not in deps:
            return False
        state[node] = 1
        if any(visit(d) for d in sorted(deps[node])):
            return True
        state[node] = 2
        return False

    return any(visit(n) for n in sorted(deps))


def _order_steps(steps: list[dict[str, Any]], after: dict[str, tuple[str, ...]]) -> list[dict[str, Any]]:
    """Cheapest first, compute last, then honour each step's ``after`` list.

    A stable topological pass: repeatedly take the first step (in the cheap
    order) whose dependencies among the listed steps are already placed. A
    dependency that is met (absent from ``steps``) does not hold a step back.
    """
    ordered = sorted(
        steps,
        key=lambda s: (
            s["kind"] in ("compute", "hardware"),
            EFFORT_RANK.get(s["effort"], 9),
            s.get("cost_usd", 0.0),
            s["requirement"],
        ),
    )
    present = {rid for s in ordered for rid in (s["requirement"], *s.get("also", ()))}
    # A checkout marks the requirements it lets the engine verify as done,
    # unless one has its own (authored) step, which must be placed first.
    own = {s["requirement"] for s in ordered}
    placed: list[dict[str, Any]] = []
    done: set[str] = set()
    pending = list(ordered)
    while pending:
        for i, step in enumerate(pending):
            deps = {d for d in after.get(step["requirement"], ()) if d in present}
            if deps <= done:
                break
        else:  # a cycle (validate_questions reports it): keep the cheap order
            i = 0
        step = pending.pop(i)
        placed.append(step)
        done.add(step["requirement"])
        done.update(a for a in step.get("also", ()) if a not in own)
    return placed


def _step(rid: str, status: str, rem: Remediation, cost: float | None = None) -> dict[str, Any]:
    step: dict[str, Any] = {"requirement": rid, "status": status, "action": rem.action, "kind": rem.kind, "effort": rem.effort}
    cost = rem.cost_usd if rem.cost_usd is not None else cost
    if cost is not None:
        step["cost_usd"] = round(float(cost), 2)
    if rem.compute_hours is not None:
        step["compute_hours"] = round(float(rem.compute_hours), 2)
    return step


def _build_steps(results: list) -> tuple[list[dict[str, Any]], dict[str, tuple[str, ...]]]:
    """The steps for non-met results, and each step's ``after`` list.

    Requirements in a root this run was not given share one
    ``checkout:<root>`` step; its ``also`` lists the requirements it lets
    the engine verify. An author's remediation that already says how to
    supply the root stands in for the generic checkout text. Any other
    authored remediation for such a requirement is still listed, after the
    checkout, because the work it names may be missing in that root too (a
    runner the sources call uncommitted is not committed by a checkout).
    """
    steps: list[dict[str, Any]] = []
    after: dict[str, tuple[str, ...]] = {}
    by_root: dict[str, list] = {}
    for r in sorted(results, key=lambda r: r.requirement.id):
        if r.missing_root is not None:
            by_root.setdefault(r.missing_root, []).append(r)
            continue
        rid = r.requirement.id
        rem = r.remediation or Remediation(action=f"Resolve {rid}.", kind="authoring", effort="M")
        step = _step(rid, r.status, rem, r.cost_usd)
        if rem.after:
            step["after"] = list(rem.after)
            after[rid] = rem.after
        steps.append(step)
    for root, members in sorted(by_root.items()):
        key = f"checkout:{root}"
        source = next((r for r in members if authored_checkout(r.requirement, root)), None)
        rem = source.requirement.remediation if source is not None else members[0].remediation
        checkout = _step(key, UNVERIFIED, rem or Remediation(f"Supply the '{root}' root.", "provenance_recovery", "S"))
        checkout["also"] = [r.requirement.id for r in members]
        steps.append(checkout)
        for r in members:
            authored = r.requirement.remediation
            if authored is None or r is source:
                continue
            rid = r.requirement.id
            step = _step(rid, r.status, authored)
            step["after"] = [key, *authored.after]
            after[rid] = tuple(step["after"])
            steps.append(step)
    return steps, after


def _verdict(results: list) -> str:
    required = [r for r in results if not r.requirement.optional]
    if not required:
        return BLOCKED
    statuses = {r.status for r in required}
    if statuses & {UNMET, UNCERTIFIED}:
        return BLOCKED
    if UNVERIFIED in statuses:
        return UNVERIFIED_VERDICT
    if NEEDS_APPROVAL in statuses:
        return GATED
    spends = [
        r for r in required
        if r.requirement.kind == "compute" and r.status == MET
        and (float(r.cost_usd or 0) > 0 or float(r.requirement.spec.get("gpu_hours", 0) or 0) > 0
             or float(r.requirement.spec.get("vcpu_hours", 0) or 0) > 0)
    ]
    if spends:
        return RUNNABLE
    return ANSWERABLE_NOW


_STATUS_TAG = {UNMET: "INCOMPLETE", UNCERTIFIED: "UNCERTIFIED", NEEDS_APPROVAL: "APPROVAL", UNVERIFIED: "UNVERIFIED"}


def assess_question(question: Question, ctx: Context, ontology: Ontology | None = None) -> Assessment:
    # Compute resolves after the other kinds, so a budget_from can read its
    # approval; results keep the registry order.
    qctx = replace(ctx, results={})
    for req in sorted(question.requirements, key=lambda r: r.kind == "compute"):
        qctx.results[req.id] = resolve(req, qctx)
    results = [qctx.results[req.id] for req in question.requirements]
    required = [r for r in results if not r.requirement.optional]
    met = sum(1 for r in required if r.status == MET)
    coverage = round(met / len(required), 4) if required else 0.0
    verdict = _verdict(results)

    blockers = [
        f"{_STATUS_TAG[r.status]}: {r.requirement.id} | {r.detail}"
        for r in required
        if r.status != MET
    ]
    if not required:
        blockers.append("INCOMPLETE: requirements | every requirement is optional, so nothing is scored")
    steps, after = _build_steps([r for r in required if r.status != MET])

    compute_usd = sum(float(r.cost_usd or 0) for r in required if r.requirement.kind == "compute")
    met_spend = sum(
        float(r.cost_usd or 0) for r in required
        if r.requirement.kind == "compute" and r.status == MET and not approved_spend(r, qctx)
    )
    limit = float(ctx.policy.get("autonomy_limit_usd", 0) or 0)
    if verdict == RUNNABLE and limit and met_spend > limit:
        verdict = GATED
        detail = (
            f"~${met_spend:,.2f} across compute requirements is above the ${limit:,.2f} autonomy limit"
        )
        blockers.append(f"APPROVAL: compute-total | {detail}")
        steps.append(
            {
                "requirement": "compute-total",
                "status": NEEDS_APPROVAL,
                "action": f"Owner approves the combined compute spend (~${met_spend:,.2f}).",
                "kind": "approval",
                "effort": "S",
                "cost_usd": round(met_spend, 2),
            }
        )
    steps = _order_steps(steps, after)
    unblock = {
        "steps": len(steps),
        "effort": max((s["effort"] for s in steps), key=lambda e: EFFORT_RANK.get(e, 9), default="none"),
        "known_cost_usd": round(sum(float(s.get("cost_usd", 0) or 0) for s in steps), 2),
        "approvals": sum(1 for s in steps if s["kind"] == "approval"),
        "compute_usd": round(compute_usd, 2),
    }
    if verdict in (ANSWERABLE_NOW, RUNNABLE):
        # No required input is unverified here, so no required checkout step
        # exists for an optional requirement in a missing root to share.
        optional, opt_after = _build_steps(
            [r for r in results if r.requirement.optional and r.status != MET and r.requirement.remediation is not None]
        )
        for step in optional:
            step["optional"] = True
        steps += _order_steps(optional, opt_after)
    return Assessment(
        question=question,
        results=results,
        verdict=verdict,
        coverage=coverage,
        blockers=blockers,
        next_steps=steps,
        unblock=unblock,
    )


def chain_priority(question: Question, ontology: Ontology | None) -> int:
    if ontology is None:
        return 99
    chains = question.bindings.get("chains", [])
    return min((ontology.chain_priority(c) for c in chains), default=99)


def rank_key(a: Assessment, ontology: Ontology | None) -> tuple:
    return (
        VERDICT_RANK[a.verdict],
        EFFORT_RANK.get(a.unblock["effort"], 9),
        a.unblock["steps"],
        a.unblock["known_cost_usd"],
        a.unblock["compute_usd"],
        EFFORT_RANK.get(a.question.effort, 9),
        -VALUE_RANK.get(a.question.value, 0),
        chain_priority(a.question, ontology),
        a.question.id,
    )


def assess_all(questions: list[Question], ctx: Context, ontology: Ontology | None) -> list[Assessment]:
    assessments = [assess_question(q, ctx, ontology) for q in questions]
    assessments.sort(key=lambda a: rank_key(a, ontology))
    for i, a in enumerate(assessments, start=1):
        a.rank = i
    return assessments


def assessment_to_dict(a: Assessment, ontology: Ontology | None) -> dict[str, Any]:
    q = a.question
    out: dict[str, Any] = {
        "rank": a.rank,
        "id": q.id,
        "title": q.title,
        "question": q.question,
        "kind": q.kind,
        "stage": q.stage,
        "value": q.value,
        "effort": q.effort,
        "verdict": a.verdict,
        "coverage": a.coverage,
        "counts": a.counts(),
        "bindings": q.bindings,
        "chain_priority": chain_priority(q, ontology),
        "requirements": [r.to_dict() for r in a.results],
        "blockers": a.blockers,
        "next_steps": a.next_steps,
        "unblock": a.unblock,
        "sources": q.sources,
    }
    if q.ledger_status:
        out["ledger_status"] = q.ledger_status
    if q.notes:
        out["notes"] = q.notes
    return out
