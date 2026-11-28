"""Regression tests for the adversarial review of the engine (2026-11-28).

Each test pins one confirmed defect: next-step ordering, the per-question
autonomy limit, model remediation by recorded reason, the capability
``property`` filter, gate class lists, compute and approval edge cases,
malformed specs, path redaction, the ported-layout fingerprint, the
free-text joint check and the adapter screens. All fixtures are synthetic.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability import sources as S  # noqa: E402
from tools.solvability.ask import check_answerable  # noqa: E402
from tools.solvability.assess import assess_question, parse_question, validate_questions  # noqa: E402
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.catalog.capabilities import GAP_EXPORT_PATTERNS  # noqa: E402
from tools.solvability.model import (  # noqa: E402
    BLOCKED,
    GATED,
    MET,
    NEEDS_APPROVAL,
    RUNNABLE,
    UNCERTIFIED,
    UNMET,
    UNVERIFIED,
    Resource,
)
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402
from tools.solvability.sqlout import report_to_sql  # noqa: E402

POLICY: dict[str, Any] = {
    "autonomy_limit_usd": 10.0,
    "compute_tiers": {
        "local_cpu": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "max_memory_gb": 15},
        "cloud_gpu": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 1.0},
        "hpc": {"available": False, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "never built"},
    },
}


@pytest.fixture()
def sources(tmp_path: Path) -> SourceSet:
    rhizo = tmp_path / "rhizo"
    (rhizo / "data").mkdir(parents=True)
    (rhizo / "data" / "present.json").write_text("{}", encoding="utf-8")
    return SourceSet(rhizo=rhizo, registry_dir=tmp_path / "registry")


def ctx(sources: SourceSet, resources: list[Resource] | None = None) -> Context:
    return Context(catalog=Catalog(resources or []), sources=sources, policy=POLICY)


def q(requirements: list[dict[str, Any]]):
    return parse_question(
        {"id": "q", "title": "t", "question": "q?", "kind": "campaign", "stage": "idea", "requirements": requirements}
    )


def unmet(rid: str, effort: str = "S", kind: str = "authoring", **rem: Any) -> dict[str, Any]:
    return {
        "id": rid,
        "kind": "artifact",
        "path": f"data/{rid}.json",
        "why": "w",
        "remediation": {"action": f"do {rid}", "kind": kind, "effort": effort, **rem},
    }


def req(kind: str, **spec: Any):
    return parse_question(
        {"id": "x", "title": "t", "question": "q?", "kind": "campaign", "stage": "idea",
         "requirements": [{"id": "r", "kind": kind, "why": "w", **spec}]}
    ).requirements[0]


# ---------------------------------------------------------------------------
# assess: ordering, totals, all-optional, validation
# ---------------------------------------------------------------------------


def test_compute_steps_come_after_the_steps_they_need(sources: SourceSet) -> None:
    reqs = [unmet("calculator", "XL"), unmet("run", "M", kind="compute"), unmet("panel", "L")]
    a = assess_question(q(reqs), ctx(sources))
    assert [s["requirement"] for s in a.next_steps] == ["panel", "calculator", "run"]


def test_after_moves_a_step_behind_its_dependencies(sources: SourceSet) -> None:
    reqs = [
        unmet("execution-approval", "S", kind="approval", after=["spend-cap", "prereg"]),
        unmet("spend-cap", "S", kind="approval", cost_usd=146.5),
        unmet("prereg", "M"),
        unmet("archive", "S"),
    ]
    a = assess_question(q(reqs), ctx(sources))
    order = [s["requirement"] for s in a.next_steps]
    assert order == ["archive", "spend-cap", "prereg", "execution-approval"]
    assert a.next_steps[-1]["after"] == ["spend-cap", "prereg"]


def test_after_ignores_dependencies_that_are_already_met(sources: SourceSet) -> None:
    met = {"id": "done", "kind": "artifact", "path": "data/present.json", "why": "w"}
    reqs = [met, unmet("late", "S", after=["done"]), unmet("big", "L")]
    a = assess_question(q(reqs), ctx(sources))
    assert [s["requirement"] for s in a.next_steps] == ["late", "big"]


def test_split_compute_cannot_hide_an_over_limit_total(sources: SourceSet) -> None:
    gpu = {"kind": "compute", "tier": "cloud_gpu", "gpu_hours": 6, "why": "w"}
    a = assess_question(q([{"id": "a", **gpu}, {"id": "b", **gpu}]), ctx(sources))
    assert [r.status for r in a.results] == [MET, MET]  # each $6 is under the $10 limit
    assert a.verdict == GATED
    assert a.blockers == ["APPROVAL: compute-total | ~$12.00 across compute requirements is above the $10.00 autonomy limit"]
    assert a.next_steps[-1]["requirement"] == "compute-total" and a.next_steps[-1]["cost_usd"] == 12.0
    one = assess_question(q([{"id": "a", **gpu}]), ctx(sources))
    assert one.verdict == RUNNABLE


def test_a_question_with_only_optional_requirements_is_blocked(sources: SourceSet) -> None:
    opt = {"id": "o", "kind": "artifact", "path": "nope.json", "optional": True, "why": "w"}
    a = assess_question(q([opt]), ctx(sources))
    assert a.verdict == BLOCKED
    assert a.blockers == ["INCOMPLETE: requirements | every requirement is optional, so nothing is scored"]
    assert "q: every requirement is optional" in validate_questions([q([opt])], None)


def test_validate_reports_bad_regex_pins_and_after() -> None:
    bad = q(
        [
            {"id": "re", "kind": "artifact", "path": "a", "must_contain": "status: (open", "why": "w"},
            {"id": "pins", "kind": "artifact", "path": "a", "pins": ["x"], "why": "w"},
            {"id": "ap", "kind": "approval", "decision": "d", "record": {"path": "b", "must_not_contain": "("}, "why": "w"},
            unmet("loop-a", after=["loop-b"]),
            unmet("loop-b", after=["loop-a"]),
            unmet("ghost", after=["nobody"]),
        ]
    )
    problems = validate_questions([bad], None)
    assert any(p.startswith("q/re: must_contain is not a valid regex") for p in problems)
    assert "q/pins: pins[0] needs hash_pointer and exactly one of path, path_pointer" in problems
    assert any(p.startswith("q/ap: must_not_contain is not a valid regex") for p in problems)
    assert "q/ghost: remediation.after names 'nobody', not another requirement" in problems
    assert "q: remediation.after has a cycle" in problems


# ---------------------------------------------------------------------------
# resolve: guard, capability property, model fix, gate classes, compute, approval
# ---------------------------------------------------------------------------


def test_a_malformed_regex_resolves_unmet_instead_of_raising(sources: SourceSet) -> None:
    result = resolve(req("artifact", path="data/present.json", must_contain="status: (open"), ctx(sources))
    assert result.status == UNMET
    assert result.detail.startswith("malformed artifact requirement: ")


def _cap(cap: str, properties: list[str], certified: bool = True) -> Resource:
    return Resource(
        id=f"capability:test:{cap}",
        kind="capability",
        path="gcp/mlip-cell-runner/z1_sparse_dft.py",
        facets={"capability": cap, "properties": properties},
        certified=certified,
        certification="tested" if certified else "untested",
    )


def test_capability_property_filter(sources: SourceSet) -> None:
    c = ctx(sources, [_cap("dft.gpaw", ["E_mig"])])
    forces = resolve(req("capability", capability="dft.gpaw", property="forces"), c)
    assert forces.status == UNMET
    assert forces.detail == "dft.gpaw exists but produces E_mig, not forces"
    assert forces.remediation is not None and forces.remediation.kind == "authoring"
    barrier = resolve(req("capability", capability="dft.gpaw", property="migration barrier"), c)
    assert barrier.status == MET and barrier.detail == "dft.gpaw producing E_mig available"


def _model(mid: str, why: str) -> Resource:
    return Resource(
        id=f"model:test:{mid}", kind="model", path="gcp/mlip-cell-runner/backend_catalog.json",
        facets={"model": mid}, certified=False, certification=why,
    )


@pytest.mark.parametrize(
    ("why", "kind", "needle"),
    [
        ("available (cloud, local) but no campaigns/v1 manifest pins an artifact_hash", "certification", "pin its artifact_hash"),
        ("catalog notes record HTTP 403 (gated repository): x", "access", "obtain access"),
        ("cloud lane held: Hold until the GCP MatGL/DGL image passes a fresh import canary", "certification", "clear the recorded lane hold"),
    ],
)
def test_model_remediation_follows_the_recorded_reason(sources: SourceSet, why: str, kind: str, needle: str) -> None:
    result = resolve(req("model", model="sevennet"), ctx(sources, [_model("sevennet", why)]))
    assert result.status == UNMET
    assert result.remediation is not None
    assert result.remediation.kind == kind and needle in result.remediation.action


def test_model_remediation_picks_the_most_binding_kind(sources: SourceSet) -> None:
    c = ctx(sources, [_model("sevennet", "available (cloud) but no campaigns/v1 manifest pins an artifact_hash"),
                      _model("uma-s-1p1", "catalog notes record HTTP 403 (gated repository): y")])
    result = resolve(req("model", models=["sevennet", "uma-s-1p1"]), c)
    assert result.remediation is not None and result.remediation.kind == "access"
    assert "sevennet: pin" in result.remediation.action and "uma-s-1p1: obtain access" in result.remediation.action


def _gate(cls: str, certified: bool = True) -> Resource:
    return Resource(
        id=f"gate:test:{cls}", kind="gate", path="registry/gates.json",
        facets={"gate_type": "thresholds", "class": cls, "property": "C11"}, certified=certified,
    )


def test_gate_class_list_means_every_class(sources: SourceSet) -> None:
    c = ctx(sources, [_gate("metals-fcc")])
    both = resolve(req("gate", need="thresholds", **{"class": ["covalent", "metals-fcc"]}, property="C11"), c)
    assert both.status == UNMET
    assert both.detail.startswith("covalent: no thresholds for covalent/C11")
    one = resolve(req("gate", need="thresholds", **{"class": ["metals-fcc"]}, property="C11"), c)
    assert one.status == MET


def test_hours_unknown_does_not_hide_an_unavailable_tier_or_memory(sources: SourceSet) -> None:
    hpc = resolve(req("compute", tier="hpc", hours_unknown=True), ctx(sources))
    assert hpc.status == UNMET and "tier not available" in hpc.detail
    big = resolve(req("compute", tier="local_cpu", memory_gb=64, hours_unknown=True), ctx(sources))
    assert big.status == UNMET and "needs 64 GB RAM" in big.detail
    ok = resolve(req("compute", tier="local_cpu", hours_unknown=True), ctx(sources))
    assert ok.status == UNVERIFIED and "hours not recorded" in ok.detail


def test_approval_record_in_an_unsupplied_root_is_unverified(sources: SourceSet) -> None:
    result = resolve(req("approval", decision="Owner signs off", record={"root": "lupine", "path": "docs/a.md"}), ctx(sources))
    assert result.status == UNVERIFIED
    assert result.detail.startswith("cannot check the record of: Owner signs off")
    local = resolve(req("approval", decision="Owner signs off", record={"path": "docs/a.md"}), ctx(sources))
    assert local.status == NEEDS_APPROVAL


def test_uncertified_reason_is_not_cut_inside_parentheses(sources: SourceSet) -> None:
    refs = [
        Resource(
            id=f"reference:test:E_schottky/{m}", kind="reference", path="data/y_matrix_targets/schottky.json",
            facets={"property": "E_schottky", "material": m, "method": "other"}, certified=False,
            certification="kind 'other' (derived or secondary; excluded from success criteria); row 2",
        )
        for m in ("LiF", "NaCl")
    ]
    result = resolve(req("reference", property="E_schottky", materials=["LiF", "NaCl"]), ctx(sources, refs))
    assert result.status == UNCERTIFIED
    assert "(derived or secondary; excluded from success criteria)" in result.detail


# ---------------------------------------------------------------------------
# sources: redaction and the ported-layout fingerprint
# ---------------------------------------------------------------------------


def test_redact_replaces_every_local_root(tmp_path: Path) -> None:
    rhizo, ledger = tmp_path / "rhizo", tmp_path / "ledger"
    rhizo.mkdir()
    ledger.mkdir()
    s = SourceSet(rhizo=rhizo, ledger=ledger)
    text = f"[Errno 21] Is a directory: '{rhizo}/registry/claims/broken.json' and {ledger}/content/x.json"
    out = s.redact(text)
    assert str(tmp_path) not in out
    assert "'registry/claims/broken.json'" in out and "ledger:content/x.json" in out


def test_fingerprint_of_the_engine_repository_is_self() -> None:
    try:
        subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], check=True, capture_output=True)
    except (OSError, subprocess.SubprocessError):
        pytest.skip("not a git checkout")
    assert S.git_fingerprint(S.ENGINE_ROOT) == {"commit": None, "dirty": None, "self": True}


def test_fingerprint_of_another_repository_has_a_commit(tmp_path: Path) -> None:
    repo = tmp_path / "other"
    repo.mkdir()
    try:
        for cmd in (["init", "-q"], ["-c", "user.email=t@e", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "x"]):
            subprocess.run(["git", "-C", str(repo), *cmd], check=True, capture_output=True)
    except (OSError, subprocess.SubprocessError):
        pytest.skip("git unavailable")
    fp = S.git_fingerprint(repo)
    assert fp["dirty"] is False and len(fp["commit"]) == 40 and "self" not in fp


# ---------------------------------------------------------------------------
# sqlout, capabilities table
# ---------------------------------------------------------------------------


def test_sql_replaces_the_whole_cycle() -> None:
    report = {"as_of": "2026-11-28", "sources": {"rhizo": {"commit": None}}, "questions": []}
    lines = report_to_sql(report).splitlines()
    assert lines[:2] == ["BEGIN TRANSACTION;", "DELETE FROM solvability_assessments WHERE cycle_date = '2026-11-28';"]


def test_known_gap_calculators_have_export_patterns() -> None:
    for cap in ("calc.apb", "calc.alloy.sro", "calc.cascade", "calc.okmc_rate_theory"):
        assert cap in GAP_EXPORT_PATTERNS
    import re

    assert re.search(GAP_EXPORT_PATTERNS["calc.apb"], "compute_apb_energy")
    assert re.search(GAP_EXPORT_PATTERNS["calc.alloy.sro"], "compute_warren_cowley_sro")
    assert not re.search(GAP_EXPORT_PATTERNS["calc.alloy.sro"], "compute_surface_energies")


# ---------------------------------------------------------------------------
# ask: per-material pairing and unknown elements
# ---------------------------------------------------------------------------


def _vocab(tmp_path: Path):
    from tools.solvability.ontology import Ontology
    from tools.solvability.vocabulary import load_vocabulary

    terms = [
        {"id": "property:SFE", "kind": "property", "label": "stacking fault energy", "synonyms": ["SFE"],
         "facets": {"property": ["SFE"]}},
        {"id": "model:mace", "kind": "model", "label": "MACE", "symbols": ["MACE"], "facets": {"model": ["mace"]}},
    ]
    (tmp_path / "vocabulary.v1.json").write_text(
        json.dumps({"schema": "lupine.solvability.vocabulary.v1", "terms": terms}), encoding="utf-8"
    )
    onto = Ontology(source="test", sha256="sha256:" + "0" * 64, verified=True, verification="test",
                    concepts={}, excluded_classes=[], raw={})
    return load_vocabulary(tmp_path, onto, ["Ca", "Cu", "Sr"])


def _res(kind: str, material: str, certified: bool = True, **facets: Any) -> Resource:
    return Resource(
        id=f"{kind}:t:{material}:{facets.get('model', '')}", kind=kind, path=f"data/{kind}.json",
        facets={"property": "SFE", "material": material, **facets}, certified=certified,
    )


def test_one_covered_material_does_not_make_another_answerable(tmp_path: Path) -> None:
    catalog = Catalog(
        [
            _res("reference", "Cu"),
            _res("prediction", "Cu", model="mace"),
            _res("prediction", "Ca", model="mace"),
            _res("prediction", "Sr", model="mace"),
        ]
    )
    vocab = _vocab(tmp_path)
    out = check_answerable("What is the SFE of Ca, Sr and Cu?", vocab, catalog)
    assert out["verdict"] == BLOCKED
    assert "INCOMPLETE: SFE | no certified reference values for Ca, Sr" in out["blockers"]
    assert check_answerable("What is the SFE of Cu?", vocab, catalog)["verdict"] == "answerable_now"
    assert out["joint"]["SFE"]["paired_materials"] == ["Cu"]


def test_an_unknown_element_blocks_instead_of_widening(tmp_path: Path) -> None:
    catalog = Catalog([_res("reference", "Cu"), _res("prediction", "Cu", model="mace")])
    vocab = _vocab(tmp_path)
    out = check_answerable("Can MACE predict the SFE of Mg?", vocab, catalog)
    assert out["verdict"] == BLOCKED
    assert "INCOMPLETE: Mg | material not in the vocabulary or catalog" in out["blockers"]
    # Units and capitalised words that are also element symbols stay words.
    calm = check_answerable("In practice, what is the SFE of Cu in mJ/m2?", vocab, catalog)
    assert calm["verdict"] == "answerable_now"
