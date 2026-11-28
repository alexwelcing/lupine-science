"""Tests for the registry catalog adapter (tools/solvability/catalog/registry.py).

Unit tests build a miniature Rhizo tree under tmp_path (claims, manifests,
locked panels, Lean sources, literature hypotheses and evidence bundles) and
check ids, facets, cross-references and the fail-closed certification rules.
The real-data tests run only when LUPINE_RHIZO_ROOT names a lupine-rhizo
checkout.
"""

from __future__ import annotations

import hashlib
import json
import os
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.catalog import ScanResult, build_catalog, registry as reg  # noqa: E402
from tools.solvability.model import MET, UNCERTIFIED, UNMET, Requirement, Resource  # noqa: E402
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")


# ---------------------------------------------------------------------------
# Fixture helpers
# ---------------------------------------------------------------------------


def canonical_hash(doc: dict[str, Any], drop: str) -> str:
    body = {k: v for k, v in doc.items() if k != drop}
    text = json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return "sha256:" + hashlib.sha256(text.encode("utf-8")).hexdigest()


def write_json(root: Path, rel: str, doc: Any) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def write_text(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def file_hash(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def pin(path: Path, tamper: bool = False) -> None:
    digest = "0" * 64 if tamper else hashlib.sha256(path.read_bytes()).hexdigest()
    path.with_name(path.name + ".sha256").write_text(f"{digest}  {path.name}\n", encoding="utf-8")


def claim_doc(
    claim_id: str, outcome: str = "pending", bundles: list[str] | None = None
) -> dict[str, Any]:
    refs = [{"bundle_id": b} for b in bundles or []]
    doc: dict[str, Any] = {
        "claim_id": claim_id,
        "version": 1,
        "statement": f"Statement of {claim_id}.",
        "classification": {
            "intent": "confirmatory",
            "outcome": outcome,
            "assurance": "unsupported",
            "strength": "predictive",
        },
        "premises": [
            {
                "premise_id": "p1",
                "statement": "A premise.",
                "support_policy": {"mode": "all" if refs else "unsupported"},
                "bundle_references": refs,
            }
        ],
        "bindings": {
            "lean_theorem": {"status": "unsupported", "reason": "empirical"},
            "runtime_gate": {"status": "unsupported", "reason": "none"},
            "publication": {"status": "bound", "publication_id": "pub", "recurring_claim": "r"},
        },
        "excluded_scope": [],
        "supersedes": [],
    }
    doc["content_hash"] = canonical_hash(doc, "content_hash")
    return doc


def manifest_doc(
    campaign_id: str,
    panel_path: str,
    panel_sha: str,
    claim_id: str,
    models: tuple[str, ...] = ("chgnet", "mace-mp-small"),
) -> dict[str, Any]:
    doc: dict[str, Any] = {
        "campaign_id": campaign_id,
        "version": 1,
        "preregistration_id": f"prereg.{campaign_id}",
        "preregistration": {
            "registered_at": "2026-07-18T00:00:00Z",
            "source": "docs/plan.md",
            "frozen_before_execution": True,
        },
        "frozen_hypotheses": [{"hypothesis_id": "h1", "statement": "s", "frozen": True}],
        "available_models": [
            {"model_id": m, "version": "v", "artifact_hash": "sha256:" + "1" * 64} for m in models
        ],
        "exclusions": [{"subject": "uma-family", "disposition": "excluded", "rationale": "r"}],
        "target_premises": [{"claim_id": claim_id, "premise_id": "p1"}],
        "acceptance_test": {
            "metric": "barrier_mae",
            "operator": "lte",
            "threshold": 40,
            "unit": "meV",
        },
        "evidence_requirements": [
            {
                "requirement_id": "e1",
                "artifact_type": "neb-path-set",
                "description": "d",
                "minimum_count": 2,
            }
        ],
        "execution": {
            "lane": "round4.available-models",
            "model_selection": "available_models",
            "excluded_models_block_execution": False,
            "candidate_panel": {"path": panel_path, "sha256": panel_sha},
        },
        "kill_conditions": [
            {
                "condition_id": "k1",
                "metric": "leak",
                "operator": "gt",
                "threshold": 0,
                "action": "kill",
            }
        ],
        "demotion_conditions": [],
    }
    doc["content_hash"] = canonical_hash(doc, "content_hash")
    return doc


def bundle_doc(refs: list[dict[str, Any]], status: str = "confirmatory") -> dict[str, Any]:
    doc: dict[str, Any] = {
        "claim_predicate": "barrier_mae_mev<=40",
        "epistemic_status": status,
        "scope": {
            "structures": ["mp-1"],
            "chemistries": ["Li-O"],
            "properties": ["migration_barrier", "made_up_property"],
            "conditions": {"n": 2},
        },
        "evidence_refs": refs,
        "provenance": {
            "agent": "a",
            "human": "h",
            "timestamp": "2026-07-18T00:00:00Z",
            "preregistration_id": "p",
        },
        "supersedes": [],
        "measurements": [{"metric": "barrier_mae", "value": 1.0, "unit": "meV", "sample_count": 2}],
    }
    doc["bundle_id"] = canonical_hash(doc, "bundle_id")
    return doc


LEAN_CORE = """\
/-! Module doc mentioning theorem fake_in_doc and sorry. -/
namespace Demo.Core

/-- Docstring: lemma not_real : True := by sorry -/
theorem alpha : True := by trivial

@[simp] protected lemma beta : 1 = 1 := rfl

-- theorem commented_out : True := by sorry
def quoted : String := "sorry inside a string"

section Inner
noncomputable def gamma : Nat := 3
end Inner

namespace Sub
structure Shape where
  n : Nat
inductive Colour where
  | red
instance : Inhabited Shape := ⟨⟨0⟩⟩
instance namedInst : Inhabited Colour := ⟨.red⟩
end Sub

theorem Sub.delta : True := trivial
theorem _root_.topLevel : True := trivial
abbrev Alias := Nat
class Klass (α : Type) where
  op : α

end Demo.Core
"""

LEAN_SORRY = """\
namespace Demo.Holes
theorem filled : True := trivial
theorem holey : True := by
  sorry
end Demo.Holes
"""

LEAN_STRAY = """\
theorem clean : True := trivial
example : True := sorry
"""


def lean_inventory(spec: Path) -> dict[str, Any]:
    """theorem-count.json as lean-spec/scripts/generate-lean-count.mjs would write it."""
    tree = [
        p
        for p in (spec / "OpenDistillationFactory").rglob("*.lean")
        if not {"packages", ".lake"} & set(p.relative_to(spec).parts)
    ]
    files = sorted(
        [spec / "OpenDistillationFactory.lean", *tree], key=lambda p: p.relative_to(spec).as_posix()
    )
    digest = hashlib.sha256()
    for f in files:
        digest.update(f.relative_to(spec).as_posix().encode() + b"\0" + f.read_bytes() + b"\0")
    return {
        "count": 7,  # alpha, beta, Sub.delta, topLevel, filled, holey + root file's rootThm
        "modules": len(files),
        "zero_sorry": True,
        "counted_at": "2026-11-12",
        "source_sha256": digest.hexdigest(),
    }


def build_tree(root: Path, *, tamper_claim: bool = False, drift: bool = False) -> dict[str, Any]:
    """A miniature Rhizo tree covering every family the adapter reads."""
    for marker in ("registry/claims", "campaigns/v1", "data/candidates"):
        (root / marker).mkdir(parents=True, exist_ok=True)

    # Locked panels.
    panel = write_json(
        root,
        "data/candidates/z9_panel.lock.json",
        {
            "schema": "lupine.z9.panel.v1",
            "panel_id": "z9-panel-v1",
            "paths": [{"path_id": "a"}, {"path_id": "b"}],
            "reference_provenance": {"dataset": "LiTraj nebDFT2k", "doi": "10.0/x"},
            "measurement": {"metric": "barrier_mae", "unit": "meV"},
        },
    )
    pin(panel)
    split = write_json(
        root,
        "data/candidates/z9_splits.lock.json",
        {"panel_id": "z9-panel-v1", "splits": {"a": [1, 2], "b": [3]}},
    )
    pin(split, tamper=True)
    selection = write_json(
        root,
        "data/candidates/r9_selection.lock.json",
        {
            "schema": "lupine.r9.selection.v1",
            "campaign_id": "correction.round-9.v1",
            "class_quotas": {"ionics-rocksalt": 3, "perovskites": 2},
            "unit_definition": {"observables": ["a0", "c44", "mystery_observable"]},
            "materialized_panel_contract": {"required_path": "data/candidates/r9_panel.lock.json"},
            "theory_binding": {
                "repository": "lupine-meta",
                "optimal_bias": {
                    "path": "theory-artifacts/OptimalBias.lean",
                    "required_theorems": ["alpha", "omega"],
                },
            },
        },
    )
    write_json(
        root,
        "data/candidates/r4_targets.lock.json",
        {
            "classes": [
                {
                    "id": "ionics-rocksalt",
                    "structure_type": "rocksalt",
                    "candidates": [{"formula": "NaBr"}, {"formula": "RbI"}],
                },
                {
                    "id": "perovskites",
                    "structure_type": "perovskite",
                    "candidates": [{"formula": "KCaF3"}],
                },
            ],
            "intended_properties": ["a0", "b0"],
        },
    )

    # Evidence bundles: one clean, one whose artifact drifts after minting.
    artifact = write_text(root, "data/candidates/z9/result.json", '{"mae": 1.0}\n')
    manifest_rel = "campaigns/v1/z9.campaign-manifest.v1.json"
    claim = claim_doc("discovery.z9.thing.v1")
    mdoc = manifest_doc(
        "discovery.round-9.z9.v1",
        "data/candidates/z9_panel.lock.json",
        file_hash(panel),
        claim["claim_id"],
    )
    mpath = write_json(root, manifest_rel, mdoc)
    good = bundle_doc(
        [
            {
                "campaign": mdoc["campaign_id"],
                "campaign_manifest": manifest_rel,
                "campaign_manifest_hash": file_hash(mpath),
                "run_id": "r1",
                "artifact": "data/candidates/z9/result.json",
                "artifact_hash": file_hash(artifact),
                "thresholds_version": "v1",
            }
        ]
    )
    recorded = "sha256:" + "f" * 64 if drift else file_hash(artifact)
    second = bundle_doc(
        [
            {
                "campaign": mdoc["campaign_id"],
                "campaign_manifest": manifest_rel,
                "campaign_manifest_hash": file_hash(mpath),
                "run_id": "r2",
                "artifact": "data/candidates/z9/result.json",
                "artifact_hash": recorded,
                "thresholds_version": "v1",
            }
        ],
        status="negative",
    )
    orphan = bundle_doc(
        [
            {
                "campaign": "x",
                "campaign_manifest": "data/missing.json",
                "campaign_manifest_hash": "sha256:" + "2" * 64,
            }
        ],
        status="descriptive",
    )
    write_json(
        root, "evidence/v1/schema.json", {"$schema": "https://json-schema.org/draft/2020-12/schema"}
    )
    write_json(root, "evidence/v1/examples/good.json", good)
    write_json(root, "evidence/v1/examples/second.json", second)
    write_json(root, "evidence/v1/examples/orphan.json", orphan)

    # Claims (one references both bundles) and the generated assumptions.
    claim = claim_doc(
        "discovery.z9.thing.v1",
        outcome="contradicted",
        bundles=[good["bundle_id"], second["bundle_id"]],
    )
    if tamper_claim:
        claim["statement"] = "edited after hashing"
    write_json(root, "registry/claims/discovery.z9.thing.v1.json", claim)
    pending = claim_doc("discovery.z8.pending.v1")
    write_json(root, "registry/claims/discovery.z8.pending.v1.json", pending)
    write_json(
        root,
        "registry/assumptions.v1.json",
        {
            "version": 1,
            "assumptions": [
                {
                    "claim_id": claim["claim_id"],
                    "claim_content_hash": claim["content_hash"],
                    "status": "withdrawn",
                    "disposition": "refuted",
                },
                {
                    "claim_id": "discovery.z8.pending.v1",
                    "claim_content_hash": "sha256:" + "0" * 64,
                    "status": "unsupported",
                    "disposition": "unsupported",
                },
            ],
        },
    )

    # Manifests: one registered, one unregistered with an unknown model and a missing claim.
    other = manifest_doc(
        "correction.round-9.v1",
        "data/candidates/r9_selection.lock.json",
        file_hash(selection),
        "correction.missing-claim.v1",
        models=("chgnet", "mystery-net"),
    )
    write_json(root, "campaigns/v1/r9.campaign-manifest.v1.json", other)
    broken = manifest_doc(
        "discovery.round-9.broken.v1",
        "data/candidates/absent.lock.json",
        "sha256:" + "3" * 64,
        claim["claim_id"],
    )
    broken["lane"] = "edited after hashing"
    write_json(root, "campaigns/v1/broken.campaign-manifest.v1.json", broken)
    write_json(root, "registry/campaigns.v1.json", {"version": 1, "campaigns": [mdoc]})

    # Literature hypotheses.
    write_json(
        root,
        "examples/literature-hypotheses/sample-hyp.json",
        {
            "source": {
                "arxiv_id": None,
                "openalex_id": None,
                "ss_id": None,
                "doi": "10.1/abc",
                "url": "https://doi.org/10.1/abc",
                "asOf": "2026-07-20",
            },
            "claim_text": "Text.",
            "bindings": {
                "errorTypes": ["T2"],
                "materialClasses": ["MC4"],
                "chains": ["C1"],
                "acceptanceTests": ["Z1"],
            },
            "epistemicMarker": "OBS",
            "readiness": "M (pending)",
            "confidence": "High",
            "proposedExperiment": {
                "metric": "barrier_mae",
                "predicate": "barrier_mae_mev<=40",
                "panel_ref": "data/candidates/z9_panel.lock.json",
                "estimated_cells": 30,
                "estimated_gpu_hours": 6,
            },
            "status": "proposed",
        },
    )
    write_json(
        root,
        "examples/literature-hypotheses/bad-hyp.json",
        {
            "source": {"doi": None},
            "proposedExperiment": {
                "panel_ref": "data/candidates/nope.lock.json",
                "estimated_cells": 3,
            },
        },
    )

    # Lean sources (the counted tree, an evidence library and a vendored package).
    spec = root / "lean-spec"
    write_text(spec, "OpenDistillationFactory.lean", "theorem rootThm : True := trivial\n")
    write_text(spec, "OpenDistillationFactory/Core.lean", LEAN_CORE)
    write_text(spec, "OpenDistillationFactory/Holes.lean", LEAN_SORRY)
    write_text(spec, "LupineEvidence/Stray.lean", LEAN_STRAY)
    write_text(
        spec, ".lake/packages/mathlib/Vendored.lean", "theorem vendored_thm : True := trivial\n"
    )
    write_text(
        spec,
        "OpenDistillationFactory/packages/Pkg.lean",
        "theorem packaged_thm : True := trivial\n",
    )
    write_text(
        spec,
        "OpenDistillationFactory/UniversalCorrection/Empirical/Registry.lean",
        "def theoremInventory : List TheoremInventoryEntry := [\n"
        '  { moduleName := "OpenDistillationFactory.Core", declarationName := "alpha", declarationKind := .theorem, epistemicGrade := .pureMathematical, contractId := none },\n'
        '  { moduleName := "OpenDistillationFactory.Core", declarationName := "ghost", declarationKind := .theorem, epistemicGrade := .pureMathematical, contractId := none }\n'
        "]\n",
    )
    inventory = lean_inventory(spec)
    write_json(root, "lean-spec/theorem-count.json", inventory)
    return {
        "good": good,
        "second": second,
        "orphan": orphan,
        "claim": claim,
        "manifest": mdoc,
        "inventory": inventory,
    }


def scan_tree(root: Path) -> ScanResult:
    return reg.scan(SourceSet(rhizo=root))


def by_id(result: ScanResult) -> dict[str, Resource]:
    return {r.id: r for r in result.resources}


@pytest.fixture()
def tree(tmp_path: Path) -> tuple[Path, dict[str, Any], ScanResult]:
    docs = build_tree(tmp_path, drift=True)
    return tmp_path, docs, scan_tree(tmp_path)


# ---------------------------------------------------------------------------
# Unit tests
# ---------------------------------------------------------------------------


def test_no_rhizo_root_is_an_error_not_a_crash() -> None:
    result = reg.scan(SourceSet(rhizo=None))
    assert result.resources == []
    assert result.errors and "no Rhizo root" in result.errors[0]


def test_claims_facets_and_assumption_join(tree: tuple[Path, dict[str, Any], ScanResult]) -> None:
    _, docs, result = tree
    res = by_id(result)
    claim = res["claim:registry:discovery.z9.thing.v1"]
    assert claim.kind == "claim" and claim.certified
    assert claim.path == "registry/claims/discovery.z9.thing.v1.json"
    assert claim.facets["outcome"] == "contradicted"
    assert claim.facets["status"] == "withdrawn" and claim.facets["disposition"] == "refuted"
    assert claim.facets["premises"] == ["p1"]
    assert claim.facets["bundles"] == sorted(
        [docs["good"]["bundle_id"], docs["second"]["bundle_id"]]
    )
    assert claim.facets["campaigns"] == ["discovery.round-9.broken.v1", "discovery.round-9.z9.v1"]
    assert claim.lineage["assumptions"] == "match"
    assert claim.lineage["drifted_bundles"] == [docs["second"]["bundle_id"]]
    pending = res["claim:registry:discovery.z8.pending.v1"]
    assert pending.facets["outcome"] == "pending"
    assert pending.lineage["assumptions"] == "stale"


def test_claim_content_hash_mismatch_is_uncertified(tmp_path: Path) -> None:
    build_tree(tmp_path, tamper_claim=True)
    claim = by_id(scan_tree(tmp_path))["claim:registry:discovery.z9.thing.v1"]
    assert not claim.certified
    assert claim.certification == "content_hash mismatch"


def test_manifests_registered_models_and_pins(
    tree: tuple[Path, dict[str, Any], ScanResult],
) -> None:
    _, _, result = tree
    res = by_id(result)
    m = res["manifest:registry:discovery.round-9.z9.v1"]
    assert m.certified and m.facets["registered"] == "true"
    assert m.facets["models"] == ["chgnet", "mace-mp-small"]
    assert m.facets["panel"] == "data/candidates/z9_panel.lock.json"
    assert m.facets["panel_status"] == "match"
    assert m.lineage["candidate_panel"]["sidecar"] == "match"
    assert m.facets["target_claims"] == ["discovery.z9.thing.v1"]
    assert m.facets["acceptance_metric"] == "barrier_mae" and m.facets["property"] == "E_mig"
    assert m.facets["class"] == ["li-ion-conductors"]  # from the pinned panel

    r9 = res["manifest:registry:correction.round-9.v1"]
    assert r9.certified and r9.facets["registered"] == "false"
    assert r9.facets["missing_target_claims"] == ["correction.missing-claim.v1"]
    assert r9.facets["models"] == ["chgnet"]
    assert "campaigns/v1/r9.campaign-manifest.v1.json:mystery-net" in result.unmapped

    broken = res["manifest:registry:discovery.round-9.broken.v1"]
    assert not broken.certified and broken.certification == "content_hash mismatch"
    assert broken.facets["panel_status"] == "missing"


def test_panels_sidecars_counts_and_classes(tree: tuple[Path, dict[str, Any], ScanResult]) -> None:
    _, _, result = tree
    res = by_id(result)
    z9 = res["panel:registry:data/candidates/z9_panel.lock.json"]
    assert z9.certified and z9.certification == "sha256 sidecar matches"
    assert z9.count == 2
    assert z9.facets["panel_id"] == "z9-panel-v1"
    assert z9.facets["class"] == ["li-ion-conductors"]
    assert z9.facets["manifests"] == ["discovery.round-9.z9.v1"]
    assert z9.facets["property"] == ["E_mig"]

    split = res["panel:registry:data/candidates/z9_splits.lock.json"]
    assert not split.certified and split.certification == "sidecar mismatch"
    assert split.count == 3
    assert split.facets["class"] == ["li-ion-conductors"]  # inherited through panel_id

    sel = res["panel:registry:data/candidates/r9_selection.lock.json"]
    assert not sel.certified and sel.certification == "no sha256 sidecar"
    assert sel.count is None
    assert sel.facets["class"] == ["ionics-rocksalt", "perovskites"]
    assert sel.facets["missing_required"] == ["data/candidates/r9_panel.lock.json"]
    assert sel.facets["required_theorems"] == ["alpha", "omega"]
    assert sel.facets["missing_theorems"] == ["omega"]
    assert sel.facets["theory_binding"] == ["lupine-meta:theory-artifacts/OptimalBias.lean"]
    assert sel.facets["property"] == ["C44", "a0"]
    assert "data/candidates/r9_selection.lock.json:mystery_observable" in result.unmapped

    r4 = res["panel:registry:data/candidates/r4_targets.lock.json"]
    assert r4.count == 3
    assert r4.facets["material"] == ["KCaF3", "NaBr", "RbI"]
    assert r4.facets["property"] == ["B0", "a0"]


def test_formal_declarations_namespaces_and_sorry(
    tree: tuple[Path, dict[str, Any], ScanResult],
) -> None:
    _, _, result = tree
    formal = [r for r in result.resources if r.kind == "formal" and "declaration" in r.facets]
    names = {n for r in formal for n in r.facet_values("declaration")}
    expected = {
        "alpha",
        "Demo.Core.alpha",
        "beta",
        "Demo.Core.beta",
        "quoted",
        "gamma",
        "Demo.Core.gamma",
        "Demo.Core.Sub.Shape",
        "Demo.Core.Sub.Colour",
        "Demo.Core.Sub.namedInst",
        "Sub.delta",
        "Demo.Core.Sub.delta",
        "topLevel",
        "Demo.Core.Alias",
        "Demo.Core.Klass",
        "Demo.Holes.filled",
        "Demo.Holes.holey",
        "rootThm",
        "clean",
    }
    assert expected <= names
    for absent in (
        "fake_in_doc",
        "not_real",
        "commented_out",
        "vendored_thm",
        "packaged_thm",
        "Inner",
    ):
        assert absent not in names
    assert not any(n.startswith("_root_") for n in names)
    kinds = {r.facets["decl_kind"] for r in formal}
    assert {
        "theorem",
        "lemma",
        "def",
        "structure",
        "inductive",
        "instance",
        "abbrev",
        "class",
    } <= kinds
    certified = {r.facet_values("declaration")[-1]: (r.certified, r.certification) for r in formal}
    assert certified["holey"] == (False, "contains sorry")
    # filled may not use holey, but without a dependency analysis a sibling
    # of a sorry'd declaration is held (fail-closed).
    assert certified["filled"] == (False, "file contains sorry or admit")
    assert certified["alpha"][0] is True  # sorry in comments and strings does not count
    assert certified["clean"] == (False, "file contains sorry or admit")  # an example elsewhere in the file
    alpha = next(r for r in formal if "Demo.Core.alpha" in r.facet_values("declaration"))
    assert alpha.facets["epistemic_grade"] == "pureMathematical"
    assert alpha.facets["module"] == "lean-spec/OpenDistillationFactory/Core.lean"
    assert alpha.facets["lean_module"] == "OpenDistillationFactory.Core"
    assert alpha.lineage["line"] == 5


def test_lean_inventory_recount_and_grade_inventory(tmp_path: Path) -> None:
    docs = build_tree(tmp_path)
    res = by_id(scan_tree(tmp_path))
    inv = res["formal:registry:inventory"]
    # The fixture's counted tree has 7 theorem/lemma declarations, but one has a
    # sorry, so the recount refuses certification even though the counts agree.
    assert inv.count == 7
    assert inv.lineage["recount"]["count"] == 7
    assert inv.lineage["recount"]["source_sha256"] == docs["inventory"]["source_sha256"]
    assert not inv.certified and "active sorry" in inv.certification

    grades = res["formal:registry:grade-inventory"]
    assert not grades.certified
    assert grades.lineage["unresolved"] == ["OpenDistillationFactory.Core.ghost"]
    result = scan_tree(tmp_path)
    assert any(
        u.endswith("Registry.lean:OpenDistillationFactory.Core.ghost") for u in result.unmapped
    )


def test_lean_inventory_certifies_clean_and_detects_stale(tmp_path: Path) -> None:
    build_tree(tmp_path)
    spec = tmp_path / "lean-spec"
    (spec / "OpenDistillationFactory/Holes.lean").write_text(
        "namespace Demo.Holes\ntheorem filled : True := trivial\nend Demo.Holes\n", encoding="utf-8"
    )
    inventory = lean_inventory(spec)
    inventory["count"] = 6
    write_json(tmp_path, "lean-spec/theorem-count.json", inventory)
    inv = by_id(scan_tree(tmp_path))["formal:registry:inventory"]
    assert inv.certified, inv.certification

    (spec / "OpenDistillationFactory/Extra.lean").write_text(
        "theorem extra : True := trivial\n", encoding="utf-8"
    )
    stale = by_id(scan_tree(tmp_path))["formal:registry:inventory"]
    assert not stale.certified
    assert "recount gives 7" in stale.certification and "source_sha256" in stale.certification


def test_strip_lean_trivia_matches_count_script_probe() -> None:
    probe = (
        "\ntheorem plain : True := by trivial\n@[simp] theorem attributed : True := by trivial\n"
        "private theorem hidden : True := by trivial\n  protected lemma indented : True := by trivial\n"
        "-- theorem commented : True := by sorry\n/- lemma blocked : True := by sorry -/\n"
        'def quoted := "sorry"\ndef interpolated := s!"{(sorry : Nat)}"\n'
    )
    code, ok = reg.strip_lean_trivia(probe)
    assert ok and len(code) == len(probe)
    assert len(reg.COUNT_DECL_RE.findall(code)) == 4
    assert len(reg.COUNT_SORRY_RE.findall(code)) == 1
    _, ok = reg.strip_lean_trivia("/- never closed")
    assert not ok


def test_hypotheses(tree: tuple[Path, dict[str, Any], ScanResult]) -> None:
    _, _, result = tree
    res = by_id(result)
    hyp = res["hypothesis:registry:sample-hyp"]
    assert hyp.certified
    assert hyp.count == 30 and hyp.note == "estimated_gpu_hours=6"
    assert hyp.facets["readiness"] == "M"
    assert hyp.facets["chains"] == ["C1"] and hyp.facets["acceptance_tests"] == ["Z1"]
    assert hyp.facets["material_classes"] == ["MC4"] and hyp.facets["error_types"] == ["T2"]
    assert hyp.facets["predicate"] == "barrier_mae_mev<=40"
    assert hyp.facets["source"] == "10.1/abc"
    assert hyp.facets["class"] == ["li-ion-conductors"]
    bad = res["hypothesis:registry:bad-hyp"]
    assert not bad.certified
    assert "missing field(s)" in bad.certification
    assert "no source identifier" in bad.certification
    assert "panel_ref missing: data/candidates/nope.lock.json" in bad.certification


def test_evidence_bundles_and_drift(tree: tuple[Path, dict[str, Any], ScanResult]) -> None:
    _, docs, result = tree
    artifacts = {r.facets["bundle_id"]: r for r in result.resources if r.kind == "artifact"}
    assert len(artifacts) == 3  # schema.json is not a bundle
    good = artifacts[docs["good"]["bundle_id"]]
    assert good.certified and good.facets["orphan"] == "false"
    assert good.facets["claims"] == ["discovery.z9.thing.v1"]
    assert good.facets["property"] == ["E_mig"]
    assert good.facets["measurement_metrics"] == ["barrier_mae"]
    second = artifacts[docs["second"]["bundle_id"]]
    assert not second.certified
    assert second.certification == "evidence ref hash drift: data/candidates/z9/result.json"
    orphan = artifacts[docs["orphan"]["bundle_id"]]
    assert orphan.facets["orphan"] == "true" and not orphan.certified
    assert "evidence ref file missing: data/missing.json" in orphan.certification
    assert any(u.endswith(":made_up_property") for u in result.unmapped)


def test_bad_files_are_recorded_not_raised(tmp_path: Path) -> None:
    build_tree(tmp_path)
    write_text(tmp_path, "registry/claims/broken.json", "{not json")
    write_text(tmp_path, "data/candidates/broken.lock.json", "[1, 2")
    write_text(
        tmp_path,
        "lean-spec/LupineEvidence/Open.lean",
        "/- unterminated\ntheorem x : True := trivial\n",
    )
    result = scan_tree(tmp_path)
    assert any(e.startswith("registry/claims/broken.json") for e in result.errors)
    assert any(e.startswith("data/candidates/broken.lock.json") for e in result.errors)
    assert any("Open.lean: unterminated" in e for e in result.errors)
    assert "claim:registry:discovery.z9.thing.v1" in by_id(result)


def test_scan_is_deterministic_and_paths_relative(tmp_path: Path) -> None:
    build_tree(tmp_path)
    first = [r.to_dict() for r in scan_tree(tmp_path).resources]
    second = [r.to_dict() for r in scan_tree(tmp_path).resources]
    assert json.dumps(first, sort_keys=True) == json.dumps(second, sort_keys=True)
    text = json.dumps(first)
    assert str(tmp_path) not in text
    assert len({r["id"] for r in first}) == len(first)


def test_core_resolvers_accept_registry_resources(tmp_path: Path) -> None:
    build_tree(tmp_path)
    sources = SourceSet(rhizo=tmp_path)
    catalog = build_catalog(sources, modules=("registry",))
    assert catalog.adapter_report["registry"]["errors"] == []
    ctx = Context(catalog=catalog, sources=sources, policy={})

    def run(kind: str, spec: dict[str, Any]) -> str:
        return resolve(Requirement(id="r", kind=kind, spec=spec), ctx).status

    assert run("formal", {"declaration": "Demo.Core.alpha"}) == MET
    assert run("formal", {"declarations": ["alpha", "OptimalBias"]}) == UNMET
    assert run("claim", {"claim_id": "discovery.z8.pending.v1", "outcome_in": ["pending"]}) == MET
    assert run("claim", {"claim_id": "correction.missing-claim.v1"}) == UNMET
    assert run("manifest", {"campaign_id": "discovery.round-9.z9.v1", "registered": True}) == MET
    assert run("manifest", {"campaign_id": "correction.round-9.v1", "registered": True}) == UNMET
    assert run("manifest", {"campaign_id": "discovery.round-9.broken.v1"}) == UNCERTIFIED


# ---------------------------------------------------------------------------
# Real data (skipped unless LUPINE_RHIZO_ROOT is set)
# ---------------------------------------------------------------------------

real = pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")


@pytest.fixture(scope="module")
def real_scan() -> tuple[Path, ScanResult]:
    assert RHIZO_ENV
    root = Path(RHIZO_ENV)
    return root, reg.scan(SourceSet(rhizo=root))


@real
def test_real_registry_resources(real_scan: tuple[Path, ScanResult]) -> None:
    root, result = real_scan
    assert result.errors == []
    res = by_id(result)

    z2 = res["claim:registry:discovery.z2.magnetic-anisotropy.v1"]
    assert z2.certified and z2.facets["outcome"] == "pending"
    assert z2.facets["status"] == "unsupported"

    manifest = res["manifest:registry:discovery.round-4.z2-magnetic-anisotropy.v1"]
    assert manifest.certified and manifest.facets["registered"] == "true"
    assert manifest.facets["panel"] == "data/candidates/z2_soc_tc_panel.lock.json"
    assert manifest.facets["panel_status"] == "match"

    panel = res["panel:registry:data/candidates/z2_soc_tc_panel.lock.json"]
    assert panel.certified and panel.certification == "sha256 sidecar matches"
    assert panel.count == len(
        json.loads((root / "data/candidates/z2_soc_tc_panel.lock.json").read_text())["materials"]
    )

    catalog = build_catalog(SourceSet(rhizo=root), modules=("registry",))
    hits = catalog.query("formal", declaration="barrier_shift_invariant")
    assert hits and all(
        h.path == "lean-spec/OpenDistillationFactory/HonestErrors/CorrectionBoundary.lean"
        for h in hits
    )
    assert catalog.query("formal", declaration="OptimalBias") == []

    recorded = json.loads((root / "lean-spec/theorem-count.json").read_text())
    inventory = res["formal:registry:inventory"]
    assert inventory.count == recorded["count"]
    assert inventory.lineage["recount"]["count"] == recorded["count"]


@real
def test_real_content_hashes_and_evidence_drift(real_scan: tuple[Path, ScanResult]) -> None:
    root, result = real_scan
    for kind, folder, drop, key in (
        ("claim", "registry/claims", "content_hash", "claim_id"),
        ("manifest", "campaigns/v1", "content_hash", "campaign_id"),
    ):
        for path in sorted((root / folder).glob("*.json")):
            doc = json.loads(path.read_text(encoding="utf-8"))
            expected = canonical_hash(doc, drop) == doc[drop]
            resource = by_id(result)[f"{kind}:registry:{doc[key]}"]
            assert resource.certified is expected, path.name
    # Independent recomputation of evidence-ref drift against the adapter.
    drifted: set[str] = set()
    for path in sorted((root / "evidence/v1").rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        if "bundle_id" not in doc:
            continue
        for ref in doc.get("evidence_refs", []):
            for f, h in (
                ("artifact", "artifact_hash"),
                ("campaign_manifest", "campaign_manifest_hash"),
            ):
                target = root / str(ref.get(f))
                if ref.get(h) and (not target.is_file() or file_hash(target) != ref[h]):
                    drifted.add(doc["bundle_id"])
    flagged = {
        r.facets["bundle_id"] for r in result.resources if r.kind == "artifact" and not r.certified
    }
    assert flagged == drifted
    for r in result.resources:
        if r.kind == "artifact" and not r.certified:
            assert "evidence ref hash drift" in r.certification or "missing" in r.certification
