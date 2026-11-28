"""Regression tests for the engine issues raised by the question reviewers (2026-11-28).

While correcting the question registry, the reviewers found engine gaps that
data alone could not fix. Each test pins one of them:

* a compute spend capped by an approved ceiling (``budget_from``);
* a compute requirement for which no source names a tier;
* readiness checking cited sources and required spec fields;
* the checkout step surviving an authored remediation, once per root;
* optional output markers listed when a question can proceed;
* capability remediation chosen from the recorded reason;
* uncertified reasons drawn only from the rows that block;
* excluding the materials of prior panels from coverage;
* glob lists (any-of) and the engine never matching its own files;
* a cell-runner lane attributed to the checkpoint it loads;
* gap detectors outside the statics package, and ``build_*`` exports;
* the non-spin-polarized PBE method id.

All fixtures are synthetic.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

import sys  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability import facets  # noqa: E402
from tools.solvability.assess import assess_question, parse_question, validate_questions  # noqa: E402
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.catalog import capabilities as caps  # noqa: E402
from tools.solvability.engine import Engine  # noqa: E402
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
    Resource,
)
from tools.solvability.report import render_markdown  # noqa: E402
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

POLICY: dict[str, Any] = {
    "autonomy_limit_usd": 10.0,
    "compute_tiers": {
        "local_cpu": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0},
        "cloud_cpu": {"available": True, "usd_per_vcpu_hour": 0.05, "usd_per_gpu_hour": 0},
        "lab": {"available": None, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "unknown"},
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


def question(requirements: list[dict[str, Any]], sources_list: list[str] | None = None):
    return parse_question(
        {"id": "q", "title": "t", "question": "q?", "kind": "campaign", "stage": "idea",
         "requirements": requirements, "sources": sources_list or []}
    )


def one(kind: str, **spec: Any):
    return question([{"id": "r", "kind": kind, "why": "w", **spec}]).requirements[0]


def write(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


PRESENT = {"id": "have", "kind": "artifact", "path": "data/present.json", "why": "w"}


# ---------------------------------------------------------------------------
# compute: budget_from and the tierless form
# ---------------------------------------------------------------------------


def _budgeted(recorded: bool) -> list[dict[str, Any]]:
    approval: dict[str, Any] = {"id": "spend-cap", "kind": "approval", "decision": "Owner caps the spend at $50",
                                "cost_usd": 50.0, "why": "w"}
    if recorded:
        approval["record"] = {"path": "data/present.json"}
    return [
        PRESENT,
        # Listed before the approval: assess still resolves the approval first.
        {"id": "run", "kind": "compute", "tier": "cloud_cpu", "hours_unknown": True, "budget_from": "spend-cap",
         "why": "w"},
        approval,
    ]


def test_budget_awaiting_approval_is_gated_with_the_run_after_it(sources: SourceSet) -> None:
    a = assess_question(question(_budgeted(recorded=False)), ctx(sources))
    run = next(r for r in a.results if r.requirement.id == "run")
    assert run.status == NEEDS_APPROVAL
    assert "capped by a $50.00 ceiling that awaits approval (spend-cap)" in run.detail
    assert a.verdict == GATED
    assert [s["requirement"] for s in a.next_steps] == ["spend-cap", "run"]
    assert a.next_steps[1]["after"] == ["spend-cap"]
    # The ceiling is counted once, on the approval step.
    assert a.unblock["known_cost_usd"] == 50.0


def test_recorded_budget_is_runnable_and_not_gated_again(sources: SourceSet) -> None:
    a = assess_question(question(_budgeted(recorded=True)), ctx(sources))
    run = next(r for r in a.results if r.requirement.id == "run")
    assert run.status == MET and run.cost_usd == 50.0
    assert "spend capped at the approved $50.00 (spend-cap)" in run.detail
    # $50 is above the $10 autonomy limit, but the owner already approved it.
    assert a.verdict == RUNNABLE
    assert not any("compute-total" in b for b in a.blockers)


def test_recorded_budget_on_a_tier_of_unknown_availability_is_unverified(sources: SourceSet) -> None:
    reqs = _budgeted(recorded=True)
    reqs[1]["tier"] = "lab"
    a = assess_question(question(reqs), ctx(sources))
    assert next(r for r in a.results if r.requirement.id == "run").status == UNVERIFIED


def test_budget_from_problems_are_reported_and_fail_closed(sources: SourceSet) -> None:
    reqs = [
        PRESENT,
        {"id": "a", "kind": "approval", "decision": "d", "why": "w"},
        {"id": "no-cost", "kind": "compute", "tier": "cloud_cpu", "hours_unknown": True, "budget_from": "a",
         "why": "w"},
        {"id": "not-approval", "kind": "compute", "tier": "cloud_cpu", "hours_unknown": True,
         "budget_from": "have", "why": "w"},
        {"id": "with-hours", "kind": "compute", "tier": "cloud_cpu", "vcpu_hours": 2, "budget_from": "a",
         "why": "w"},
    ]
    problems = validate_questions([question(reqs)], None)
    assert "q/no-cost: budget_from approval 'a' records no positive cost_usd" in problems
    assert "q/not-approval: budget_from names 'have', not an approval requirement" in problems
    assert "q/with-hours: budget_from applies only with hours_unknown" in problems
    a = assess_question(question(reqs), ctx(sources))
    status = {r.requirement.id: r.status for r in a.results}
    # Without a costed approval the hours stay unknown; hours given are used as given.
    assert status["no-cost"] == UNVERIFIED and status["not-approval"] == UNVERIFIED
    assert status["with-hours"] == MET


def test_tierless_compute_is_unverified_and_valid(sources: SourceSet) -> None:
    r = resolve(one("compute", hours_unknown=True), ctx(sources))
    assert r.status == UNVERIFIED
    assert r.detail == "no compute tier or hours recorded, so neither availability nor the spend can be checked"
    assert r.remediation is not None and r.remediation.kind == "compute"
    assert validate_questions([question([{"id": "c", "kind": "compute", "hours_unknown": True, "why": "w"}])],
                              None) == []
    bad = question([{"id": "c", "kind": "compute", "why": "w"}])
    assert validate_questions([bad], None) == ["q/c: needs tier or hours_unknown"]
    assert resolve(bad.requirements[0], ctx(sources)).detail.startswith("malformed compute requirement")


# ---------------------------------------------------------------------------
# readiness: cited sources and required spec fields
# ---------------------------------------------------------------------------


def test_readiness_reports_missing_sources_and_spec_fields(sources: SourceSet) -> None:
    registry = sources.registry_dir
    registry.mkdir(parents=True)
    (registry / "policy.v1.json").write_text(
        json.dumps({"schema": "lupine.solvability.policy.v1", **POLICY}), encoding="utf-8"
    )
    doc = {
        "schema": "lupine.solvability.questions.v1",
        "questions": [
            {"id": "q", "title": "t", "question": "q?", "kind": "campaign", "stage": "idea",
             "sources": ["data/present.json", "tools/does_not_exist.py", "lupine:paper/x.md"],
             "requirements": [PRESENT, {"id": "cap", "kind": "capability", "why": "w"}]},
        ],
    }
    (registry / "questions.v1.json").write_text(json.dumps(doc), encoding="utf-8")
    engine = Engine(sources)
    engine.__dict__["ontology"] = None  # no ledger in this fixture; bindings are not under test
    ready = engine.readiness()
    problems = ready["registry_problems"]
    assert "q: cited source tools/does_not_exist.py does not exist" in problems
    assert "q/cap: needs capability" in problems
    # A source in a root this run was not given cannot be shown missing;
    # readiness says it was not checked.
    assert not any("lupine:paper/x.md" in p for p in problems)
    assert "cited sources in root(s) lupine not checked: root not given" in ready["unverified"]
    assert ready["ready"] is False


# ---------------------------------------------------------------------------
# next steps: checkout per root, optional steps
# ---------------------------------------------------------------------------


def test_missing_root_keeps_the_checkout_step_over_an_authored_remediation(sources: SourceSet) -> None:
    authored = {"action": "Commit the all-electron runner.", "kind": "authoring", "effort": "L"}
    r = resolve(one("artifact", root="lupine", path="x.py", remediation=authored), ctx(sources))
    assert r.status == UNVERIFIED
    assert r.remediation is not None and r.remediation.kind == "provenance_recovery"
    assert "--extra-root lupine=<path>" in r.remediation.action
    rec = resolve(one("approval", decision="d", record={"root": "lupine", "path": "decision.md"},
                      remediation=authored), ctx(sources))
    assert rec.status == UNVERIFIED and rec.remediation.kind == "provenance_recovery"
    # Once the root is there, the authored step is what remains.
    lupine = sources.rhizo.parent / "lupine"
    lupine.mkdir()
    sources.extras["lupine"] = lupine
    missing = resolve(one("artifact", root="lupine", path="x.py", remediation=authored), ctx(sources))
    assert missing.status == UNMET and missing.remediation.action == "Commit the all-electron runner."


def test_requirements_in_one_missing_root_share_one_checkout_step(sources: SourceSet) -> None:
    reqs = [
        {"id": f"in-{i}", "kind": "artifact", "root": "lupine", "path": f"f{i}.md", "why": "w"} for i in (1, 2, 3)
    ] + [
        {"id": "other-root", "kind": "artifact", "root": "gcs", "path": "g.json", "why": "w"},
        {"id": "run", "kind": "artifact", "path": "data/missing.json", "why": "w",
         "remediation": {"action": "run it", "kind": "compute", "effort": "M", "after": ["in-3"]}},
    ]
    a = assess_question(question(reqs), ctx(sources))
    checkouts = [s for s in a.next_steps if s["kind"] == "provenance_recovery"]
    assert sorted((s["requirement"], s.get("also")) for s in checkouts) == [
        ("checkout:gcs", ["other-root"]),
        ("checkout:lupine", ["in-1", "in-2", "in-3"]),
    ]
    assert a.unblock["steps"] == 3
    # A dependency on a requirement with no authored step is satisfied by its checkout.
    assert [s["requirement"] for s in a.next_steps][-1] == "run"


def test_optional_steps_are_listed_only_when_the_question_can_proceed(sources: SourceSet) -> None:
    marker = {"id": "bundle", "kind": "artifact", "path": "evidence/bundle.json", "optional": True, "why": "w",
              "remediation": {"action": "Ingest the results.", "kind": "ingestion", "effort": "S"}}
    silent = {"id": "silent", "kind": "artifact", "path": "x.json", "optional": True, "why": "w"}
    a = assess_question(question([PRESENT, marker, silent]), ctx(sources))
    assert a.verdict == ANSWERABLE_NOW
    assert a.next_steps == [{"requirement": "bundle", "status": UNMET, "action": "Ingest the results.",
                             "kind": "ingestion", "effort": "S", "optional": True}]
    assert a.unblock["steps"] == 0 and a.unblock["effort"] == "none"
    blocked = assess_question(question([PRESENT, marker, {"id": "gap", "kind": "artifact", "path": "no.json",
                                                          "why": "w"}]), ctx(sources))
    assert blocked.verdict == BLOCKED
    assert [s["requirement"] for s in blocked.next_steps] == ["gap"]


def test_markdown_separates_optional_steps() -> None:
    base = {
        "as_of": "2026-11-28", "engine": {"version": "0"}, "advisory": "a",
        "sources": {"rhizo": {"commit": "0" * 40}, "ledger": {"commit": "1" * 40},
                    "ontology": {"sha256": "sha256:" + "2" * 64, "verification": "v"}},
        "summary": {"questions": 1, "mean_coverage": 1.0,
                    "by_verdict": {"answerable_now": 1, "runnable": 0, "gated": 0, "unverified": 0, "blocked": 0}},
        "readiness": {"ready": True, "blockers": [], "unverified": []},
        "questions": [{"rank": 1, "id": "q", "title": "T", "verdict": "answerable_now", "coverage": 1.0,
                       "bindings": {}, "next_steps": [{"requirement": "bundle", "action": "Ingest the results.",
                                                       "kind": "ingestion", "effort": "S", "optional": True}]}],
        "chains": [], "coverage_matrix": {}, "registry_problems": [],
    }
    md = render_markdown(base)
    assert "Nothing required: run the analysis (optional: Ingest the results.)" in md


# ---------------------------------------------------------------------------
# capability remediation; uncertified reasons
# ---------------------------------------------------------------------------


def _cap(cap: str, certification: str, path: str = "tools/x.py") -> Resource:
    return Resource(id=f"capability:t:{cap}:{path}", kind="capability", path=path, facets={"capability": cap},
                    certified=False, certification=certification)


@pytest.mark.parametrize(
    ("certification", "expected", "effort"),
    [
        ("implementation present (tools/md.py) but no test file references md", "add a test that exercises tools/x.py",
         "S"),
        ("archived only (archive/phonon.py)", "port the archived code into active code, with tests", "M"),
        ("suite 'phonon_dos' is served only by the mock backend (b/mock.py)", "wire a real backend", "M"),
        ("something new; more", "resolve what keeps it from evidence grade (something new)", "M"),
    ],
)
def test_capability_remediation_follows_the_recorded_reason(
    sources: SourceSet, certification: str, expected: str, effort: str
) -> None:
    r = resolve(one("capability", capability="calc.md"), ctx(sources, [_cap("calc.md", certification)]))
    assert r.status == UNCERTIFIED
    assert expected in r.remediation.action and r.remediation.effort == effort
    assert "mock fallback" not in r.remediation.action or "mock" in certification


def test_capability_remediation_combines_reasons(sources: SourceSet) -> None:
    hits = [_cap("calc.phonon", "archived only (archive/p.py)", "archive/p.py"),
            _cap("calc.phonon", "suite 'phonon_dos' is served only by the mock backend (m.py)", "suite.py")]
    r = resolve(one("capability", capability="calc.phonon"), ctx(sources, hits))
    assert r.remediation.action == (
        "Make calc.phonon evidence-grade: port the archived code into active code, with tests; "
        "wire a real backend for the suite (it is served only by the mock)."
    )


def _pred(material: str, model: str, certified: bool, why: str = "") -> Resource:
    return Resource(id=f"prediction:t:{material}:{model}", kind="prediction", path=f"data/{model}.json",
                    facets={"property": "C11", "material": material, "model": model},
                    certified=certified, certification=why or "ok")


def test_uncertified_reasons_come_only_from_rows_that_block(sources: SourceSet) -> None:
    rows = [
        _pred("Ag", "m1", True), _pred("Ag", "m2", True),
        _pred("Ag", "m3", False, "irrelevant: Ag is already covered"),
        _pred("Nb", "m1", False, "Born screen fails for Nb"), _pred("Nb", "m2", False, "Born screen fails for Nb"),
    ]
    r = resolve(one("prediction", property="C11", materials=["Ag", "Nb"], min_models=2), ctx(sources, rows))
    assert r.status == UNCERTIFIED
    assert "Born screen fails for Nb" in r.detail and "irrelevant" not in r.detail
    assert "uncertified only: Nb" in r.detail
    # Without a materials list the short materials are loose minus covered.
    r = resolve(one("prediction", property="C11", min_models=2, min_materials=2), ctx(sources, rows))
    assert "Born screen fails for Nb" in r.detail and "irrelevant" not in r.detail


# ---------------------------------------------------------------------------
# reference exclusions; spin method ids
# ---------------------------------------------------------------------------


def _ref(material: str, path: str, method: str = "experiment") -> Resource:
    return Resource(id=f"reference:t:{material}:{path}", kind="reference", path=path,
                    facets={"property": "C44", "material": material, "class": "perovskites", "method": method},
                    certified=True, certification="cited")


def test_exclude_materials_of_drops_prior_panel_materials(sources: SourceSet) -> None:
    write(sources.rhizo, "data/round1_targets.json", "{}")
    write(sources.rhizo, "data/empty_panel.json", "{}")
    refs = [_ref("SrTiO3", "data/round1_targets.json"), _ref("SrTiO3", "data/other.json"),
            _ref("BaTiO3", "data/other.json")]
    c = ctx(sources, refs)
    spec = {"property": "C44", "class": "perovskites", "min_materials": 2}
    assert resolve(one("reference", **spec), c).status == MET
    r = resolve(one("reference", **spec, exclude_materials_of=["data/round1_targets.json"]), c)
    # SrTiO3 is named by the prior panel, so its other row does not count either.
    assert r.status == UNMET
    assert r.detail == "C44: 1 certified material(s) in perovskites outside 1 excluded material(s); needs 2"
    missing = resolve(one("reference", **spec, exclude_materials_of=["data/nope.json"]), c)
    assert missing.status == UNMET and missing.detail == "exclude_materials_of names data/nope.json, which does not exist"
    uncataloged = resolve(one("reference", **spec, exclude_materials_of=["data/empty_panel.json"]), c)
    assert uncataloged.status == UNMET and "cannot be applied" in uncataloged.detail
    bad = question([PRESENT, {"id": "x", "kind": "reference", "property": "C44", "exclude_materials_of": "a.json",
                              "why": "w"}])
    assert validate_questions([bad], None) == ["q/x: exclude_materials_of must be a non-empty list of repository paths"]


def test_spin_method_ids_are_never_satisfied_by_plain_pbe(sources: SourceSet) -> None:
    assert facets.reference_method_certified("DFT-PBE-NM") and facets.reference_method_certified("DFT-PBE-spin")
    rows = [_ref("Fe", "data/v.json", method="DFT-PBE")]
    for method in ("DFT-PBE-NM", "DFT-PBE-spin"):
        r = resolve(one("reference", property="C44", materials=["Fe"], methods=[method]), ctx(sources, rows))
        assert r.status == UNMET
    nm = [_ref("Fe", "data/v.json", method="DFT-PBE-NM")]
    assert resolve(one("reference", property="C44", materials=["Fe"], methods=["DFT-PBE-NM"]),
                   ctx(sources, nm)).status == MET


# ---------------------------------------------------------------------------
# artifacts: glob lists, the engine's own files
# ---------------------------------------------------------------------------


def test_glob_list_is_any_of(sources: SourceSet) -> None:
    r = resolve(one("artifact", glob=["gcp/**/*.py", "data/p*.json"]), ctx(sources))
    assert r.status == MET and r.detail == "gcp/**/*.py or data/p*.json present"
    none = resolve(one("artifact", glob=["gcp/**/*.py", "tools/**/*.py"]), ctx(sources))
    assert none.status == UNMET and none.detail == "0 file(s) match gcp/**/*.py or tools/**/*.py; needs at least 1"
    problems = validate_questions([question([PRESENT, {"id": "g", "kind": "artifact", "glob": [], "why": "w"}])], None)
    assert problems == ["q/g: needs path or glob", "q/g: glob must be a non-empty string or a non-empty list of strings"]


def test_engine_files_never_satisfy_a_glob_or_directory(sources: SourceSet) -> None:
    root = sources.rhizo
    write(root, "tools/solvability/catalog/capabilities.py", 'PATTERN = r"cascade|primary_knock"\n')
    write(root, "python/tests/test_solvability_x.py", "# cascade\n")
    write(root, "docs/solvability/authoring.md", "cascade\n")
    c = ctx(sources)
    for spec in ({"glob": "**/*.py"}, {"glob": "**/*"}, {"path": "tools"}, {"path": "python"}):
        r = resolve(one("artifact", **spec, must_contain="cascade"), c)
        assert r.status == UNMET, (spec, r.detail)
    # Naming the engine's own path still works.
    assert resolve(one("artifact", path="tools/solvability/catalog/capabilities.py", must_contain="cascade"),
                   c).status == MET
    assert resolve(one("artifact", path="tools/solvability", must_contain="cascade"), c).status == MET
    write(root, "tools/cascade_md.py", "def run_cascade():\n    pass\n")
    assert resolve(one("artifact", glob="**/*.py", must_contain="cascade"), c).status == MET
    # Another root is not the engine's tree.
    other = root.parent / "lupine"
    write(other, "tools/solvability/x.py", "cascade\n")
    sources.extras["lupine"] = other
    assert resolve(one("artifact", root="lupine", glob="**/*.py", must_contain="cascade"), c).status == MET


# ---------------------------------------------------------------------------
# models: a lane serves the checkpoint it loads
# ---------------------------------------------------------------------------


RUNNER = '''
def build(mlip_id):
    if mlip_id == "chgnet":
        return load_chgnet()
    if mlip_id == "m3gnet":
        model_name = os.environ.get("M3GNET_MODEL_NAME", "M3GNet-PES-MatPES-PBE-2025.2")
        return load(model_name)
    if mlip_id == "orb-v3":
        return load_orb()
'''


def test_lane_is_attributed_to_the_checkpoint_it_loads(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    write(root, caps.CELL_RUNNER, RUNNER)
    write(root, caps.BACKEND_CATALOG, json.dumps({"backends": [
        {"mlip_id": "m3gnet", "label": "M3GNet", "target_job": "mlip-cell-m3gnet", "notes": "MatGL"},
        {"mlip_id": "chgnet", "label": "CHGNet", "target_job": "mlip-cell-chgnet", "notes": ""},
    ]}))
    write(root, "data/mlip_benchmarks/evidence_campaigns/c.json", json.dumps({
        "campaign_id": "c1", "mlips": [{"mlip_id": "m3gnet", "enabled": False, "blocked_reason": "image canary"}],
    }))
    assert caps._lane_checkpoints(caps._Ctx(sources=SourceSet(rhizo=root), root=root, result=caps.ScanResult())) == {
        "m3gnet": ("M3GNET_MODEL_NAME", "M3GNet-PES-MatPES-PBE-2025.2")
    }
    result = caps.scan(SourceSet(rhizo=root))
    models = {r.facets["model"]: r for r in result.resources if r.kind == "model"}
    assert "m3gnet" not in models
    lane = models["m3gnet-matpes-pbe"]
    assert lane.facets["backend_ids"] == ["m3gnet"]
    # The evidence campaign names the lane id; its hold still attaches.
    assert not lane.certified and "cloud lane held: c1: 'image canary'" in lane.certification
    assert "lane m3gnet loads M3GNet-PES-MatPES-PBE-2025.2 by default" in lane.note
    assert models["chgnet"].facets["backend_ids"] == ["chgnet"]
    c = Context(catalog=Catalog(result.resources), sources=SourceSet(rhizo=root), policy=POLICY)
    r = resolve(one("model", model="m3gnet"), c)
    assert r.status == UNMET
    # The lane's recorded hold still applies after a repoint, so the hint carries it.
    assert r.detail == (
        "model(s) not in any backend catalog: m3gnet (lane m3gnet runs m3gnet-matpes-pbe); "
        "lane m3gnet: cloud lane held: c1: 'image canary'"
    )
    assert "point the existing lane at its checkpoint, then clear its recorded hold" in r.remediation.action


# ---------------------------------------------------------------------------
# capability gap detectors
# ---------------------------------------------------------------------------


def test_gap_functions_are_detected_outside_statics(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    write(root, "tools/finetune_lane.py", "def finetune_model(cfg):\n    return cfg\n\n    def fine_tune_inner():\n        pass\n")
    write(root, "tools/solvability/catalog/capabilities.py", "def fine_tune_pattern_table():\n    pass\n")
    write(root, "archive/old/gpr.py", "def fit_delta_gpr():\n    pass\n")
    write(root, "gcp/aims/run.py", "def run_fhi_aims(x):\n    pass\n")
    result = caps.scan(SourceSet(rhizo=root))
    found = {r.facets["capability"]: r for r in result.resources if r.kind == "capability"}
    assert set(found) >= {"train.finetune", "dft.allelectron"}
    assert "calc.delta.embedding_gpr" not in found  # archive/ is excluded
    finetune = found["train.finetune"]
    assert finetune.path == "tools/finetune_lane.py" and finetune.note == "tools/finetune_lane.py defines finetune_model"
    assert not finetune.certified and "no test file references finetune_model" in finetune.certification
    write(root, "python/tests/test_finetune.py", "from tools.finetune_lane import finetune_model\n")
    found = {r.facets["capability"]: r for r in caps.scan(SourceSet(rhizo=root)).resources if r.kind == "capability"}
    assert found["train.finetune"].certified


def test_build_exports_are_gap_candidates(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    write(root, f"{caps.STATICS_DIR}/__init__.py",
          "from lupine_distill.statics.structures import SUPPORTED_STRUCTURE_TYPES\n"
          "from lupine_distill.statics.alloys import build_sro_supercell\n")
    write(root, f"{caps.STATICS_DIR}/structures.py", 'SUPPORTED_STRUCTURE_TYPES = ("fcc",)\n')
    write(root, f"{caps.STATICS_DIR}/alloys.py", "def build_sro_supercell(x):\n    return x\n")
    write(root, "python/tests/test_sro.py", "build_sro_supercell\n")
    found = {r.facets["capability"]: r for r in caps.scan(SourceSet(rhizo=root)).resources if r.kind == "capability"}
    assert found["calc.alloy.sro"].certified
    assert found["calc.alloy.sro"].path == f"{caps.STATICS_DIR}/alloys.py"
