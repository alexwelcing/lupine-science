"""Regression tests for the second adversarial review of the engine fixes (2026-11-28).

Each test pins one confirmed finding:

* the engine's own tests never certify Rhizo code once ported (invariant 6);
* a '..' spelling never steps around the ENGINE_OWNED guard;
* ``build_*`` exports close only the structure-builder gap;
* gap-function patterns match whole identifier tokens;
* an approved ceiling caps one compute requirement, and only a scored one;
* a tierless compute with hours or a budget is reported;
* a lane is read from its own branch (AST), an unknown checkpoint makes the
  lane opaque, and a campaigns/v1 pin follows the lane's checkpoint;
* the Z2 provenance must pin the current lock (in test_solvability_references);
* missing-root checkout steps: the right flag, one ``checkout:<root>`` step,
  authored work listed after it, never merged with authored steps;
* optional steps use the resolved remediation.

All fixtures are synthetic.
"""

from __future__ import annotations

import json
import re
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

import sys  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.assess import assess_question, parse_question, validate_questions  # noqa: E402
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.catalog import capabilities as caps  # noqa: E402
from tools.solvability.model import (  # noqa: E402
    BLOCKED,
    GATED,
    MET,
    RUNNABLE,
    UNMET,
    UNVERIFIED,
    UNVERIFIED_VERDICT,
)
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet, engine_owned  # noqa: E402

POLICY: dict[str, Any] = {
    "autonomy_limit_usd": 10.0,
    "compute_tiers": {
        "cloud_cpu": {"available": True, "usd_per_vcpu_hour": 0.05, "usd_per_gpu_hour": 0},
    },
}


@pytest.fixture()
def sources(tmp_path: Path) -> SourceSet:
    rhizo = tmp_path / "rhizo"
    (rhizo / "data").mkdir(parents=True)
    (rhizo / "data" / "present.json").write_text("{}", encoding="utf-8")
    return SourceSet(rhizo=rhizo, registry_dir=tmp_path / "registry")


def ctx(sources: SourceSet) -> Context:
    return Context(catalog=Catalog([]), sources=sources, policy=POLICY)


def question(requirements: list[dict[str, Any]]):
    return parse_question(
        {"id": "q", "title": "t", "question": "q?", "kind": "campaign", "stage": "idea",
         "requirements": requirements}
    )


def one(kind: str, **spec: Any):
    return question([{"id": "r", "kind": kind, "why": "w", **spec}]).requirements[0]


