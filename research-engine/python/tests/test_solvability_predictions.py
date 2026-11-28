"""Tests for the solvability prediction adapter (predictions, bound cells, measurement rows).

Unit tests build a miniature Rhizo tree under ``tmp_path``. The real-data
tests run only when ``LUPINE_RHIZO_ROOT`` names a lupine-rhizo checkout.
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

from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.catalog import predictions as adapter  # noqa: E402
from tools.solvability.model import MET, Requirement  # noqa: E402
from tools.solvability.resolve import Context, resolve_data  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

RHIZO = os.environ.get("LUPINE_RHIZO_ROOT")
real_data = pytest.mark.skipif(not RHIZO, reason="LUPINE_RHIZO_ROOT not set")


# ---------------------------------------------------------------------------
# fixture helpers
# ---------------------------------------------------------------------------


def _write(root: Path, rel: str, doc: Any) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(doc, str):
        path.write_text(doc, encoding="utf-8")
    else:
        path.write_text(json.dumps(doc, indent=1, sort_keys=True), encoding="utf-8")
    return path


def _sha(path: Path) -> str:
    return "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()


def _statics(
    material: str = "Cu", structure: str = "fcc", model: str = "chgnet", a0: Any = 3.61
) -> dict[str, Any]:
    return {
        "schema": "lupine.statics_run.v1",
        "material": material,
        "structure_type": structure,
        "model_id": model,
        "calculator_version": "test 0.0",
        "results": {
            "lattice": {
                "values": {"a0_angstrom": a0, "cohesive_energy_ev_per_atom": 3.4},
                "units": {"a0_angstrom": "Angstrom", "cohesive_energy_ev_per_atom": "eV/atom"},
            },
            "eos": {"values": {"b0_gpa": 150.0, "b0_prime": 4.4}, "units": {"b0_gpa": "GPa"}},
            "vacancy": {"values": {"vacancy_formation_ev": 0.7}, "units": {}},
            "surfaces": [
                {"unit": "J/m^2", "values": {"miller": "100", "gamma_j_per_m2": 1.0}},
                {"unit": "J/m^2", "values": {"miller": "111", "gamma_j_per_m2": 0.8}},
            ],
            "sfe": {"values": {"sfe_mj_per_m2": 40.0}, "units": {}},
            "phonons": {"values": {"omega": 1.0}},
        },
    }


def _scan(root: Path):
    return adapter.scan(SourceSet(rhizo=root))


def _by_id(result) -> dict[str, Any]:
    return {r.id: r for r in result.resources}


# ---------------------------------------------------------------------------
# unit tests
# ---------------------------------------------------------------------------


def test_no_rhizo_root_is_an_error_not_a_crash() -> None:
    result = adapter.scan(SourceSet(rhizo=None))
    assert result.resources == []
    assert result.errors and "no Rhizo root" in result.errors[0]


def test_empty_tree_reports_missing_files_without_raising(tmp_path: Path) -> None:
    result = _scan(tmp_path)
    assert result.resources == []
    assert any("missing prediction" in e for e in result.errors)
    assert not any("Error:" in e for e in result.errors), result.errors


def test_statics_run_maps_each_sub_quantity(tmp_path: Path) -> None:
    _write(tmp_path, "data/y_matrix_runs/Cu_fcc_chgnet.json", _statics())
    result = _scan(tmp_path)
    got = {r.facets["property"]: r for r in result.resources if r.facets.get("family") == "y_matrix_runs"}
    assert sorted(got) == ["B0", "B0_prime", "E_coh", "E_vac", "SFE", "a0", "gamma_100", "gamma_111"]
    a0 = got["a0"]
    assert a0.id == "prediction:predictions:y_matrix_runs/Cu_fcc_chgnet/a0"
    assert a0.kind == "prediction" and a0.certified
    assert a0.facets["material"] == "Cu" and a0.facets["structure"] == "fcc"
    assert a0.facets["model"] == "chgnet" and a0.facets["class"] == "metals-fcc"
    assert a0.path == "data/y_matrix_runs/Cu_fcc_chgnet.json"
    assert a0.lineage["sha256"].startswith("sha256:") and a0.lineage["sidecar"] == "absent"
    assert "data/y_matrix_runs/Cu_fcc_chgnet.json:results.phonons" in result.unmapped
    assert "data/y_matrix_runs/Cu_fcc_chgnet.json" in result.scanned


def test_statics_null_value_is_uncertified(tmp_path: Path) -> None:
    _write(tmp_path, "data/y_matrix_runs/Ni_fcc_chgnet.json", _statics("Ni", a0=None))
    res = _by_id(_scan(tmp_path))["prediction:predictions:y_matrix_runs/Ni_fcc_chgnet/a0"]
    assert not res.certified and "null" in res.certification


def test_statics_file_name_mismatch_is_an_error(tmp_path: Path) -> None:
    _write(tmp_path, "data/y_matrix_runs/Cu_fcc_chgnet.json", _statics("Ag"))
    result = _scan(tmp_path)
    assert not [r for r in result.resources if r.facets.get("family") == "y_matrix_runs"]
    assert any("file name does not match" in e for e in result.errors)


def test_unknown_model_is_unmapped_not_guessed(tmp_path: Path) -> None:
    _write(tmp_path, "data/y_matrix_runs/Cu_fcc_mystery.json", _statics(model="mystery"))
    result = _scan(tmp_path)
    assert not [r for r in result.resources if r.facets.get("family") == "y_matrix_runs"]
    assert "data/y_matrix_runs/Cu_fcc_mystery.json:model:mystery" in result.unmapped


def test_mock_backend_output_is_uncertified(tmp_path: Path) -> None:
    doc = _statics()
    doc["engine_version"] = "mock-0"
    _write(tmp_path, "data/y_matrix_runs/Cu_fcc_chgnet.json", doc)
    res = _by_id(_scan(tmp_path))["prediction:predictions:y_matrix_runs/Cu_fcc_chgnet/a0"]
    assert not res.certified and "mock" in res.certification


def _evidence(material: str, model: str, props: list[dict[str, Any]]) -> dict[str, Any]:
    return {
        "schema": "lupine.mlip.calc_evidence.v1",
        "material": material,
        "source": {"model_id": model},
        "properties": props,
        "provenance": {"run_label": "test"},
    }


def test_bound_cell_needs_bound_status_and_an_accepted_method(tmp_path: Path) -> None:
    props = [
        {
            "name": "a0",
            "value": 3.61,
            "unit": "Angstrom",
            "reference_value": 3.63,
            "reference_source": "Paper A",
        },
        {
            "name": "B0",
            "value": 150.0,
            "unit": "GPa",
            "reference_value": 140.0,
            "reference_source": "Paper B",
        },
        {
            "name": "gamma_100",
            "value": 1.0,
            "unit": "J/m^2",
            "reference_value": 1.4,
            "reference_source": "Paper C",
        },
        {
            "name": "cohesive_energy",
            "value": 3.4,
            "unit": "eV/atom",
            "reference_value": None,
            "reference_source": None,
        },
    ]
    _write(tmp_path, "data/y_matrix_runs/bound/Cu_fcc_chgnet.evidence.json", _evidence("Cu", "chgnet", props))
    report = {
        "schema": "lupine.y_matrix_binding_report.v1",
        "files": [
            {
                "evidence": "Cu_fcc_chgnet.evidence.json",
                "structure": "fcc",
                "lean_status": "verified",
                "properties": [
                    {"name": "a0", "status": "bound", "method": "DFT-PBE", "family": "lattice_constants"},
                    {"name": "B0", "status": "bound", "method": "other", "family": "eos"},
                    {
                        "name": "gamma_100",
                        "status": "unbound",
                        "method": "DFT-PBE",
                        "family": "surface_energies",
                    },
                    {"name": "cohesive_energy", "status": "unbound", "method": None, "family": None},
                ],
            }
        ],
    }
    _write(tmp_path, "data/y_matrix_runs/bound/binding_report.json", report)
    got = {r.facets["property"]: r for r in _scan(tmp_path).resources if r.kind == "bound"}
    assert sorted(got) == ["B0", "a0", "gamma_100"]  # no reference -> no bound cell
    assert got["a0"].certified and got["a0"].facets["method"] == "DFT-PBE"
    assert got["a0"].facets["source"] == "Paper A" and got["a0"].lineage["lean"] == "verified"
    assert not got["B0"].certified and "other" in got["B0"].certification
    assert not got["gamma_100"].certified and "unbound" in got["gamma_100"].certification


def test_elastic_baseline_carries_born_facet(tmp_path: Path) -> None:
    summary = {
        "schema": "lupine.elastic_baseline_summary.v1",
        "models": ["chgnet", "mace-mp-small"],
        "cells": {
            "Fe_bcc_chgnet": {"properties": {"a0": 2.85, "c44": 90.0}, "born_passed": False},
            "Ni3Al_l12_mace-mp-small": {"properties": {"c11": 200.0}, "born_passed": True},
        },
    }
    _write(tmp_path, "data/y_matrix_runs/elastic_baseline/baseline_summary.json", summary)
    got = _by_id(_scan(tmp_path))
    fe = got["prediction:predictions:elastic_baseline/Fe_bcc_chgnet/C44"]
    assert fe.facets["born"] == "fail" and fe.facets["class"] == "metals-bcc" and fe.certified
    ni3al = got["prediction:predictions:elastic_baseline/Ni3Al_l12_mace-mp-small/C11"]
    assert ni3al.facets["material"] == "Ni3Al" and ni3al.facets["structure"] == "l12"
    assert ni3al.facets["born"] == "pass" and ni3al.facets["class"] == "intermetallics"


def test_class_corpus_bound_traces_reference_to_round1_targets(tmp_path: Path) -> None:
    targets = {
        "schema": "lupine.campaign_targets.v1",
        "candidates": [
            {
                "id": "hp-x",
                "formula": "CsPbI3",
                "references": {
                    "c44": {"value": 3.66, "kind": "DFT-PBE", "source": "Paper P"},
                    "a0": {"value": 6.29, "kind": "other", "source": "Paper Q"},
                },
            }
        ],
    }
    _write(tmp_path, "data/candidates/round1_targets.json", targets)
    src = "references block of data/candidates/round1/report.json (candidate hp-x)"
    props = [
        {"name": "C44", "value": -1.5, "unit": "GPa", "reference_value": 3.66, "reference_source": src},
        {"name": "a0", "value": 6.4, "unit": "Angstrom", "reference_value": 6.29, "reference_source": src},
        {"name": "C11", "value": 21.0, "unit": "GPa", "reference_value": 99.0, "reference_source": src},
    ]
    _write(
        tmp_path,
        "data/y_matrix_runs/class_corpus/perovskites/CsPbI3_perovskite_chgnet.evidence.json",
        _evidence("CsPbI3", "chgnet", props),
    )
    result = _scan(tmp_path)
    preds = {r.facets["property"]: r for r in result.resources if r.kind == "prediction"}
    bound = {r.facets["property"]: r for r in result.resources if r.kind == "bound"}
    assert preds["C44"].facets["class"] == "perovskites" and preds["C44"].certified
    assert bound["C44"].certified and bound["C44"].facets["method"] == "DFT-PBE"
    assert not bound["a0"].certified and "other" in bound["a0"].certification
    assert not bound["C11"].certified and "not traceable" in bound["C11"].certification


def test_measurement_rows_chain_and_manifest(tmp_path: Path) -> None:
    rows = [
        {
            "row_hash": "sha256:a",
            "previous_row_hash": None,
            "claim_id": "c.v1",
            "claim_predicate": "x<=1",
            "model_id": "chgnet",
            "epistemic_status": "negative",
            "acceptance_test": {"outcome": "fail"},
            "scope": {"properties": ["migration_barrier"]},
        },
        {
            "row_hash": "sha256:b",
            "previous_row_hash": "sha256:a",
            "claim_id": "c.v1",
            "claim_predicate": "x<=1",
            "model_id": "mace-mp-small",
            "epistemic_status": "negative",
            "acceptance_test": {"outcome": "fail"},
            "scope": {"properties": ["migration_barrier"]},
        },
    ]
    good = _write(
        tmp_path, "data/candidates/zz/measurements.jsonl", "\n".join(json.dumps(r) for r in rows) + "\n"
    )
    _write(
        tmp_path,
        "data/candidates/zz/artifact-manifest.json",
        {"files": [{"path": "data/candidates/zz/measurements.jsonl", "sha256": _sha(good)}]},
    )
    broken = [dict(rows[0]), dict(rows[1], previous_row_hash="sha256:zzz")]
    _write(tmp_path, "data/candidates/yy/measurements.jsonl", "\n".join(json.dumps(r) for r in broken) + "\n")
    _write(tmp_path, "data/candidates/xx/measurements.jsonl", json.dumps(rows[0]) + "\n{not json\n")
    _write(tmp_path, "data/candidates/ww/measurements.jsonl", json.dumps(rows[0]) + "\n")
    _write(
        tmp_path,
        "data/candidates/ww/artifact-manifest.json",
        {"artifacts": [{"path": "data/candidates/ww/measurements.jsonl", "sha256": "sha256:" + "0" * 64}]},
    )
    got = {r.facets["campaign"]: r for r in _scan(tmp_path).resources if r.kind == "measurement"}
    zz = got["zz"]
    assert zz.certified and zz.count == 2 and zz.lineage["manifest"] == "match"
    assert zz.facets["claim_id"] == ["c.v1"] and zz.facets["outcome"] == ["fail"]
    assert zz.facets["model"] == ["chgnet", "mace-mp-small"] and zz.facets["property"] == ["E_mig"]
    assert "negative x2" in zz.note
    assert not got["yy"].certified and "chain" in got["yy"].certification
    assert not got["xx"].certified and "unparseable" in got["xx"].certification
    assert not got["ww"].certified and "mismatch" in got["ww"].certification


def test_synthetic_a6_subset_is_uncertified(tmp_path: Path) -> None:
    cell = {
        "schema": "lupine.mlip.cell_result.v1",
        "mlip_id": "chgnet",
        "predictions": [{"material_id": "mp-1"}, {"material_id": "mp-2"}],
    }
    _write(tmp_path, "data/a6_bridge/synthetic_mptrj_subset/chgnet__synthetic.json", cell)
    _write(tmp_path, "data/a6_bridge/real/chgnet__baseline.json", cell)
    _write(
        tmp_path,
        "data/a6_bridge/manifest_synthetic.json",
        {
            "field": "forces",
            "description": "Synthetic subset with reference+noise predictions.",
            "models": {"chgnet": ["data/a6_bridge/synthetic_mptrj_subset/chgnet__synthetic.json"]},
        },
    )
    _write(
        tmp_path,
        "data/a6_bridge/manifest_real.json",
        {
            "field": "forces",
            "description": "Existing pilot set.",
            "models": {"chgnet": ["data/a6_bridge/real/chgnet__baseline.json"]},
        },
    )
    got = {
        r.facets["manifest"]: r for r in _scan(tmp_path).resources if r.facets.get("family") == "a6_bridge"
    }
    synthetic = got["data/a6_bridge/manifest_synthetic.json"]
    assert not synthetic.certified and "synthetic" in synthetic.certification.lower()
    real = got["data/a6_bridge/manifest_real.json"]
    assert real.certified and real.count == 2 and real.facets["material"] == ["mp-1", "mp-2"]
    assert real.facets["property"] == "forces"


def test_kimi_import_is_never_certified(tmp_path: Path) -> None:
    doc = {
        "elastic_constants": [
            {"element": "Cu", "model": "chgnet", "a_opt": 3.62, "C11": 560.4, "C12": 530.8, "C44": 51.9}
        ]
    }
    _write(tmp_path, "data/mlip_benchmarks/kimi_2026_06_07/cross_mlip_cloud_v7_results.json", doc)
    got = [r for r in _scan(tmp_path).resources if r.facets.get("family") == "kimi_cross_mlip_v7"]
    assert sorted(r.facets["property"] for r in got) == ["C11", "C12", "C44", "a0"]
    assert all(not r.certified and "implausible" in r.certification for r in got)


def test_z1_bound_needs_matching_hashes_and_lock_sidecar(tmp_path: Path) -> None:
    lock = _write(
        tmp_path,
        "data/candidates/z1_nebdft2k_barriers.lock.json",
        {
            "reference_provenance": {
                "theory": "DFT(PBE) climbing-image NEB",
                "doi": "10.0/test",
                "dataset": "T",
            }
        },
    )
    lock.with_name(lock.name + ".sha256").write_text(
        _sha(lock)[7:] + "  data/candidates/z1_nebdft2k_barriers.lock.json\n"
    )
    good = {
        "path_id": "p1",
        "chemical_system": "Li-O",
        "material_id": "mp-1",
        "status": "completed",
        "neb_converged": True,
        "endpoint_initial_converged": True,
        "endpoint_final_converged": True,
        "predicted_barrier_ev": 0.5,
        "reference_barrier_ev": 0.7,
    }
    failed = {
        "path_id": "p2",
        "chemical_system": "Li-S",
        "status": "failed",
        "predicted_barrier_ev": None,
        "reference_barrier_ev": 0.4,
    }
    cell = _write(
        tmp_path,
        "data/candidates/z1/raw/chgnet/cell_result.json",
        {"mlip_id": "chgnet", "predictions": [good, failed]},
    )
    _write(
        tmp_path,
        "data/candidates/z1/artifact-manifest.json",
        {
            "source_artifacts": [
                {"path": "data/candidates/z1/raw/chgnet/cell_result.json", "sha256": _sha(cell)}
            ]
        },
    )
    got = _by_id(_scan(tmp_path))
    pred = got["prediction:predictions:z1/chgnet/p1"]
    bound = got["bound:predictions:z1/chgnet/p1"]
    assert (
        pred.certified and pred.facets["class"] == "li-ion-conductors" and pred.facets["material"] == "Li-O"
    )
    assert bound.certified and bound.facets["method"] == "CI-NEB-PBE"
    assert "prediction:predictions:z1/chgnet/p2" not in got  # failed path: recorded without imputation


def test_z1_hash_mismatch_uncertifies(tmp_path: Path) -> None:
    _write(
        tmp_path,
        "data/candidates/z1_nebdft2k_barriers.lock.json",
        {"reference_provenance": {"theory": "DFT(PBE) climbing-image NEB", "doi": "10.0/test"}},
    )
    item = {
        "path_id": "p1",
        "chemical_system": "Li-O",
        "status": "completed",
        "neb_converged": True,
        "endpoint_initial_converged": True,
        "endpoint_final_converged": True,
        "predicted_barrier_ev": 0.5,
        "reference_barrier_ev": 0.7,
    }
    _write(
        tmp_path,
        "data/candidates/z1/raw/chgnet/cell_result.json",
        {"mlip_id": "chgnet", "predictions": [item]},
    )
    _write(
        tmp_path,
        "data/candidates/z1/artifact-manifest.json",
        {
            "source_artifacts": [
                {"path": "data/candidates/z1/raw/chgnet/cell_result.json", "sha256": "sha256:" + "1" * 64}
            ]
        },
    )
    got = _by_id(_scan(tmp_path))
    assert not got["prediction:predictions:z1/chgnet/p1"].certified
    bound = got["bound:predictions:z1/chgnet/p1"]
    assert not bound.certified and "sidecar" in bound.certification  # lock has no sidecar


EG = "replication/error-geometry/data"


def _eg_row(
    element: str,
    structure: str,
    a0: Any,
    c11: Any,
    c12: Any,
    c44: Any,
    failures: list[str] | None = None,
) -> dict[str, Any]:
    bulk = (c11 + 2 * c12) / 3 if isinstance(c11, float) and isinstance(c12, float) else None
    return {
        "element": element,
        "structure": structure,
        "a0_optimized": a0,
        "C11": c11,
        "C12": c12,
        "C44": c44,
        "bulk_modulus_GPa": bulk,
        "R2_iso": 0.999,
        "R2_volconst": 0.999,
        "R2_shear": 0.999,
        "elapsed_s": 1.0,
        "failures": failures or [],
    }


def _eg_doc(model: str, rows: list[dict[str, Any]], **extra: Any) -> dict[str, Any]:
    return {"model": model, "method": "strain-energy, eps_max=0.5%", "results": rows, **extra}


def test_error_geometry_anchors_map_models_and_pair_published_reference(tmp_path: Path) -> None:
    published = {"Ni": {"C11": 247.0, "C12": 153.0, "C44": 122.0}}
    for stem, model in (("chgnet", "chgnet"), ("mace", "mace-mp-0-small"), ("orb_v3", "orb-v3")):
        _write(
            tmp_path,
            f"{EG}/anchors/{stem}_results.json",
            _eg_doc(model, [_eg_row("Ni", "fcc", 3.52, 259.7, 145.6, 115.5)], published_reference=published),
        )
    result = _scan(tmp_path)
    assert not [e for e in result.errors if "error-geometry" in e], result.errors
    preds = [
        r
        for r in result.resources
        if r.kind == "prediction" and r.facets["family"] == "error_geometry/anchors"
    ]
    assert {r.facets["model"] for r in preds} == {"chgnet", "mace-mp-small", "orb-v3"}
    got = _by_id(result)
    c44 = got["prediction:predictions:error_geometry/anchors/orb_v3/Ni_fcc/C44"]
    assert c44.certified and c44.facets["born"] == "pass" and c44.facets["class"] == "metals-fcc"
    assert c44.path == f"{EG}/anchors/orb_v3_results.json"
    assert c44.lineage["pointer"] == "/results/0/C44" and c44.lineage["sha256"].startswith("sha256:")
    orb = {r.facets["property"]: r for r in preds if r.facets["model"] == "orb-v3"}
    assert sorted(orb) == ["B0_Cij", "C11", "C12", "C44", "a0"]  # R2_* and elapsed_s are not observables
    assert all(r.certified for r in orb.values())
    bound = {
        r.facets["property"]: r
        for r in result.resources
        if r.kind == "bound" and r.facets["model"] == "orb-v3"
    }
    assert sorted(bound) == ["C11", "C12", "C44"]  # the block carries no a0 or bulk modulus
    assert not bound["C44"].certified and "no per-value citation" in bound["C44"].certification
    assert bound["C44"].lineage["reference_pointer"] == "/published_reference/Ni/C44"
    assert "vs reference 122 GPa" in bound["C44"].note
    assert not [u for u in result.unmapped if "error-geometry" in u]


def test_error_geometry_failure_and_born_fail_rows_are_uncertified(tmp_path: Path) -> None:
    rows = [
        _eg_row("Ni", "fcc", 3.52, 259.7, 145.6, 115.5),
        _eg_row("Cu", "fcc", 3.63, 151.1, 118.2, 65.8, ["a0 fit R^2=0.990 < 0.99"]),
        _eg_row("Nb", "bcc", 3.33, 191.6, 122.3, -16.7),
        _eg_row("Pt", "fcc", 3.98, 194.1, 246.8, 47.9),
        _eg_row("Al", "fcc", 4.05, 81.0, 60.9, -1.0, ["shear R^2=0.744"]),
    ]
    published = {"Nb": {"C44": 28.7}}
    _write(
        tmp_path, f"{EG}/anchors/orb_v3_results.json", _eg_doc("orb-v3", rows, published_reference=published)
    )
    got = _by_id(_scan(tmp_path))
    key = "prediction:predictions:error_geometry/anchors/orb_v3/{}/{}"
    assert got[key.format("Ni_fcc", "C44")].certified
    # The frozen protocol screens by Born stability only: a harness fit flag
    # is kept as a note, not an uncertification.
    cu = got[key.format("Cu_fcc", "a0")]
    assert cu.certified and "harness fit flag(s): a0 fit R^2=0.990 < 0.99" in cu.note
    assert cu.facets["born"] == "pass" and got[key.format("Cu_fcc", "C44")].certified
    for cell, needle in (
        ("Nb_bcc", "C44 = -16.7 GPa <= 0"),
        ("Pt_fcc", "C11 = 194.1 GPa <= |C12| = 246.8 GPa"),
    ):
        for prop in ("a0", "C11", "C12", "C44", "B0_Cij"):
            res = got[key.format(cell, prop)]
            assert not res.certified and res.facets["born"] == "fail", (cell, prop)
            assert "cubic Born screen fails" in res.certification and needle in res.certification
            assert res.note.endswith("Born stability fail") or "Born stability fail;" in res.note
    al = got[key.format("Al_fcc", "C11")]
    assert (
        not al.certified and "Born screen fails" in al.certification and "shear R^2=0.744" in al.note
    )
    nb_bound = got["bound:predictions:error_geometry/anchors/orb_v3/Nb_bcc/C44"]
    assert (
        not nb_bound.certified and "prediction uncertified: cubic Born screen fails" in nb_bound.certification
    )


def test_error_geometry_matpes_cells_map_models_and_leave_unknown_models_unmapped(tmp_path: Path) -> None:
    row = _eg_row("Au", "fcc", 4.16, 144.8, 111.2, 31.4)
    for cell, model, functional in (
        ("tensornet_pbe", "TensorNet-PES-MatPES-PBE-2025.2", "PBE"),
        ("chgnet_matpes_r2scan", "CHGNet-PES-MatPES-r2SCAN-2025.2.10", "r2SCAN"),
        ("mystery_pbe", "MysteryNet-PES-MatPES-PBE-2025.2", "PBE"),
    ):
        doc = _eg_doc(model, [row], cell=cell, architecture=cell.split("_")[0], functional=functional)
        _write(tmp_path, f"{EG}/cell_{cell}.json", doc)
    deviating = _eg_doc("QET-PES-MatPES-PBE-2025.2", [row], cell="qet_pbe", functional="PBE")
    deviating["method"] = "strain-energy, eps_max=2%"
    _write(tmp_path, f"{EG}/cell_qet_pbe.json", deviating)
    result = _scan(tmp_path)
    cells = [r for r in result.resources if r.facets.get("family") == "error_geometry/cells"]
    assert {r.facets["model"] for r in cells} == {
        "tensornet-matpes-pbe",
        "chgnet-matpes-r2scan",
        "qet-matpes-pbe",
    }
    assert f"{EG}/cell_mystery_pbe.json:model:MysteryNet-PES-MatPES-PBE-2025.2" in result.unmapped
    assert not [r for r in cells if r.facets.get("cell") == "mystery_pbe"]
    assert not [r for r in cells if r.kind == "bound"]  # no reference block in the cell files
    got = _by_id(result)
    tn = got["prediction:predictions:error_geometry/cells/tensornet_pbe/Au_fcc/C44"]
    assert tn.certified and tn.facets["functional"] == "PBE" and tn.facets["architecture"] == "tensornet"
    assert tn.facets["cell"] == "tensornet_pbe" and tn.facets["class"] == "metals-fcc"
    assert got["prediction:predictions:error_geometry/cells/chgnet_matpes_r2scan/Au_fcc/a0"].facets[
        "functional"
    ] == ("r2SCAN")
    qet = got["prediction:predictions:error_geometry/cells/qet_pbe/Au_fcc/C44"]
    assert not qet.certified and "protocol deviation" in qet.certification


def test_error_geometry_cell_name_mismatch_is_an_error(tmp_path: Path) -> None:
    _write(
        tmp_path,
        f"{EG}/cell_m3gnet_pbe.json",
        _eg_doc(
            "M3GNet-PES-MatPES-PBE-2025.2",
            [_eg_row("Au", "fcc", 4.16, 142.1, 116.1, 36.8)],
            cell="m3gnet_r2scan",
        ),
    )
    result = _scan(tmp_path)
    assert not [r for r in result.resources if r.facets.get("family") == "error_geometry/cells"]
    assert any("cell_m3gnet_pbe.json: file name does not match cell" in e for e in result.errors)


def test_error_geometry_scan_is_deterministic(tmp_path: Path) -> None:
    rows = [_eg_row("W", "bcc", 3.19, 453.2, 141.2, 133.8), _eg_row("Ag", "fcc", 4.16, 96.4, 67.4, 39.1)]
    published = {
        "W": {"C11": 522.4, "C12": 204.4, "C44": 160.6},
        "Ag": {"C11": 124.0, "C12": 93.4, "C44": 46.1},
    }
    _write(
        tmp_path, f"{EG}/anchors/orb_v3_results.json", _eg_doc("orb-v3", rows, published_reference=published)
    )
    _write(
        tmp_path,
        f"{EG}/anchors/chgnet_results.json",
        _eg_doc("chgnet", rows[::-1], published_reference=published),
    )
    _write(
        tmp_path,
        f"{EG}/cell_qet_r2scan.json",
        _eg_doc("QET-PES-MatPES-r2SCAN-2025.2", rows, cell="qet_r2scan"),
    )
    first = [
        r.to_dict()
        for r in _scan(tmp_path).resources
        if r.facets.get("family", "").startswith("error_geometry")
    ]
    second = [
        r.to_dict()
        for r in _scan(tmp_path).resources
        if r.facets.get("family", "").startswith("error_geometry")
    ]
    assert first == second and len(first) == 2 * 5 * 3 + 2 * 3 * 2  # 30 predictions + 12 bound cells
    ordered = sorted(first, key=lambda r: (r["kind"], r["id"]))
    assert first == ordered and len({r["id"] for r in first}) == len(first)
    assert all(not r["path"].startswith("/") for r in first)


def test_scan_is_deterministic_and_paths_are_relative(tmp_path: Path) -> None:
    _write(tmp_path, "data/y_matrix_runs/Cu_fcc_chgnet.json", _statics())
    _write(tmp_path, "data/y_matrix_runs/Ag_fcc_mace-mp-small.json", _statics("Ag", model="mace-mp-small"))
    first = [r.to_dict() for r in _scan(tmp_path).resources]
    second = [r.to_dict() for r in _scan(tmp_path).resources]
    assert first == second
    assert [r["id"] for r in first] == sorted(r["id"] for r in first)
    assert len({r["id"] for r in first}) == len(first)
    assert all(not r["path"].startswith("/") for r in first)


def test_resolver_sees_predictions_by_class(tmp_path: Path) -> None:
    for model in ("chgnet", "mace-mp-small"):
        _write(tmp_path, f"data/y_matrix_runs/Cu_fcc_{model}.json", _statics(model=model))
    result = _scan(tmp_path)
    ctx = Context(catalog=Catalog(result.resources), sources=SourceSet(rhizo=tmp_path), policy={})
    req = Requirement(
        id="r",
        kind="prediction",
        spec={"property": "a0", "class": "metals-fcc", "models": ["chgnet", "mace-mp-small"]},
    )
    assert resolve_data(req, ctx).status == MET
    req3 = Requirement(
        id="r3",
        kind="prediction",
        spec={"property": "a0", "class": "metals-fcc", "models": ["chgnet", "mace-mp-small", "orb-v3"]},
    )
    assert resolve_data(req3, ctx).status != MET


# ---------------------------------------------------------------------------
# real-data tests (need LUPINE_RHIZO_ROOT)
# ---------------------------------------------------------------------------


@pytest.fixture(scope="module")
def real():
    return adapter.scan(SourceSet(rhizo=Path(RHIZO)))  # type: ignore[arg-type]


@real_data
def test_real_scan_has_no_errors_and_relative_paths(real) -> None:
    assert real.errors == []
    assert len(real.resources) > 4000
    assert all(not r.path.startswith("/") and ":\\" not in r.path for r in real.resources)
    kinds = {r.kind for r in real.resources}
    assert kinds == {"prediction", "bound", "measurement"}


@real_data
def test_real_a0_statics_cover_21_materials_by_4_models(real) -> None:
    cells = [
        r
        for r in real.resources
        if r.kind == "prediction"
        and r.facets.get("family") == "y_matrix_runs"
        and r.facets["property"] == "a0"
    ]
    assert len(cells) == 84 and all(r.certified for r in cells)
    assert len({r.facets["material"] for r in cells}) == 21
    assert {r.facets["model"] for r in cells} == {
        "chgnet",
        "mace-mp-small",
        "mace-mp-medium",
        "mace-mpa-0-medium",
    }


@real_data
def test_real_perovskite_c44_predictions_from_class_corpus(real) -> None:
    cells = [
        r
        for r in real.resources
        if r.kind == "prediction"
        and r.facets.get("family") == "class_corpus"
        and r.facets.get("class") == "perovskites"
        and r.facets["property"] == "C44"
    ]
    assert len(cells) == 20 and all(r.certified for r in cells)
    assert {r.facets["material"] for r in cells} == {"CsGeI3", "CsPbI3", "CsSnBr3", "CsSnCl3", "CsSnI3"}
    ctx = Context(catalog=Catalog(real.resources), sources=SourceSet(rhizo=Path(RHIZO)), policy={})  # type: ignore[arg-type]
    req = Requirement(
        id="c44",
        kind="prediction",
        spec={
            "property": "C44",
            "class": "perovskites",
            "min_materials": 5,
            "models": ["chgnet", "mace-mp-small", "mace-mp-medium", "mace-mpa-0-medium"],
        },
    )
    assert resolve_data(req, ctx).status == MET


@real_data
def test_real_born_failure_on_fe_bcc_chgnet(real) -> None:
    by = _by_id(real)
    fe = by["prediction:predictions:elastic_baseline/Fe_bcc_chgnet/C44"]
    assert fe.facets["born"] == "fail"
    fails = {
        r.id.split("/")[1]
        for r in real.resources
        if r.facets.get("family") == "elastic_baseline" and r.facets.get("born") == "fail"
    }
    assert "Fe_bcc_chgnet" in fails and "Cu_fcc_chgnet" not in fails


@real_data
def test_real_bound_a0_cu_chgnet(real) -> None:
    res = _by_id(real)["bound:predictions:y_matrix_bound/Cu_fcc_chgnet/a0"]
    assert res.certified and res.facets["method"] == "DFT-PBE" and res.facets["class"] == "metals-fcc"
    bound = [r for r in real.resources if r.kind == "bound" and r.facets.get("family") == "y_matrix_bound"]
    assert len(bound) == 484  # binding_report totals.bound


@real_data
def test_real_uncertified_families(real) -> None:
    fam = lambda name: [r for r in real.resources if r.facets.get("family") == name]  # noqa: E731
    assert fam("kimi_cross_mlip_v7") and not any(r.certified for r in fam("kimi_cross_mlip_v7"))
    assert fam("round1_cloud") and not any(r.certified for r in fam("round1_cloud"))
    synthetic = [r for r in fam("a6_bridge") if "synthetic" in r.path]
    assert synthetic and not any(r.certified for r in synthetic)
    corrected = [r for r in fam("mlip-elastic-benchmark") if r.facets.get("arm") == "corrected-1x1x1"]
    assert corrected and not any(r.certified for r in corrected)
    raw = [r for r in fam("mlip-elastic-benchmark") if r.facets.get("arm") == "raw-1x1x1"]
    assert raw and all(r.certified and r.facets["model"] == "tensornet-matpes-pbe" for r in raw)
    mismatch = [r for r in fam("kinetics/barrier_panel_3x3x3") if r.kind == "bound"]
    assert len(mismatch) == 5 and not any(r.certified for r in mismatch)


@real_data
def test_real_measurement_files(real) -> None:
    got = {r.facets["campaign"]: r for r in real.resources if r.kind == "measurement"}
    assert set(got) >= {"z1", "z2", "z3", "round4"}
    assert all(r.certified for r in got.values())
    assert got["z1"].count == 4 and got["z1"].facets["claim_id"] == ["discovery.z1.barrier-accuracy.v1"]
    assert got["z2"].facets["outcome"] == ["abstained"] and got["z2"].facets["epistemic_status"] == [
        "unsupported"
    ]
    assert got["round4"].facets["epistemic_status"] == ["negative"]


@real_data
def test_real_z1_z3_bound_cells_certified(real) -> None:
    z1 = [r for r in real.resources if r.kind == "bound" and r.facets.get("family") == "z1"]
    z3 = [r for r in real.resources if r.kind == "bound" and r.facets.get("family") == "z3"]
    assert len(z1) == 111 and all(r.certified for r in z1)  # 28 + 26 + 29 + 28 completed paths
    assert len(z3) == 128 and all(r.certified for r in z3)  # 32 pairs x 4 models
    assert {r.facets["class"] for r in z1} == {"li-ion-conductors"}
    assert {r.facets["class"] for r in z3} == {"adsorbate-surfaces"}


IMMI_ELEMENTS = {"Ag", "Al", "Au", "Cr", "Cu", "Fe", "Mo", "Nb", "Ni", "Pb", "Pd", "Pt", "Ta", "V", "W"}


@real_data
def test_real_error_geometry_orb_v3_tensors_and_born_screen(real) -> None:
    orb = [
        r
        for r in real.resources
        if r.kind == "prediction"
        and r.facets.get("family") == "error_geometry/anchors"
        and r.facets["model"] == "orb-v3"
    ]
    for prop in ("a0", "C11", "C12", "C44"):
        cells = [r for r in orb if r.facets["property"] == prop]
        assert len(cells) == 15 and {r.facets["material"] for r in cells} == IMMI_ELEMENTS, prop
        assert {r.facets["material"] for r in cells if r.certified} == IMMI_ELEMENTS - {"Al", "Nb", "Pb", "Pt"}, prop
    assert {r.facets["material"] for r in orb if r.facets.get("born") == "fail"} == {"Al", "Nb", "Pb", "Pt"}
    # Cu and Cr pass the Born screen and carry an a0 fit flag, which the
    # frozen protocol keeps (Born screen only): 11 Orb-v3 tensors certify.
    assert not [r for r in orb if r.facets.get("born") == "pass" and not r.certified]
    assert all("harness fit flag" in r.note for r in orb if r.facets["material"] in ("Cr", "Cu"))
    # The re-audit's 7 of 45 Born-unstable anchor tensors.
    unstable = {
        (r.facets["model"], r.facets["material"])
        for r in real.resources
        if r.kind == "prediction"
        and r.facets.get("family") == "error_geometry/anchors"
        and r.facets.get("born") == "fail"
    }
    assert unstable == {
        ("chgnet", "Cr"),
        ("chgnet", "Fe"),
        ("mace-mp-small", "V"),
        ("orb-v3", "Al"),
        ("orb-v3", "Nb"),
        ("orb-v3", "Pb"),
        ("orb-v3", "Pt"),
    }
    eg = [r for r in real.resources if str(r.facets.get("family", "")).startswith("error_geometry/")]
    preds = [r for r in eg if r.kind == "prediction"]
    assert len(preds) == 11 * 15 * 5 and sum(r.certified for r in preds) == 770  # 154 of 165 rows certify
    assert {r.facets["model"] for r in preds if r.facets["family"] == "error_geometry/cells"} == {
        f"{arch}-matpes-{fn}" for arch in ("chgnet", "m3gnet", "qet", "tensornet") for fn in ("pbe", "r2scan")
    }
    bound = [r for r in eg if r.kind == "bound"]
    assert len(bound) == 3 * 15 * 3 and not any(r.certified for r in bound)
    assert {r.facets["family"] for r in bound} == {"error_geometry/anchors"}
    ctx = Context(catalog=Catalog(real.resources), sources=SourceSet(rhizo=Path(RHIZO)), policy={})  # type: ignore[arg-type]
    models = ["chgnet", "mace-mp-small", "orb-v3"]
    ok = Requirement(
        id="ok", kind="prediction", spec={"property": "C44", "materials": ["Ag", "Pd"], "models": models}
    )
    assert resolve_data(ok, ctx).status == MET
    nb = Requirement(
        id="nb", kind="prediction", spec={"property": "C44", "materials": ["Nb"], "models": models}
    )
    assert resolve_data(nb, ctx).status != MET  # Orb-v3 Nb C44 is Born-unstable
