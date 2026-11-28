"""Tests for tools/solvability/assess.py.

Covers the verdict precedence (blocked > unverified > gated > runnable >
answerable_now, optional requirements ignored), the coverage grade, the
blocker line format, next-step ordering, the unblock summary, the ranking
key, registry validation (against a tiny ontology built with
``build_concepts``) and policy/question loading. All fixtures are synthetic.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.assess import (  # noqa: E402
    RegistryError,
    _verdict,
    assess_all,
    assess_question,
    assessment_to_dict,
    chain_priority,
    load_policy,
    load_questions,
    parse_question,
    rank_key,
    validate_questions,
)
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.model import (  # noqa: E402
    ANSWERABLE_NOW,
    BLOCKED,
    GATED,
    MET,
    NEEDS_APPROVAL,
    RUNNABLE,
    UNCERTIFIED,
    UNMET,
    UNVERIFIED,
    UNVERIFIED_VERDICT,
    Assessment,
    Question,
    Requirement,
    RequirementResult,
    Resource,
)
from tools.solvability.ontology import Ontology, build_concepts  # noqa: E402
from tools.solvability.resolve import Context  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

POLICY: dict[str, Any] = {
    "autonomy_limit_usd": 10.0,
    "compute_tiers": {
        "none": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "disk"},
        "local_cpu": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "box"},
        "cloud_gpu": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 1.0, "basis": "gpu"},
    },
}

RAW_ONTOLOGY: dict[str, Any] = {
    "errorTypes": [{"id": "T1", "name": "Reference-method bias"}, {"id": "T2", "name": "Fidelity gap"}],
    "emblems": [{"id": "E1", "name": "Strong correlation", "types": ["T1", "T2"]}],
    "materialClasses": [
        {"id": "MC4", "name": "Battery materials", "dominantErrorTypes": ["T2"], "chain": "C1"},
        {"id": "MC6", "name": "2D magnets", "dominantErrorTypes": ["T1"], "chain": "C2"},
    ],
    "discoveryChains": [
        {"id": "C1", "class": "Battery materials", "capability": "Barrier-accurate MLIPs", "readiness": "M"},
        {"id": "C2", "class": "Magnets", "capability": "Spin-aware MLIPs", "readiness": "M"},
        {"id": "C3", "class": "Alloys", "capability": "HEA screening", "readiness": "L"},
    ],
    "acceptanceTests": [
        {"id": "Z1", "chain": "C1", "test": "Barrier MAE <= 40 meV"},
        {"id": "Z2", "chain": "C2", "test": "Anisotropy ordering"},
        {"id": "Z3", "chain": "C3", "test": "Phase stability"},
    ],
    "dataLevers": [{"id": "L1", "name": "Non-equilibrium pretraining"}],
    "killCriteria": [{"id": "K1", "name": "The 90:10 test"}],
    "excludedClasses": [{"name": "Conventional steels, simple metals", "reason": "Fail A1"}],
}


def tiny_ontology() -> Ontology:
    return Ontology(
        source="content/ontology/lupine-ontology.json",
        sha256="sha256:" + "0" * 64,
        verified=True,
        verification="synthetic",
        concepts=build_concepts(RAW_ONTOLOGY),
        excluded_classes=[
            {"name": e["name"], "reason": e["reason"]} for e in RAW_ONTOLOGY["excludedClasses"]
        ],
        raw=RAW_ONTOLOGY,
    )


# ---------------------------------------------------------------------------
# Requirement fixtures with known outcomes
# ---------------------------------------------------------------------------


@pytest.fixture()
def ctx(tmp_path: Path) -> Context:
    rhizo = tmp_path / "rhizo"
    (rhizo / "data").mkdir(parents=True)
    (rhizo / "data" / "present.json").write_text("{}", encoding="utf-8")
    (rhizo / "data" / "unpinned.json").write_text("{}", encoding="utf-8")
    sources = SourceSet(rhizo=rhizo, registry_dir=tmp_path / "registry")
    resources = [
        Resource(
            id="claim:test:z1",
            kind="claim",
            path="registry/claims/z1.json",
            facets={"claim_id": "z1", "outcome": "failed"},
        )
    ]
    return Context(catalog=Catalog(resources), sources=sources, policy=POLICY)


def r_met(rid: str = "met", **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "artifact", "path": "data/present.json", "why": "w", **kw}


def r_unmet(rid: str = "unmet", **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "artifact", "path": "data/nope.json", "why": "w", **kw}


def r_uncertified(rid: str = "uncert", **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "artifact", "path": "data/unpinned.json", "sidecar": True, "why": "w", **kw}


def r_unverified(rid: str = "unver", **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "artifact", "path": "x.md", "root": "lupine", "why": "w", **kw}


def r_approval(rid: str = "owner", **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "approval", "decision": "Owner signs off", "why": "w", **kw}


def r_compute(rid: str = "gpu", hours: float = 3, **kw: Any) -> dict[str, Any]:
    return {"id": rid, "kind": "compute", "tier": "cloud_gpu", "gpu_hours": hours, "why": "w", **kw}


def question(qid: str, requirements: list[dict[str, Any]], **kw: Any) -> Question:
    raw = {
        "id": qid,
        "title": f"Title {qid}",
        "question": f"Question {qid}?",
        "kind": "campaign",
        "stage": "idea",
        "requirements": requirements,
        **kw,
    }
    return parse_question(raw)


# ---------------------------------------------------------------------------
# Verdicts
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("requirements", "verdict"),
    [
        ([r_met(), r_unmet(), r_unverified(), r_approval(), r_compute()], BLOCKED),
        ([r_met(), r_uncertified(), r_unverified(), r_approval()], BLOCKED),
        ([r_met(), r_unverified(), r_approval(), r_compute()], UNVERIFIED_VERDICT),
        ([r_met(), r_approval(), r_compute()], GATED),
        ([r_met(), r_compute()], RUNNABLE),
        ([r_met()], ANSWERABLE_NOW),
    ],
    ids=["unmet-wins", "uncertified-wins", "unverified", "gated", "runnable", "answerable"],
)
def test_verdict_precedence(ctx: Context, requirements: list[dict[str, Any]], verdict: str) -> None:
    assert assess_question(question("q", requirements), ctx).verdict == verdict


def test_compute_over_limit_gates(ctx: Context) -> None:
    a = assess_question(question("q", [r_met(), r_compute(hours=50)]), ctx)
    assert a.verdict == GATED
    assert a.results[1].status == NEEDS_APPROVAL


def test_free_compute_with_hours_is_runnable_and_zero_hours_is_answerable(ctx: Context) -> None:
    hours = {"id": "cpu", "kind": "compute", "tier": "local_cpu", "vcpu_hours": 2, "why": "w"}
    zero = {"id": "cpu", "kind": "compute", "tier": "none", "why": "w"}
    assert assess_question(question("q", [hours]), ctx).verdict == RUNNABLE
    assert assess_question(question("q", [zero]), ctx).verdict == ANSWERABLE_NOW


def test_optional_requirements_are_ignored(ctx: Context) -> None:
    reqs = [r_met(), r_unmet(optional=True), r_unverified(optional=True), r_approval(optional=True)]
    a = assess_question(question("q", reqs), ctx)
    assert a.verdict == ANSWERABLE_NOW
    assert a.coverage == 1.0
    assert a.blockers == []
    assert a.next_steps == []
    assert [r.status for r in a.results] == [MET, UNMET, UNVERIFIED, NEEDS_APPROVAL]
    assert a.results[1].to_dict()["optional"] is True
    assert a.counts() == {MET: 1, UNCERTIFIED: 0, UNMET: 1, NEEDS_APPROVAL: 1, UNVERIFIED: 1}


def test_optional_compute_does_not_make_runnable(ctx: Context) -> None:
    a = assess_question(question("q", [r_met(), r_compute(optional=True)]), ctx)
    assert a.verdict == ANSWERABLE_NOW
    assert a.unblock["compute_usd"] == 0


def test_verdict_helper_on_raw_results() -> None:
    def rr(status: str, optional: bool = False) -> RequirementResult:
        return RequirementResult(Requirement("x", "artifact", {}, optional=optional), status, "")

    assert _verdict([rr(MET), rr(UNMET, optional=True)]) == ANSWERABLE_NOW
    assert _verdict([rr(UNCERTIFIED)]) == BLOCKED
    assert _verdict([rr(UNVERIFIED), rr(NEEDS_APPROVAL)]) == UNVERIFIED_VERDICT
    assert _verdict([]) == BLOCKED  # nothing scored is not an answer


# ---------------------------------------------------------------------------
# Coverage, blockers, next steps, unblock
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("requirements", "coverage"),
    [
        ([r_met("a"), r_met("b"), r_unmet("c"), r_approval("d")], 0.5),
        ([r_met("a"), r_unmet("b"), r_unmet("c")], 0.3333),
        ([r_met("a"), r_unmet("b", optional=True)], 1.0),
        ([r_unmet("a"), r_unmet("b")], 0.0),
        ([r_met("a", optional=True)], 0.0),
    ],
)
def test_coverage_is_met_over_required(
    ctx: Context, requirements: list[dict[str, Any]], coverage: float
) -> None:
    assert assess_question(question("q", requirements), ctx).coverage == coverage


def test_blocker_line_format(ctx: Context) -> None:
    reqs = [r_met(), r_unmet("missing"), r_uncertified("pin"), r_unverified("lost"), r_approval("owner")]
    a = assess_question(question("q", reqs), ctx)
    assert a.blockers == [
        "INCOMPLETE: missing | missing data/nope.json",
        "UNCERTIFIED: pin | sha256 sidecar not verified: data/unpinned.json (absent)",
        "UNVERIFIED: lost | needs the 'lupine' root, which this run was not given",
        "APPROVAL: owner | awaiting: Owner signs off",
    ]
    pattern = re.compile(r"^(INCOMPLETE|UNCERTIFIED|APPROVAL|UNVERIFIED): \S+ \| .+$")
    assert all(pattern.match(b) for b in a.blockers)


def test_next_steps_cheapest_first(ctx: Context) -> None:
    def rem(effort: str, cost: float | None = None) -> dict[str, Any]:
        out: dict[str, Any] = {"action": f"do {effort}", "kind": "authoring", "effort": effort}
        if cost is not None:
            out["cost_usd"] = cost
        return out

    reqs = [
        r_unmet("xl", remediation=rem("XL")),
        r_unmet("s-costly", remediation=rem("S", 5)),
        r_unmet("m", remediation=rem("M")),
        r_unmet("s-cheap", remediation=rem("S", 1)),
        r_unmet("s-free-b", remediation=rem("S")),
        r_unmet("s-free-a", remediation=rem("S")),
        r_met("fine"),
    ]
    a = assess_question(question("q", reqs), ctx)
    assert [s["requirement"] for s in a.next_steps] == [
        "s-free-a",
        "s-free-b",
        "s-cheap",
        "s-costly",
        "m",
        "xl",
    ]
    assert a.next_steps[2] == {
        "requirement": "s-cheap",
        "status": UNMET,
        "action": "do S",
        "kind": "authoring",
        "effort": "S",
        "cost_usd": 1.0,
    }
    assert a.unblock == {"steps": 6, "effort": "XL", "known_cost_usd": 6.0, "approvals": 0, "compute_usd": 0}


def test_next_step_carries_compute_cost_and_hours(ctx: Context) -> None:
    a = assess_question(question("q", [r_compute(hours=40), r_approval(cost_usd=146.5)]), ctx)
    assert a.verdict == GATED
    by_req = {s["requirement"]: s for s in a.next_steps}
    assert by_req["gpu"]["kind"] == "approval"
    assert by_req["gpu"]["cost_usd"] == 40.0
    assert by_req["gpu"]["compute_hours"] == 40.0
    assert by_req["owner"]["cost_usd"] == 146.5
    assert a.unblock["approvals"] == 2
    assert a.unblock["known_cost_usd"] == 186.5
    assert a.unblock["compute_usd"] == 40.0
    assert a.unblock["effort"] == "S"


def test_missing_remediation_falls_back_to_generic_step(ctx: Context) -> None:
    reqs = [{"id": "outcome", "kind": "claim", "claim_id": "z1", "outcome_in": ["supported"], "why": "w"}]
    a = assess_question(question("q", reqs), ctx)
    assert a.verdict == BLOCKED
    assert a.next_steps == [
        {
            "requirement": "outcome",
            "status": UNMET,
            "action": "Resolve outcome.",
            "kind": "authoring",
            "effort": "M",
        }
    ]


def test_unblock_for_answerable_question(ctx: Context) -> None:
    a = assess_question(question("q", [r_met()]), ctx)
    assert a.unblock == {"steps": 0, "effort": "none", "known_cost_usd": 0, "approvals": 0, "compute_usd": 0}


# ---------------------------------------------------------------------------
# Ranking
# ---------------------------------------------------------------------------


def fake(
    qid: str,
    verdict: str,
    *,
    effort: str = "S",
    steps: int = 1,
    cost: float = 0.0,
    compute: float = 0.0,
    q_effort: str = "M",
    value: str = "descriptive",
    chains: list[str] | None = None,
) -> Assessment:
    q = Question(
        id=qid,
        title=qid,
        question=f"{qid}?",
        kind="campaign",
        stage="idea",
        requirements=[],
        bindings={"chains": chains} if chains else {},
        value=value,
        effort=q_effort,
    )
    unblock = {
        "steps": steps,
        "effort": effort,
        "known_cost_usd": cost,
        "approvals": 0,
        "compute_usd": compute,
    }
    return Assessment(q, [], verdict, 0.0, [], [], unblock)


def ordered(assessments: list[Assessment], ontology: Ontology | None = None) -> list[str]:
    return [a.question.id for a in sorted(assessments, key=lambda a: rank_key(a, ontology))]


def test_rank_key_component_order() -> None:
    onto = tiny_ontology()
    # Each pair differs only in one component; the first id must sort first.
    pairs = [
        (fake("b", RUNNABLE, effort="XL"), fake("a", GATED, effort="S")),  # verdict beats effort
        (
            fake("b", BLOCKED, effort="S", steps=5),
            fake("a", BLOCKED, effort="M", steps=1),
        ),  # effort beats steps
        (fake("b", BLOCKED, steps=1, cost=99), fake("a", BLOCKED, steps=2, cost=0)),  # steps beat cost
        (fake("b", BLOCKED, cost=1, compute=0), fake("a", BLOCKED, cost=2, compute=0)),  # known cost
        (
            fake("b", GATED, compute=1, q_effort="XL"),
            fake("a", GATED, compute=2, q_effort="S"),
        ),  # compute usd
        (
            fake("b", BLOCKED, q_effort="S", value="formal"),
            fake("a", BLOCKED, q_effort="M", value="confirmatory"),
        ),
        (
            fake("b", BLOCKED, value="confirmatory", chains=["C3"]),
            fake("a", BLOCKED, value="descriptive", chains=["C1"]),
        ),
        (fake("b", BLOCKED, chains=["C1"]), fake("a", BLOCKED, chains=["C2"])),  # chain priority beats id
        (fake("a", BLOCKED), fake("b", BLOCKED)),  # id last
    ]
    for first, second in pairs:
        assert ordered([second, first], onto) == [first.question.id, second.question.id]


def test_rank_key_verdict_order() -> None:
    items = [fake(v, v) for v in (BLOCKED, UNVERIFIED_VERDICT, ANSWERABLE_NOW, GATED, RUNNABLE)]
    assert ordered(items) == [ANSWERABLE_NOW, RUNNABLE, GATED, UNVERIFIED_VERDICT, BLOCKED]


def test_chain_priority_uses_ontology_order() -> None:
    onto = tiny_ontology()
    assert chain_priority(fake("q", BLOCKED, chains=["C2"]).question, onto) == 2
    assert chain_priority(fake("q", BLOCKED, chains=["C3", "C1"]).question, onto) == 1
    assert chain_priority(fake("q", BLOCKED, chains=["C9"]).question, onto) == 99
    assert chain_priority(fake("q", BLOCKED).question, onto) == 99
    assert chain_priority(fake("q", BLOCKED, chains=["C1"]).question, None) == 99


def test_assess_all_assigns_ranks_in_order(ctx: Context) -> None:
    qs = [
        question("blocked-q", [r_unmet()]),
        question("gated-q", [r_approval()]),
        question("now-q", [r_met()]),
        question("runnable-q", [r_compute()]),
    ]
    assessed = assess_all(qs, ctx, None)
    assert [(a.rank, a.question.id, a.verdict) for a in assessed] == [
        (1, "now-q", ANSWERABLE_NOW),
        (2, "runnable-q", RUNNABLE),
        (3, "gated-q", GATED),
        (4, "blocked-q", BLOCKED),
    ]


# ---------------------------------------------------------------------------
# Parsing and serialisation
# ---------------------------------------------------------------------------


def test_parse_question_splits_meta_from_spec() -> None:
    q = parse_question(
        {
            "id": "q",
            "title": "t",
            "question": "q?",
            "kind": "chain",
            "stage": "open",
            "bindings": {"chains": ["C1"], "emblems": []},
            "requirements": [
                {
                    "id": "r",
                    "kind": "reference",
                    "why": "because",
                    "optional": True,
                    "remediation": {"action": "cite", "kind": "data_sourcing", "effort": "S", "cost_usd": 3},
                    "property": "C44",
                    "materials": ["Cu"],
                }
            ],
        }
    )
    req = q.requirements[0]
    assert req.spec == {"property": "C44", "materials": ["Cu"]}
    assert req.why == "because"
    assert req.optional is True
    assert req.remediation is not None
    assert (req.remediation.action, req.remediation.kind, req.remediation.effort) == (
        "cite",
        "data_sourcing",
        "S",
    )
    assert req.remediation.cost_usd == 3
    assert q.bindings == {"chains": ["C1"]}  # empty binding lists are dropped
    assert (q.value, q.effort, q.ledger_status, q.terms) == ("descriptive", "M", None, [])


def test_assessment_to_dict_shape(ctx: Context) -> None:
    onto = tiny_ontology()
    q = question(
        "q",
        [r_met(), r_approval()],
        bindings={"chains": ["C2"]},
        ledger_status="Open",
        notes="quoted note",
        sources=["docs/x.md"],
        value="confirmatory",
        effort="S",
    )
    a = assess_all([q], ctx, onto)[0]
    out = assessment_to_dict(a, onto)
    assert list(out) == [
        "rank",
        "id",
        "title",
        "question",
        "kind",
        "stage",
        "value",
        "effort",
        "verdict",
        "coverage",
        "counts",
        "bindings",
        "chain_priority",
        "requirements",
        "blockers",
        "next_steps",
        "unblock",
        "sources",
        "ledger_status",
        "notes",
    ]
    assert out["chain_priority"] == 2
    assert out["verdict"] == GATED
    assert out["requirements"][0] == {
        "id": "met",
        "kind": "artifact",
        "status": MET,
        "detail": "data/present.json present",
        "why": "w",
        "evidence": ["data/present.json"],
    }
    plain = assessment_to_dict(assess_all([question("p", [r_met()])], ctx, onto)[0], onto)
    assert "ledger_status" not in plain
    assert "notes" not in plain


# ---------------------------------------------------------------------------
# validate_questions
# ---------------------------------------------------------------------------


def good_raw(qid: str = "good-q", **kw: Any) -> dict[str, Any]:
    raw = {
        "id": qid,
        "title": "t",
        "question": "q?",
        "kind": "campaign",
        "stage": "idea",
        "value": "confirmatory",
        "effort": "M",
        "bindings": {"chains": ["C1"], "acceptanceTests": ["Z1"], "materialClasses": ["MC4"]},
        "sources": ["docs/plan.md"],
        "requirements": [r_met()],
    }
    raw.update(kw)
    return raw


def test_validate_sound_registry_is_empty() -> None:
    qs = [parse_question(good_raw("a")), parse_question(good_raw("b"))]
    assert validate_questions(qs, tiny_ontology(), lambda ref: True) == []
    assert validate_questions(qs, None) == []


def test_validate_catches_every_problem() -> None:
    qs = [
        parse_question(good_raw("dup")),
        parse_question(good_raw("dup")),
        parse_question(good_raw("Bad_ID")),
        parse_question(good_raw("kinds", kind="essay", stage="someday", value="priceless", effort="XXL")),
        parse_question(good_raw("empty", requirements=[])),
        parse_question(
            good_raw(
                "reqs",
                requirements=[
                    r_met("same"),
                    r_met("same"),
                    {"id": "odd", "kind": "telepathy", "why": "w"},
                    r_unmet("bad-effort", remediation={"action": "a", "kind": "authoring", "effort": "huge"}),
                ],
            )
        ),
        parse_question(good_raw("onto", bindings={"chains": ["C12"], "materialClasses": ["MC6", "MC9"]})),
    ]
    problems = validate_questions(qs, tiny_ontology(), lambda ref: ref != "docs/plan.md")
    expected = [
        "dup: duplicate question id",
        "Bad_ID: id must match ^[a-z0-9][a-z0-9.-]*$",
        "kinds: unknown kind 'essay'",
        "kinds: unknown stage 'someday'",
        "kinds: unknown value 'priceless'",
        "kinds: unknown effort 'XXL'",
        "empty: no requirements",
        "reqs/same: duplicate requirement id",
        "reqs/odd: unknown requirement kind 'telepathy'",
        "reqs/bad-effort: unknown remediation effort 'huge'",
        "onto: binding chains=C12 is not an ontology id",
        "onto: binding materialClasses=MC9 is not an ontology id",
        "dup: cited source docs/plan.md does not exist",
    ]
    for line in expected:
        assert line in problems, line
    assert "onto: binding materialClasses=MC6 is not an ontology id" not in problems
    assert sum(1 for p in problems if p == "dup: duplicate question id") == 1


def test_validate_skips_ontology_and_sources_when_not_given() -> None:
    qs = [parse_question(good_raw("x", bindings={"chains": ["C11"]}))]
    assert validate_questions(qs, None, None) == []


def test_validate_catches_unknown_remediation_kind() -> None:
    raw = good_raw(
        "rk", requirements=[r_unmet("x", remediation={"action": "a", "kind": "prayer", "effort": "S"})]
    )
    problems = validate_questions([parse_question(raw)], None)
    assert any("remediation kind" in p for p in problems)


def test_validate_catches_unknown_binding_key() -> None:
    raw = good_raw("bk", bindings={"chain": ["C1"]})
    problems = validate_questions([parse_question(raw)], tiny_ontology())
    assert any("chain" in p for p in problems)


# ---------------------------------------------------------------------------
# Loading the registry and the policy
# ---------------------------------------------------------------------------


def write_json(path: Path, doc: Any) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc), encoding="utf-8")
    return path


def test_load_questions(tmp_path: Path) -> None:
    write_json(
        tmp_path / "questions.v1.json",
        {"schema": "lupine.solvability.questions.v1", "questions": [good_raw()]},
    )
    questions, doc = load_questions(tmp_path)
    assert [q.id for q in questions] == ["good-q"]
    assert doc["schema"] == "lupine.solvability.questions.v1"


def test_load_questions_wrong_schema(tmp_path: Path) -> None:
    write_json(tmp_path / "questions.v1.json", {"schema": "something.else", "questions": []})
    with pytest.raises(RegistryError):
        load_questions(tmp_path)


def test_load_policy_resolves_pointers(tmp_path: Path) -> None:
    rhizo = tmp_path / "rhizo"
    write_json(
        rhizo / "gcp/mlip-cell-runner/policies/cost-basis.json",
        {"owner_note_gate": {"usd": 25.5}, "gpu_estimate": {"usd_per_gpu_hour": 0.71}},
    )
    registry = tmp_path / "registry"
    write_json(
        registry / "policy.v1.json",
        {
            "schema": "lupine.solvability.policy.v1",
            "autonomy_limit_usd": {
                "from": "gcp/mlip-cell-runner/policies/cost-basis.json",
                "pointer": "/owner_note_gate/usd",
                "basis": "owner note gate",
            },
            "compute_tiers": {
                "cloud_gpu": {
                    "available": True,
                    "usd_per_vcpu_hour": 0,
                    "usd_per_gpu_hour": {
                        "from": "gcp/mlip-cell-runner/policies/cost-basis.json",
                        "pointer": "/gpu_estimate/usd_per_gpu_hour",
                    },
                    "basis": "gpu",
                }
            },
        },
    )
    policy = load_policy(registry, rhizo)
    assert policy["autonomy_limit_usd"] == 25.5
    assert policy["compute_tiers"]["cloud_gpu"]["usd_per_gpu_hour"] == 0.71
    assert policy["compute_tiers"]["cloud_gpu"]["basis"] == "gpu"
    with pytest.raises(RegistryError, match="no Rhizo root"):
        load_policy(registry, None)
    with pytest.raises(RegistryError, match="does not exist"):
        load_policy(registry, tmp_path / "elsewhere")


def test_load_policy_rejects_non_numbers_and_wrong_schema(tmp_path: Path) -> None:
    rhizo = tmp_path / "rhizo"
    write_json(rhizo / "cost.json", {"usd": "ten"})
    registry = tmp_path / "registry"
    write_json(
        registry / "policy.v1.json",
        {
            "schema": "lupine.solvability.policy.v1",
            "autonomy_limit_usd": {"from": "cost.json", "pointer": "/usd"},
        },
    )
    with pytest.raises(RegistryError, match="is not a number"):
        load_policy(registry, rhizo)
    write_json(registry / "policy.v1.json", {"schema": "wrong", "autonomy_limit_usd": 1})
    with pytest.raises(RegistryError):
        load_policy(registry, rhizo)