def write(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def capabilities(root: Path) -> dict[str, Any]:
    return {r.facets["capability"]: r for r in caps.scan(SourceSet(rhizo=root)).resources if r.kind == "capability"}


def models(root: Path) -> tuple[dict[str, Any], list[str]]:
    result = caps.scan(SourceSet(rhizo=root))
    return {r.facets["model"]: r for r in result.resources if r.kind == "model"}, result.unmapped


PRESENT = {"id": "have", "kind": "artifact", "path": "data/present.json", "why": "w"}


# ---------------------------------------------------------------------------
# no self-evidence
# ---------------------------------------------------------------------------


def test_engine_tests_never_certify_rhizo_code(tmp_path: Path) -> None:
    """Once ported, python/tests/test_solvability_*.py sit in the test index's
    glob; their fixtures name the functions the gap detectors look for."""
    root = tmp_path / "rhizo"
    write(root, "tools/finetune_lane.py", "def finetune_model(cfg):\n    return cfg\n")
    write(root, "python/tests/test_solvability_reviewer_issues.py", "finetune_model\nrun_fhi_aims\n")
    found = capabilities(root)
    assert not found["train.finetune"].certified
    assert "no test file references finetune_model" in found["train.finetune"].certification
    write(root, "python/tests/test_finetune.py", "from tools.finetune_lane import finetune_model\n")
    assert capabilities(root)["train.finetune"].certified


def test_dotdot_never_steps_around_the_engine_guard(sources: SourceSet) -> None:
    root = sources.rhizo
    write(root, "tools/solvability/catalog/capabilities.py", 'PATTERN = r"primary_knock"\n')
    assert engine_owned("tools/../tools/solvability/catalog/capabilities.py")
    assert engine_owned("./tools/solvability/x.py")
    c = ctx(sources)
    for spec in ({"path": "tools/../tools"}, {"glob": "tools/../tools/**/*.py"}, {"path": "/etc"}):
        r = resolve(one("artifact", **spec, must_contain="primary_knock"), c)
        assert r.status == UNMET and "climbs out of its root" in r.detail, (spec, r.detail)
    assert resolve(one("artifact", glob="./tools/**/*.py", must_contain="primary_knock"), c).status == UNMET
    # The engine's own path can still be named on purpose.
    assert resolve(one("artifact", path="tools/solvability", must_contain="primary_knock"), c).status == MET
    problems = validate_questions([question([PRESENT, {"id": "d", "kind": "artifact", "glob": ["a/*.md", "../x"],
                                                        "why": "w"}])], None)
    assert problems == ["q/d: glob ../x climbs out of its root ('..' or an absolute path)"]
    record = validate_questions([question([PRESENT, {"id": "a", "kind": "approval", "decision": "d", "why": "w",
                                                      "record": {"path": "../decision.md"}}])], None)
    assert record == ["q/a: path ../decision.md climbs out of its root ('..' or an absolute path)"]


# ---------------------------------------------------------------------------
# gap detectors
# ---------------------------------------------------------------------------


def _statics(root: Path, names: list[str]) -> None:
    imports = "".join(f"from lupine_distill.statics.builders import {n}\n" for n in names)
    write(root, f"{caps.STATICS_DIR}/__init__.py",
          "from lupine_distill.statics.structures import SUPPORTED_STRUCTURE_TYPES\n" + imports)
    write(root, f"{caps.STATICS_DIR}/structures.py", 'SUPPORTED_STRUCTURE_TYPES = ("fcc",)\n')
    write(root, f"{caps.STATICS_DIR}/builders.py", "".join(f"def {n}(x):\n    return x\n\n" for n in names))
    write(root, "python/tests/test_builders.py", "\n".join(names) + "\n")


def test_build_exports_close_only_the_structure_builder_gap(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    _statics(root, ["build_phonon_supercell", "build_l12_apb_slab", "build_charged_vacancy_cell",
                    "build_sro_supercell"])
    found = capabilities(root)
    for cap in ("calc.phonon", "calc.apb", "calc.defect.charged"):
        assert cap not in found, cap
    assert found["calc.alloy.sro"].certified
    assert caps.GAP_BUILD_CAPS == frozenset({"calc.alloy.sro"})


@pytest.mark.parametrize(
    ("cap", "name", "matches"),
    [
        ("train.finetune", "finetune_model", True),
        ("train.finetune", "fine_tune_mace", True),
        ("train.finetune", "run_finetuning", True),
        ("train.finetune", "define_tuning_grid", False),
        ("dft.allelectron", "run_fhi_aims", True),
        ("dft.allelectron", "wien2k_cross_check", True),
        ("dft.allelectron", "all_electron_anchor", True),
        ("dft.allelectron", "overall_electronegativity", False),
        ("dft.allelectron", "small_electron_density", False),
        ("dft.allelectron", "install_electron_app", False),
        ("dft.allelectron", "get_all_electron_density", False),
        ("calc.delta.embedding_gpr", "fit_delta_gpr", True),
        ("calc.delta.embedding_gpr", "residual_embedding_gpr", True),
        ("calc.delta.embedding_gpr", "gaussian_process_residuals", True),
        ("calc.delta.embedding_gpr", "deltagpr", False),
    ],
)
def test_gap_function_patterns_match_whole_tokens(cap: str, name: str, matches: bool) -> None:
    assert bool(re.search(caps.GAP_FUNCTION_PATTERNS[cap], name, re.IGNORECASE)) is matches


# ---------------------------------------------------------------------------
# budget_from
# ---------------------------------------------------------------------------


def _approval(**extra: Any) -> dict[str, Any]:
    return {"id": "cap", "kind": "approval", "decision": "Owner caps the spend at $50", "cost_usd": 50.0,
            "record": {"path": "data/present.json"}, "why": "w", **extra}


def _run(rid: str) -> dict[str, Any]:
    return {"id": rid, "kind": "compute", "tier": "cloud_cpu", "hours_unknown": True, "budget_from": "cap",
            "why": "w"}


def test_one_approved_ceiling_caps_one_compute(sources: SourceSet) -> None:
    q = question([PRESENT, _approval(), _run("run-a"), _run("run-b"), _run("run-c")])
    problems = validate_questions([q], None)
    assert "q/run-b: budget_from 'cap' already caps run-a; one approved ceiling caps one compute requirement" in problems
    assert "q/run-c: budget_from 'cap' already caps run-a; one approved ceiling caps one compute requirement" in problems
    a = assess_question(q, ctx(sources))
    status = {r.requirement.id: (r.status, r.detail) for r in a.results}
    assert status["run-a"][0] == MET
    assert status["run-b"] == (
        UNMET,
        "malformed compute requirement: budget_from 'cap' already caps run-a; one approved ceiling caps one compute "
        "requirement",
    )
    assert a.verdict == BLOCKED
    single = assess_question(question([PRESENT, _approval(), _run("run-a")]), ctx(sources))
    assert single.verdict == RUNNABLE


def test_an_optional_approval_never_caps_a_spend(sources: SourceSet) -> None:
    q = question([PRESENT, _approval(optional=True), _run("run")])
    assert validate_questions([q], None) == [
        "q/run: budget_from approval 'cap' is optional; the ceiling it gates must be a scored requirement"
    ]
    a = assess_question(q, ctx(sources))
    run = next(r for r in a.results if r.requirement.id == "run")
    assert run.status == UNVERIFIED and "hours not recorded" in run.detail
    assert a.verdict == UNVERIFIED_VERDICT


def test_tierless_compute_with_hours_or_a_budget_is_reported() -> None:
    for extra in ({"vcpu_hours": 4}, {"budget_from": "cap"}):
        q = question([PRESENT, _approval(), {"id": "c", "kind": "compute", "hours_unknown": True, "why": "w", **extra}])
        assert "q/c: a compute with budget_from or recorded hours needs a tier" in validate_questions([q], None)


# ---------------------------------------------------------------------------
# lanes and checkpoints
# ---------------------------------------------------------------------------


RUNNER = '''
import os


def load_calculator(mlip_id):
    if mlip_id == "sevennet":
        return load_sevennet()
    if mlip_id.startswith("uma-"):
        name = os.environ.get("UMA_MODEL_NAME", "uma-s-1p1")
        return load_uma(name)
    if mlip_id == "m3gnet":
        return _load_m3gnet()
    if mlip_id == "chgnet":
        first = os.environ.get("CHGNET_MODEL_NAME", "CHGNet-0.3.0")
        second = os.environ.get("CHGNET_ALT_MODEL_NAME", "CHGNet-0.2.0")
        return load(first or second)


def _load_m3gnet():
    return load(os.environ.get("M3GNET_MODEL_NAME", "M3GNet-PES-MatPES-PBE-2025.2"))
'''


def _lane_ctx(root: Path) -> caps._Ctx:
    return caps._Ctx(sources=SourceSet(rhizo=root), root=root, result=caps.ScanResult())


def test_lane_checkpoints_read_only_the_lanes_own_branch(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    write(root, caps.CELL_RUNNER, RUNNER)
    c = _lane_ctx(root)
    # The UMA branch is not a == branch, so its default does not land on sevennet;
    # a helper the branch calls is followed; two defaults are not guessed.
    assert caps._lane_checkpoints(c) == {"m3gnet": ("M3GNET_MODEL_NAME", "M3GNet-PES-MatPES-PBE-2025.2")}
    assert c.result.unmapped == [f"{caps.CELL_RUNNER}:lane:chgnet:ambiguous checkpoint"]


def _lane_tree(root: Path, checkpoint: str, manifest_model: str | None = None) -> None:
    write(root, caps.CELL_RUNNER, f'''
import os


def build(mlip_id):
    if mlip_id == "m3gnet":
        return load(os.environ.get("M3GNET_MODEL_NAME", "{checkpoint}"))
''')
    write(root, caps.BACKEND_CATALOG, json.dumps({"backends": [
        {"mlip_id": "m3gnet", "label": "M3GNet", "target_job": "mlip-cell-m3gnet", "notes": "MatGL"},
    ]}))
    write(root, "data/mlip_benchmarks/evidence_campaigns/c.json", json.dumps({
        "campaign_id": "c1", "mlips": [{"mlip_id": "m3gnet", "enabled": True}],
    }))
    if manifest_model:
        write(root, "campaigns/v1/lit.json", json.dumps({
            "campaign_id": "literature.x.v1",
            "available_models": [{"model_id": manifest_model, "artifact_hash": "sha256:" + "a" * 64}],
        }))


def test_unknown_checkpoint_makes_the_lane_opaque(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    _lane_tree(root, "M3GNet-PES-OMat24-PBE-2026.1", manifest_model="m3gnet")
    found, unmapped = models(root)
    # The lane loads something facets does not know: it is not the original M3GNet.
    assert not any("m3gnet" in r.facets.get("backend_ids", []) for r in found.values())
    assert "m3gnet" not in found
    assert unmapped == [f"{caps.CELL_RUNNER}:checkpoint:M3GNet-PES-OMat24-PBE-2026.1"]
    c = Context(catalog=Catalog(caps.scan(SourceSet(rhizo=root)).resources), sources=SourceSet(rhizo=root),
                policy=POLICY)
    assert resolve(one("model", model="m3gnet"), c).status == UNMET


def test_manifest_pin_on_a_lane_certifies_the_checkpoint_it_loads(tmp_path: Path) -> None:
    root = tmp_path / "rhizo"
    _lane_tree(root, "M3GNet-PES-MatPES-PBE-2025.2", manifest_model="m3gnet")
    found, _unmapped = models(root)
    assert "m3gnet" not in found  # no phantom manifest-only model
    lane = found["m3gnet-matpes-pbe"]
    assert lane.certified and "artifact hash pinned in 1 campaign manifest(s)" in lane.certification
    c = Context(catalog=Catalog(caps.scan(SourceSet(rhizo=root)).resources), sources=SourceSet(rhizo=root),
                policy=POLICY)
    r = resolve(one("model", model="m3gnet"), c)
    assert r.status == UNMET and r.detail.startswith("model(s) not in any backend catalog: m3gnet")
    assert resolve(one("model", model="m3gnet-matpes-pbe"), c).status == MET


# ---------------------------------------------------------------------------
# missing-root checkout steps
# ---------------------------------------------------------------------------


def test_the_ledger_checkout_names_the_flag_the_cli_accepts(sources: SourceSet) -> None:
    r = resolve(one("artifact", root="ledger", path="content/x.json"), ctx(sources))
    assert r.status == UNVERIFIED
    assert r.remediation.action == (
        "Check out the 'ledger' source and pass --ledger-root <path> (or set LUPINE_LEDGER_ROOT) to verify."
    )
    lupine = resolve(one("artifact", root="lupine", path="x.json"), ctx(sources))
    assert "--extra-root lupine=<path>" in lupine.remediation.action


def test_authored_work_in_a_missing_root_follows_the_checkout(sources: SourceSet) -> None:
    """A checkout cannot commit a runner the sources call uncommitted: the
    authored step stays, after the checkout, and a dependent waits for it."""
    reqs = [
        {"id": "runner", "kind": "artifact", "root": "lupine", "path": "aims/run.py", "why": "w",
         "remediation": {"action": "Commit the FHI-aims runner.", "kind": "authoring", "effort": "M"}},
        {"id": "spec", "kind": "artifact", "root": "lupine", "path": "anchor.json", "why": "w"},
        {"id": "signoff", "kind": "approval", "decision": "Owner signs off", "why": "w",
         "remediation": {"action": "Owner signs off on the runner.", "kind": "approval", "effort": "S",
                         "after": ["runner"]}},
    ]
    a = assess_question(question(reqs), ctx(sources))
    assert [s["requirement"] for s in a.next_steps] == ["checkout:lupine", "runner", "signoff"]
    checkout, runner, _signoff = a.next_steps
    assert checkout["also"] == ["runner", "spec"] and checkout["status"] == UNVERIFIED
    assert runner["action"] == "Commit the FHI-aims runner." and runner["after"] == ["checkout:lupine"]
    assert a.unblock["steps"] == 3 and a.unblock["effort"] == "M"


def test_an_authored_access_step_stands_in_for_the_checkout(sources: SourceSet) -> None:
    access = ("Mirror the outputs bucket named by artifact_gcs_prefix (not batch_gcs_prefix) and pass "
              "--extra-root gcs=<dir>.")
    reqs = [
        PRESENT,
        {"id": "sealed", "kind": "artifact", "root": "gcs", "path": "a/b.json", "why": "w",
         "remediation": {"action": access, "kind": "access", "effort": "S"}},
        {"id": "other", "kind": "artifact", "root": "gcs", "path": "c.json", "why": "w"},
    ]
    a = assess_question(question(reqs), ctx(sources))
    assert a.next_steps == [{"requirement": "checkout:gcs", "status": UNVERIFIED, "action": access, "kind": "access",
                             "effort": "S", "also": ["other", "sealed"]}]


def test_authored_recovery_steps_are_never_merged(sources: SourceSet) -> None:
    same = {"action": "Recover the lost bundle from the archive.", "kind": "provenance_recovery", "effort": "XL",
            "cost_usd": 900.0}
    reqs = [
        {"id": "lost-a", "kind": "artifact", "path": "data/a.json", "why": "w", "remediation": dict(same)},
        {"id": "lost-b", "kind": "artifact", "path": "data/b.json", "why": "w", "remediation": dict(same)},
    ]
    a = assess_question(question(reqs), ctx(sources))
    assert [s["requirement"] for s in a.next_steps] == ["lost-a", "lost-b"]
    assert not any("also" in s for s in a.next_steps)
    assert a.unblock["known_cost_usd"] == 1800.0


def test_optional_steps_use_the_resolved_remediation(sources: SourceSet) -> None:
    reqs = [
        PRESENT,
        {"id": "run", "kind": "compute", "tier": "cloud_cpu", "vcpu_hours": 2, "why": "w"},
        {"id": "opt-lupine", "kind": "artifact", "root": "lupine", "path": "paper2/x.json", "optional": True,
         "why": "w", "remediation": {"action": "Write paper2/x.json in the monorepo.", "kind": "authoring",
                                      "effort": "S"}},
        {"id": "opt-missing", "kind": "artifact", "path": "data/out.json", "optional": True, "why": "w",
         "remediation": {"action": "Ingest the run.", "kind": "ingestion", "effort": "S", "compute_hours": 3}},
    ]
    a = assess_question(question(reqs), ctx(sources))
    assert a.verdict == RUNNABLE
    optional = [s for s in a.next_steps if s.get("optional")]
    by_id = {s["requirement"]: s for s in optional}
    assert by_id["checkout:lupine"]["action"].startswith("Check out the 'lupine' source")
    assert by_id["checkout:lupine"]["also"] == ["opt-lupine"]
    assert by_id["opt-lupine"]["after"] == ["checkout:lupine"]
    assert by_id["opt-missing"]["compute_hours"] == 3.0
    assert a.unblock["steps"] == 0  # the compute is met and optional steps are not counted
    order = [s["requirement"] for s in optional]
    assert order.index("checkout:lupine") < order.index("opt-lupine")


def test_gated_question_still_lists_no_optional_steps(sources: SourceSet) -> None:
    reqs = [PRESENT, {"id": "a", "kind": "approval", "decision": "d", "why": "w"},
            {"id": "opt", "kind": "artifact", "path": "x.json", "optional": True, "why": "w",
             "remediation": {"action": "Ingest.", "kind": "ingestion", "effort": "S"}}]
    a = assess_question(question(reqs), ctx(sources))
    assert a.verdict == GATED and not any(s.get("optional") for s in a.next_steps)
