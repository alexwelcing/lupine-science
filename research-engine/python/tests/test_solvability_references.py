"""Tests for the reference-value catalog adapter (tools/solvability/catalog/references.py).

Unit tests build a miniature Rhizo tree under tmp_path for each reference
family and check parsing, ids, facets and the fail-closed certification
rules. The real-data test runs only when LUPINE_RHIZO_ROOT names a
lupine-rhizo checkout.
"""

from __future__ import annotations

import hashlib
import json
import os
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.catalog import ScanResult, build_catalog, references as refs  # noqa: E402
from tools.solvability.model import Resource  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")


# ---------------------------------------------------------------------------
# Fixture helpers
# ---------------------------------------------------------------------------


def write_json(root: Path, rel: str, doc: Any) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(doc, indent=1, sort_keys=True), encoding="utf-8")
    return path


def write_text(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def pin(path: Path, tamper: bool = False) -> None:
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if tamper:
        digest = "0" * 64
    path.with_name(path.name + ".sha256").write_text(f"{digest}  {path.name}\n", encoding="utf-8")


def run(root: Path, scanner: Callable[[Any], None]) -> ScanResult:
    result = ScanResult()
    scanner(refs._Scan(sources=SourceSet(rhizo=root), result=result))
    return result


def by_id(result: ScanResult) -> dict[str, Resource]:
    return {r.id: r for r in result.resources}


def y_entry(
    material: str,
    structure: str,
    prop: str,
    value: Any,
    method: str,
    citation: str = "A. Author, J. 1 (2000)",
) -> dict:
    return {
        "material": material,
        "structure": structure,
        "property": prop,
        "value": value,
        "unit": "Angstrom",
        "method": method,
        "source": {"citation": citation, "doi_or_url": "https://doi.org/10.0/x", "notes": "n"},
    }


Z1_PROVENANCE = {
    "dataset": "LiTraj nebDFT2k",
    "doi": "10.1038/s41524-025-01571-z",
    "source_archive_sha256": "ab" * 32,
}


def z1_lock(paths: list[tuple[str, str, Any]], theory: str | None = "DFT(PBE) climbing-image NEB") -> dict:
    prov = dict(Z1_PROVENANCE)
    if theory is not None:
        prov["theory"] = theory
    return {
        "schema": "lupine.z1.neb_barrier_panel.v1",
        "panel_id": "test",
        "reference_provenance": prov,
        "paths": [
            {
                "chemical_system": chem,
                "path_id": pid,
                "material_id": pid.split("_")[0],
                "reference": {"image_count": 3},
                "reference_barrier_ev": value,
                "split": "test",
            }
            for pid, chem, value in paths
        ],
    }


# ---------------------------------------------------------------------------
# Pure helpers
# ---------------------------------------------------------------------------


def test_certify_rules() -> None:
    assert refs.certify("experiment", "cite", 1.0) == (True, "cited experiment")
    assert refs.certify("DFT-PBE", "", 1.0) == (False, "no citation")
    assert refs.certify(None, "cite", 1.0) == (False, "no reference method recorded")
    assert refs.certify("experiment", "cite", None) == (False, "null value")
    assert refs.certify("experiment", "cite", None, has_range=True) == (
        False,
        "value_range only (no point value)",
    )
    assert refs.certify("experiment", "cite", "1.0") == (False, "non-numeric value")
    assert refs.certify("experiment", "cite", True) == (False, "non-numeric value")
    ok, reason = refs.certify("other", "cite", 1.0)
    assert not ok and "kind 'other'" in reason
    ok, reason = refs.certify("Heisenberg", "cite", 1.0)
    assert not ok and "not an accepted reference method" in reason
    assert refs.certify("experiment", "cite", 1.0, blockers=(None, "blocked here")) == (False, "blocked here")


def test_canonical_field_strips_one_unit_suffix_only_onto_declared_aliases() -> None:
    assert refs.canonical_field("reference_barrier_ev") == "E_mig"
    assert refs.canonical_field("adsorption_energy_ev") == "E_ads"
    assert refs.canonical_field("mae_xz_mev_per_cell") == "MCA"
    assert refs.canonical_field("tc_k") == "T_c"
    assert refs.canonical_field("C44") == "C44"
    # "exchange" is now a declared exchange_J alias, so the unit suffix strips onto it.
    assert refs.canonical_field("exchange_mev") == "exchange_J"
    assert refs.canonical_field("exchange_anisotropy") == "exchange_anisotropy"
    # A stem that is not itself an alias stays unmapped.
    assert refs.canonical_field("tc_envelope_k") is None
    assert refs.canonical_field("uncertainty_ev") is None
    assert refs.canonical_field("reference") is None


# ---------------------------------------------------------------------------
# y_matrix_targets
# ---------------------------------------------------------------------------


def test_y_matrix_entries_and_certification(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/y_matrix_targets/lattice_constants.json",
        {
            "schema": "lupine.y_matrix_targets.v1",
            "family": "lattice_constants",
            "entries": [
                y_entry("Cu", "fcc", "lattice_constant_a", 3.603, "experiment"),
                y_entry("Cu", "fcc", "lattice_constant_a", 3.63, "DFT-PBE"),
                y_entry("Cr", "bcc", "lattice_constant_a", 2.88, "experiment"),
                y_entry("NiAl", "B2", "lattice_constant_a", 2.887, "experiment", citation=""),
                y_entry("Ca", "polycrystalline", "surface_energy", 0.502, "experiment"),
                y_entry("Ni", "fcc", "mystery_property", 1.0, "experiment"),
                y_entry("W", "bcc", "lattice_constant_a", None, "experiment"),
            ],
            "unresolved": [
                {
                    "material": "Cr",
                    "property": "lattice_constant_a",
                    "method": "experiment",
                    "note": "coarse value",
                },
                {"material": "Sr", "property": "vacancy_formation_energy", "note": "not found"},
            ],
        },
    )
    result = run(tmp_path, refs.scan_y_matrix)
    assert result.errors == []
    res = by_id(result)
    cu = res["reference:y_matrix_targets:lattice_constants/Cu/a0/experiment"]
    assert cu.kind == "reference"
    assert cu.certified and cu.certification == "cited experiment"
    assert cu.path == "data/y_matrix_targets/lattice_constants.json"
    assert cu.facets == {
        "class": "metals-fcc",
        "family": "y_matrix_targets",
        "material": "Cu",
        "method": "experiment",
        "property": "a0",
        "source": "A. Author, J. 1 (2000)",
        "structure": "fcc",
    }
    assert cu.lineage["pointer"] == "/entries/0"
    assert cu.lineage["sha256"].startswith("sha256:")
    assert cu.note == "value 3.603 Angstrom"
    assert res["reference:y_matrix_targets:lattice_constants/Cu/a0/DFT-PBE"].certified
    # A caveat in unresolved[] is carried as a note; the cited entry still certifies.
    cr = res["reference:y_matrix_targets:lattice_constants/Cr/a0/experiment"]
    assert cr.certified and "caveat recorded in unresolved[]" in cr.note
    # No citation: recorded, not certified. Structure is lower-cased.
    nial = res["reference:y_matrix_targets:lattice_constants/NiAl/a0/experiment"]
    assert not nial.certified and nial.certification == "no citation"
    assert nial.facets["structure"] == "b2" and nial.facets["class"] == "intermetallics"
    # Polycrystalline samples are classed by element.
    ca = res["reference:y_matrix_targets:lattice_constants/Ca/gamma_poly/experiment"]
    assert ca.facets["class"] == "metals-fcc" and ca.facets["structure"] == "polycrystalline"
    # Unknown names and gaps go to unmapped, never to resources.
    assert "data/y_matrix_targets/lattice_constants.json:mystery_property" in result.unmapped
    assert (
        "unresolved:data/y_matrix_targets/lattice_constants.json:Sr/vacancy_formation_energy"
        in result.unmapped
    )
    assert "unresolved:data/y_matrix_targets/lattice_constants.json:W/lattice_constant_a" in result.unmapped
    assert len(result.resources) == 5
    assert result.scanned == ["data/y_matrix_targets/lattice_constants.json"]


def test_y_matrix_colliding_keys_get_distinct_stable_ids(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/y_matrix_targets/eos.json",
        {
            "entries": [
                y_entry("Cr", "bcc", "bulk_modulus_0K_extrapolated", 190.0, "experiment"),
                y_entry("Cr", "bcc", "bulk_modulus", 160.0, "experiment"),
            ]
        },
    )
    result = run(tmp_path, refs.scan_y_matrix)
    assert result.errors == []
    assert sorted(by_id(result)) == [
        "reference:y_matrix_targets:eos/Cr/B0/experiment/bcc/bulk_modulus",
        "reference:y_matrix_targets:eos/Cr/B0/experiment/bcc/bulk_modulus_0K_extrapolated",
    ]


def test_y_matrix_missing_directory_is_an_error(tmp_path: Path) -> None:
    result = run(tmp_path, refs.scan_y_matrix)
    assert result.resources == []
    assert any("y_matrix_targets" in e for e in result.errors)


def test_y_matrix_bad_json_is_recorded_and_other_files_still_scan(tmp_path: Path) -> None:
    write_text(tmp_path, "data/y_matrix_targets/broken.json", "{not json")
    write_json(
        tmp_path,
        "data/y_matrix_targets/eos.json",
        {"entries": [y_entry("Ag", "fcc", "bulk_modulus_0K_extrapolated", 110.9, "experiment")]},
    )
    result = run(tmp_path, refs.scan_y_matrix)
    assert any("broken.json" in e for e in result.errors)
    assert [r.id for r in result.resources] == ["reference:y_matrix_targets:eos/Ag/B0/experiment"]


# ---------------------------------------------------------------------------
# Campaign targets
# ---------------------------------------------------------------------------


def _ref(value: Any, kind: Any, source: str = "Cited source (2000)") -> dict:
    return {"value": value, "unit": "GPa", "kind": kind, "source": source, "caveat": ""}


def test_campaign_targets_kinds(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/candidates/round1_targets.json",
        {
            "schema": "lupine.campaign_targets.v1",
            "candidates": [
                {
                    "id": "hea-x",
                    "group": "hea-fcc",
                    "formula": "CoCrNi",
                    "structure_type": "fcc-rss",
                    "references": {
                        "a0": _ref(3.56, "exp"),
                        "b0": _ref(189.0, "exp", "Derived as (C11+2*C12)/3 from X"),
                        "c11": _ref(295.0, "DFT-PBE"),
                        "c12": _ref(1.0, "other"),
                        "c44": None,
                    },
                },
                {
                    "id": "hp-x",
                    "group": "halide-perovskite",
                    "formula": "CsPbI3",
                    "structure_type": "perovskite",
                    "references": {"a0": _ref(6.29, "exp", source="")},
                },
            ],
        },
    )
    write_json(
        tmp_path,
        "data/candidates/round4_references.json",
        {
            "candidates": [
                {
                    "id": "r4-rs-x",
                    "formula": "NaBr",
                    "structure_type": "rocksalt",
                    "references": {
                        "a0": _ref(5.97, "exp-derived"),
                        "c11": _ref(39.7, "exp"),
                        "c44": _ref(9.98, "DFT-OptB88vdW"),
                        "b0": _ref(20.0, "DFT-PBE-derived"),
                    },
                }
            ]
        },
    )
    result = run(tmp_path, refs.scan_campaign_targets)
    # round3_targets.json is absent from this tree.
    assert result.errors == ["missing reference family file data/candidates/round3_targets.json"]
    res = by_id(result)
    a0 = res["reference:round1_targets:hea-x/a0"]
    assert a0.certified and a0.facets["method"] == "experiment"
    assert a0.facets["class"] == "hea" and a0.facets["structure"] == "fcc-rss"
    assert a0.facets["family"] == "round1_targets"
    b0 = res["reference:round1_targets:hea-x/B0"]
    assert b0.certified and "derived" in b0.note
    assert res["reference:round1_targets:hea-x/C11"].certified
    c12 = res["reference:round1_targets:hea-x/C12"]
    assert not c12.certified and "kind 'other'" in c12.certification
    assert "unresolved:data/candidates/round1_targets.json:CoCrNi/c44" in result.unmapped
    hp = res["reference:round1_targets:hp-x/a0"]
    assert not hp.certified and hp.certification == "no citation" and hp.facets["class"] == "perovskites"
    assert not res["reference:round4_references:r4-rs-x/a0"].certified
    assert "exp-derived" in res["reference:round4_references:r4-rs-x/a0"].certification
    assert res["reference:round4_references:r4-rs-x/C11"].certified
    assert res["reference:round4_references:r4-rs-x/C44"].certified
    assert not res["reference:round4_references:r4-rs-x/B0"].certified
    assert res["reference:round4_references:r4-rs-x/C11"].facets["class"] == "ionics-rocksalt"


# ---------------------------------------------------------------------------
# Kinetics targets
# ---------------------------------------------------------------------------


def test_kinetics_targets(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/candidates/kinetics_targets.json",
        {
            "schema": "lupine.kinetics_targets.v1",
            "structure": "rocksalt",
            "convention_caveat": "charged vs neutral hop",
            "entries": {
                "LiF": {
                    "structure": "rocksalt",
                    "a0": {"value": 4.017, "unit": "angstrom", "kind": "exp", "source": "Wyckoff (1963)"},
                    "B0": {"value": 65.1, "unit": "GPa", "kind": "other", "source": "Derived"},
                    "C11": {
                        "value": None,
                        "value_range": [100.0, 112.0],
                        "unit": "GPa",
                        "kind": "exp",
                        "source": "S",
                    },
                    "dH_m_cation_vacancy": {
                        "value": 0.66,
                        "unit": "eV",
                        "kind": "exp",
                        "source": "Stoebe 1966",
                    },
                    "dft_neb_cation_vacancy": {
                        "value_range": [0.66, 0.73],
                        "unit": "eV",
                        "kind": "DFT-PBE",
                        "source": "Published PBE CI-NEB",
                    },
                    "schottky_formation_enthalpy": {
                        "value": 2.42,
                        "unit": "eV",
                        "kind": "other",
                        "source": "Derived from Stoebe & Huggins (1966)",
                    },
                },
                "NaCl": {
                    "a0": {"value": 5.642, "unit": "angstrom", "kind": "corpus-verified", "source": "Reused"},
                    "C44": {"value": None, "unit": "GPa", "kind": "exp", "source": None},
                    "dft_neb_cation_vacancy": {
                        "value": None,
                        "unit": "eV",
                        "kind": "DFT-PBE",
                        "source": None,
                    },
                },
            },
            "targets": {"LiF": {"barrier_ev": 0.66, "source": "dup"}},
            "unfindable": [{"compound": "NaCl", "property": "dft_neb_cation_vacancy", "note": "null"}],
        },
    )
    result = run(tmp_path, refs.scan_kinetics)
    assert result.errors == []
    res = by_id(result)
    assert res["reference:kinetics_targets:LiF/a0"].certified
    assert res["reference:kinetics_targets:LiF/a0"].facets["class"] == "ionics-rocksalt"
    assert not res["reference:kinetics_targets:LiF/B0"].certified
    c11 = res["reference:kinetics_targets:LiF/C11"]
    assert not c11.certified and c11.certification == "value_range only (no point value)"
    nacl = res["reference:kinetics_targets:NaCl/a0"]
    assert (
        nacl.certified
        and nacl.facets["method"] == "corpus-verified"
        and nacl.facets["structure"] == "rocksalt"
    )
    # The charged-vacancy migration enthalpy is now an E_mig alias; its id keeps
    # the source name and its note carries the charged-vs-neutral caveat.
    hop = res["reference:kinetics_targets:LiF/dH_m_cation_vacancy"]
    assert hop.facets["property"] == "E_mig" and hop.facets["method"] == "experiment"
    assert hop.certified and hop.certification == "cited experiment"
    assert hop.note == "value 0.66 eV; charged vs neutral hop"
    # The DFT NEB barrier is recorded as a range only, so it does not certify.
    neb = res["reference:kinetics_targets:LiF/dft_neb_cation_vacancy"]
    assert neb.facets["property"] == "E_mig" and neb.facets["method"] == "DFT-PBE"
    assert not neb.certified and neb.certification == "value_range only (no point value)"
    assert neb.note.startswith("value_range [0.66, 0.73]; charged vs neutral hop")
    # Schottky pair enthalpy maps to E_schottky; kind 'other' never certifies.
    schottky = res["reference:kinetics_targets:LiF/schottky_formation_enthalpy"]
    assert schottky.facets["property"] == "E_schottky"
    assert not schottky.certified and "kind 'other'" in schottky.certification
    assert not any(u.startswith("data/candidates/kinetics_targets.json:") for u in result.unmapped)
    assert "unresolved:data/candidates/kinetics_targets.json:NaCl/C44" in result.unmapped
    assert "unresolved:data/candidates/kinetics_targets.json:NaCl/dft_neb_cation_vacancy" in result.unmapped
    assert len(result.resources) == 7


# ---------------------------------------------------------------------------
# NIST / KIM CSVs
# ---------------------------------------------------------------------------


def test_nist_csvs_dedupe_and_never_certify(tmp_path: Path) -> None:
    write_text(
        tmp_path,
        "distill/benchmarks/nist_populated_all.csv",
        "material,potential,property,reference,predicted,unit,nist_id,pair_style,doi,kim_model\n"
        "Cu,P1,C11,168.4,170,GPa,id1,eam,,\n"
        "Cu,P2,C11,168.4,171,GPa,id2,eam,,\n"
        "Cu,P1,C44,75.4,70,GPa,id1,eam,,\n"
        "Ni,P1,C11,246.5,240,GPa,id3,eam,,\n"
        "Ni,P2,C11,247.0,240,GPa,id4,eam,,\n"
        "Ni,P1,Zeta,1,1,GPa,id3,eam,,\n",
    )
    write_text(
        tmp_path,
        "nist_benchmark.csv",
        "material,potential,property,reference,predicted,unit,nist_id,doi,pair_style\n"
        "Cu,P1,a0,3.615,3.62,A,id1,10.0/x,eam\n"
        "Cu,P1,Ecoh,-3.49,-3.5,eV/atom,id1,10.0/x,eam\n",
    )
    result = ScanResult()
    state = refs._Scan(sources=SourceSet(rhizo=tmp_path), result=result)
    refs.scan_nist_populated(state)
    refs.scan_nist_benchmark(state)
    assert result.errors == []
    res = by_id(result)
    cu = res["reference:nist_populated_all:Cu/C11"]
    assert not cu.certified and cu.certification == refs.NIST_CERTIFICATION
    assert cu.count == 2 and cu.facets["method"] == "experiment" and cu.facets["class"] == "metals-fcc"
    assert "conflicting" in res["reference:nist_populated_all:Ni/C11"].note
    a0 = res["reference:nist_benchmark:Cu/a0"]
    assert not a0.certified and "method" not in a0.facets
    assert res["reference:nist_benchmark:Cu/E_coh"].note == "value -3.49 eV/atom"
    assert "distill/benchmarks/nist_populated_all.csv:Zeta" in result.unmapped
    assert len(result.resources) == 5


# ---------------------------------------------------------------------------
# Locked panels
# ---------------------------------------------------------------------------


def test_z1_panels_sidecar_and_theory(tmp_path: Path) -> None:
    test_lock = write_json(
        tmp_path,
        "data/candidates/z1_nebdft2k_barriers.lock.json",
        z1_lock([("mp-1_0", "Ag-F-Li", 1.5), ("mp-2_0", "B-Li-O", None)]),
    )
    pin(test_lock)
    # No theory recorded: inherited from the sibling lock with the same archive hash.
    repl = write_json(
        tmp_path,
        "data/candidates/z1-sign-skew-replication-panel.lock.json",
        z1_lock([("mp-3_0", "Cl-Li-N", 1.17)], theory=None),
    )
    pin(repl, tamper=True)
    train = write_json(
        tmp_path,
        "data/candidates/z1r5_correction_train.lock.json",
        z1_lock([("mp-4_0", "Fe-Li-O", 0.57)], theory=None),
    )
    pin(train)
    result = run(tmp_path, refs.scan_z1_panels)
    assert result.errors == []
    res = by_id(result)
    first = res["reference:z1_nebdft2k_barriers:mp-1_0"]
    assert first.certified and first.certification == "cited CI-NEB-PBE"
    assert first.facets["property"] == "E_mig" and first.facets["material"] == "Ag-F-Li"
    assert first.facets["class"] == "li-ion-conductors" and first.facets["family"] == "z1_nebdft2k_barriers"
    assert first.lineage["sidecar"] == "match"
    assert (
        "unresolved:data/candidates/z1_nebdft2k_barriers.lock.json:B-Li-O/reference_barrier_ev"
        in result.unmapped
    )
    tampered = res["reference:z1-sign-skew-replication-panel:mp-3_0"]
    assert not tampered.certified and tampered.certification == "sha256 sidecar mismatch for a locked panel"
    assert tampered.lineage["sidecar"] == "mismatch"
    inherited = res["reference:z1r5_correction_train:mp-4_0"]
    assert inherited.certified and "sibling lock" in inherited.note


def test_z1_panel_without_sidecar_or_known_theory_is_uncertified(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/candidates/z1_nebdft2k_barriers.lock.json",
        z1_lock([("mp-1_0", "Ag-F-Li", 1.5)]),
    )
    odd = write_json(
        tmp_path,
        "data/candidates/z1r5_correction_train.lock.json",
        {
            **z1_lock([("mp-4_0", "Fe-Li-O", 0.57)], theory="some other theory"),
            "reference_provenance": {
                **Z1_PROVENANCE,
                "source_archive_sha256": "cd" * 32,
                "theory": "some other theory",
            },
        },
    )
    pin(odd)
    result = run(tmp_path, refs.scan_z1_panels)
    assert result.errors == [
        "missing reference family file data/candidates/z1-sign-skew-replication-panel.lock.json"
    ]
    res = by_id(result)
    absent = res["reference:z1_nebdft2k_barriers:mp-1_0"]
    assert not absent.certified and absent.certification == "sha256 sidecar absent for a locked panel"
    other = res["reference:z1r5_correction_train:mp-4_0"]
    assert not other.certified and "not an accepted reference method" in other.certification


def _z2_provenance(root: Path, tamper: bool = False, panel_sha256: str | None = None) -> Path:
    """The provenance sidecar, pinning the lock already written under root
    (as Rhizo's own panel test requires) unless panel_sha256 overrides it."""
    lock = root / refs.Z2_LOCK
    pinned = panel_sha256 or "sha256:" + hashlib.sha256(lock.read_bytes()).hexdigest()
    path = write_json(
        root,
        refs.Z2_PROVENANCE,
        {
            "panel": {"path": refs.Z2_LOCK, "sha256": pinned},
            "entries": [
                {
                    "formula": "CrI3",
                    "mae_source": {
                        "database": "C2DB",
                        "doi": "10.1088/2053-1583/ab2c43",
                        "url": "https://c2db.fysik.dtu.dk/material/2CrI3-1",
                    },
                }
            ]
        },
    )
    pin(path, tamper=tamper)
    return path


def _z2_mca_only(root: Path) -> None:
    lock = write_json(
        root,
        "data/candidates/z2_soc_tc_panel.lock.json",
        {
            "reference_provenance": {
                "doi": "10.1103/PhysRevResearch.3.043024",
                "c2db_mae_method": (
                    "PBE non-selfconsistent spin-orbit force theorem with magnetic field aligned x, y, and z"
                ),
            },
            "materials": [
                {"formula": "CrI3", "lattice": "honeycomb", "reference": {"mae_xz_mev_per_cell": -1.708}},
                {"formula": "CrBr3", "lattice": "honeycomb", "reference": {"mae_xz_mev_per_cell": -0.4}},
            ],
        },
    )
    pin(lock)


def test_z2_mca_needs_its_own_c2db_citation(tmp_path: Path) -> None:
    """Without the provenance sidecar's mae_source the MCA rows cite nothing
    (the Tc article's DOI is not their source), so they do not certify."""
    _z2_mca_only(tmp_path)
    res = by_id(run(tmp_path, refs.scan_z2_panel))
    for formula in ("CrI3", "CrBr3"):
        mca = res[f"reference:z2_soc_tc_panel:{formula}/MCA"]
        assert not mca.certified and "is missing" in mca.certification, mca.certification
    _z2_provenance(tmp_path)
    res = by_id(run(tmp_path, refs.scan_z2_panel))
    assert res["reference:z2_soc_tc_panel:CrI3/MCA"].certified
    # A formula the sidecar does not list has no MAE source.
    other = res["reference:z2_soc_tc_panel:CrBr3/MCA"]
    assert not other.certified and other.certification == "no MAE source recorded in the provenance sidecar"
    _z2_provenance(tmp_path, tamper=True)
    res = by_id(run(tmp_path, refs.scan_z2_panel))
    drifted = res["reference:z2_soc_tc_panel:CrI3/MCA"]
    assert not drifted.certified and drifted.certification.startswith("sha256 sidecar mismatch")


def test_z2_mca_needs_the_provenance_to_pin_the_current_lock(tmp_path: Path) -> None:
    """A lock edited and re-hashed after the transcription no longer holds
    the values the C2DB citation names, so the MCA rows stop certifying."""
    _z2_mca_only(tmp_path)
    _z2_provenance(tmp_path, panel_sha256="sha256:" + "0" * 64)
    res = by_id(run(tmp_path, refs.scan_z2_panel))
    mca = res["reference:z2_soc_tc_panel:CrI3/MCA"]
    assert not mca.certified
    assert mca.certification.startswith(f"{refs.Z2_PROVENANCE} pins {refs.Z2_LOCK} at sha256:000"), mca.certification


def test_z2_mca_names_an_unparsable_provenance(tmp_path: Path) -> None:
    _z2_mca_only(tmp_path)
    (tmp_path / refs.Z2_PROVENANCE).write_text("{bad", encoding="utf-8")
    result = run(tmp_path, refs.scan_z2_panel)
    mca = by_id(result)["reference:z2_soc_tc_panel:CrI3/MCA"]
    assert not mca.certified and mca.certification.endswith("is unparsable"), mca.certification
    assert any("provenance.json" in e for e in result.errors)


def test_z2_panel(tmp_path: Path) -> None:
    lock = write_json(
        tmp_path,
        "data/candidates/z2_soc_tc_panel.lock.json",
        {
            "schema": "lupine.z2.soc_tc_panel.v1",
            "reference_provenance": {
                "authors": "Tiwari et al.",
                "article": "Curie temperature article",
                "doi": "10.1103/PhysRevResearch.3.043024",
                "supplement_table": "Supplemental Table 1",
                "c2db_mae_method": (
                    "PBE non-selfconsistent spin-orbit force theorem with magnetic field aligned x, y, and z"
                ),
            },
            "materials": [
                {
                    "formula": "CrI3",
                    "lattice": "honeycomb",
                    "c2db_uid": "2CrI3-1",
                    "reference": {
                        "exchange_anisotropy": 0.068,
                        "exchange_mev": 2.05,
                        "mae_xz_mev_per_cell": -1.708,
                        "mae_yz_mev_per_cell": -1.705,
                        "tc_envelope_k": [21.4, 41.3],
                        "tc_k": {"green": 41.3, "mc": 30.9, "rnsw": 21.4},
                        "uncertainty": {"kind": "published_method_envelope"},
                    },
                },
                {
                    "formula": "X2Y2",
                    "lattice": "square",
                    "reference": {"mae_xz_mev_per_cell": None, "mae_yz_mev_per_cell": None, "tc_k": None},
                },
                {
                    "formula": "Z3",
                    "lattice": "square",
                    "reference": {"tc_k": 100.0, "uncertainty": {"kind": "bootstrap"}},
                },
            ],
        },
    )
    pin(lock)
    _z2_provenance(tmp_path)
    result = run(tmp_path, refs.scan_z2_panel)
    assert result.errors == []
    res = by_id(result)
    mca = res["reference:z2_soc_tc_panel:CrI3/MCA"]
    assert mca.certified and mca.facets["method"] == "DFT-PBE-SOC"
    # The MAE fields come from C2DB, not from the Tc article the lock cites.
    assert mca.facets["source"] == "C2DB, https://c2db.fysik.dtu.dk/material/2CrI3-1; doi:10.1088/2053-1583/ab2c43"
    assert "PhysRevResearch" not in mca.facets["source"]
    assert mca.facets["class"] == "2d-magnets" and mca.facets["structure"] == "honeycomb"
    assert "mae_xz_mev_per_cell -1.708" in mca.note
    # The envelope kind records the Tiwari et al. Heisenberg estimates, an accepted method.
    tc = res["reference:z2_soc_tc_panel:CrI3/T_c"]
    assert tc.facets["method"] == refs.Z2_TC_METHOD == "Heisenberg-fit-published"
    assert tc.certified and tc.certification == "cited Heisenberg-fit-published"
    assert "rnsw 21.4" in tc.note and "envelope [21.4, 41.3] K" in tc.note
    # Any other uncertainty kind is taken as the method as written and does not certify.
    other = res["reference:z2_soc_tc_panel:Z3/T_c"]
    assert other.facets["method"] == "bootstrap"
    assert not other.certified and "not an accepted reference method" in other.certification
    # Exchange fields are now properties; the lock records no method for them.
    exchange = res["reference:z2_soc_tc_panel:CrI3/exchange_J"]
    assert exchange.note.startswith("exchange_mev 2.05")
    assert not exchange.certified and exchange.certification == "no reference method recorded"
    anisotropy = res["reference:z2_soc_tc_panel:CrI3/exchange_anisotropy"]
    assert not anisotropy.certified and anisotropy.certification == "no reference method recorded"
    assert "method" not in exchange.facets and "method" not in anisotropy.facets
    assert not any(u.startswith("data/candidates/z2_soc_tc_panel.lock.json:") for u in result.unmapped)
    assert "unresolved:data/candidates/z2_soc_tc_panel.lock.json:X2Y2/tc_k" in result.unmapped
    assert (
        "unresolved:data/candidates/z2_soc_tc_panel.lock.json:X2Y2/mae_xz_mev_per_cell/mae_yz_mev_per_cell"
        in result.unmapped
    )
    assert len(result.resources) == 5


def test_z3_panel(tmp_path: Path) -> None:
    doc = {
        "schema": "lupine.z3.adsorption_reference_panel.v1",
        "reference_provenance": {
            "dataset": "CatBench BM_dataset adsorption benchmark",
            "dataset_doi": "10.5281/zenodo.17157086",
            "theory": "VASP 5.4.4 DFT(PBE) with D2 reparameterized for metals",
        },
        "candidates": [
            {
                "candidate_id": "biomass_ni_mol1",
                "adsorbate_formula": "C17H20O6",
                "surface_element": "Ni",
                "surface_facet": "fcc(111)",
                "split": "confirmatory_test",
                "reference": {"adsorption_energy_ev": -2.86, "uncertainty_ev": 3e-05, "scope_note": "x"},
            }
        ],
    }
    lock = write_json(tmp_path, "data/candidates/z3_catbench_bm_adsorption.lock.json", doc)
    pin(lock)
    result = run(tmp_path, refs.scan_z3_panel)
    assert result.errors == []
    res = by_id(result)
    pair = res["reference:z3_catbench_bm_adsorption:biomass_ni_mol1"]
    assert pair.certified and pair.facets["method"] == "VASP-PBE+D2"
    assert pair.facets["property"] == "E_ads" and pair.facets["class"] == "adsorbate-surfaces"
    assert pair.facets["structure"] == "fcc(111)"
    # Without a DOI the same panel does not certify.
    doc["reference_provenance"].pop("dataset_doi")
    lock = write_json(tmp_path, "data/candidates/z3_catbench_bm_adsorption.lock.json", doc)
    pin(lock)
    uncited = by_id(run(tmp_path, refs.scan_z3_panel))["reference:z3_catbench_bm_adsorption:biomass_ni_mol1"]
    assert not uncited.certified and uncited.certification == "no citation"


# ---------------------------------------------------------------------------
# published_reference blocks
# ---------------------------------------------------------------------------


def test_published_reference_blocks_dedupe(tmp_path: Path) -> None:
    block = {"Cu": {"C11": 169.0, "C44": 75.3}}
    write_json(tmp_path, "data/mlip_benchmarks/gpu_x/a_results.json", {"published_reference": block})
    write_json(
        tmp_path,
        "replication/error-geometry/data/anchors/b_results.json",
        {"published_reference": {"Cu": {"C11": 170.0, "C44": 75.3, "Q9": 1.0}}},
    )
    write_json(tmp_path, "data/mlip_benchmarks/gpu_x/c_results.json", {"results": []})
    result = run(tmp_path, refs.scan_published_reference)
    assert result.errors == []
    res = by_id(result)
    c44 = res["reference:published_reference_cij:Cu/C44"]
    assert not c44.certified and c44.certification == refs.PUBLISHED_CERTIFICATION
    assert c44.count == 2 and len(c44.lineage["files"]) == 2
    assert "conflicting" in res["reference:published_reference_cij:Cu/C11"].note
    assert "replication/error-geometry/data/anchors/b_results.json:Q9" in result.unmapped
    assert len(result.resources) == 2


# ---------------------------------------------------------------------------
# REFERENCE_C_GPA (replication/error-geometry/references.py, parsed with ast)
# ---------------------------------------------------------------------------

EG_FILE = "replication/error-geometry/references.py"
EG_CITATION = (
    "Single-crystal elastic constants in GPa, experimental (Author & Other 1971 lineage; "
    "Cr from the 350/67.8/100 experimental compilation)."
)

# Every top-level statement before the table would fail or leave a trace if
# the module were imported or executed.
EG_MODULE = f'''"""Frozen experimental reference data for a test kit.

{EG_CITATION}
"""
import lupine_test_module_that_does_not_exist
from pathlib import Path

Path(__file__).with_name("EXECUTED").write_text("executed")
raise SystemExit("references.py must never be executed")

REFERENCE_C_GPA = {{
    "Cu": (169.0, 122.0, 75.3),
    "Cr": (350.0, 67.0, 100.8),
    "Ta": (266.3, 158.2, None),
}}

FCC = {{"Cu"}}
BCC = {{"Cr", "Ta"}}
'''


def test_error_geometry_table_is_parsed_never_executed(tmp_path: Path) -> None:
    path = write_text(tmp_path, EG_FILE, EG_MODULE)
    write_json(
        tmp_path,
        "data/mlip_benchmarks/gpu_x/a_results.json",
        {"published_reference": {"Cu": {"C11": 169.0, "C12": 120.0}}},
    )
    result = run(tmp_path, refs.scan_error_geometry_reference)
    assert result.errors == []
    # Nothing ran: no marker file, no import attempted.
    assert not path.with_name("EXECUTED").exists()
    assert "lupine_test_module_that_does_not_exist" not in sys.modules
    res = by_id(result)
    assert sorted(res) == [
        f"reference:error_geometry_reference_c:{el}/{p}"
        for el, p in (
            ("Cr", "C11"),
            ("Cr", "C12"),
            ("Cr", "C44"),
            ("Cu", "C11"),
            ("Cu", "C12"),
            ("Cu", "C44"),
            ("Ta", "C11"),
            ("Ta", "C12"),
        )
    ]
    cu = res["reference:error_geometry_reference_c:Cu/C11"]
    assert cu.kind == "reference" and cu.path == EG_FILE
    assert cu.facets == {
        "class": "metals-fcc",
        "family": "error_geometry_reference_c",
        "material": "Cu",
        "method": "experiment",
        "property": "C11",
        "source": EG_CITATION,
        "structure": "fcc",
    }
    # Lineage-level citation only: recorded, never certified.
    assert not cu.certified
    assert cu.certification == refs.ERROR_GEOMETRY_CERTIFICATION
    assert cu.certification == "lineage-level citation only (module docstring), no per-value source"
    assert cu.lineage["pointer"] == "/REFERENCE_C_GPA/Cu/0"
    assert cu.lineage["sha256"] == "sha256:" + hashlib.sha256(path.read_bytes()).hexdigest()
    assert cu.lineage["line"] == 12
    # The published_reference_cij comparison is stated per value.
    assert cu.note == (
        "value 169.0 GPa; identical to published_reference_cij (1 MLIP result file(s)): one shared source"
    )
    assert res["reference:error_geometry_reference_c:Cu/C12"].note.endswith(
        "differs from published_reference_cij (120.0)"
    )
    assert res["reference:error_geometry_reference_c:Cu/C44"].note == "value 75.3 GPa"
    assert res["reference:error_geometry_reference_c:Cu/C44"].lineage["pointer"] == "/REFERENCE_C_GPA/Cu/2"
    # Cr: the docstring's element figures are quoted; where they disagree with
    # the table, the reason says so.
    cr11 = res["reference:error_geometry_reference_c:Cr/C11"]
    assert cr11.certification == refs.ERROR_GEOMETRY_CERTIFICATION
    assert "docstring: 'Cr from the 350/67.8/100 experimental compilation'" in cr11.note
    cr12 = res["reference:error_geometry_reference_c:Cr/C12"]
    assert not cr12.certified
    assert cr12.certification == (
        refs.ERROR_GEOMETRY_CERTIFICATION + "; the docstring gives Cr C12 as 67.8, the table holds 67.0"
    )
    assert res["reference:error_geometry_reference_c:Cr/C44"].certification.endswith(
        "the docstring gives Cr C44 as 100, the table holds 100.8"
    )
    assert cr12.facets["structure"] == "bcc" and cr12.facets["class"] == "metals-bcc"
    # A null cell is a gap, not a resource.
    assert result.unmapped == [f"unresolved:{EG_FILE}:Ta/C44"]
    assert not any(r.certified for r in result.resources)


def test_error_geometry_labelled_entries_and_inline_citations(tmp_path: Path) -> None:
    write_text(
        tmp_path,
        EG_FILE,
        '"""Experimental single-crystal elastic constants in GPa."""\n'
        "\n"
        "REFERENCE_C_GPA = {\n"
        '    "Ni": {"C11": 247.0, "C44": 122.0, "Zeta": 1.0},  # Doe & Roe 2001, Table 2\n'
        '    "Al": (107.0, 60.9, 28.3),  # noqa: E501\n'
        '    "Cu": (169.0, 122.0, 75.3),  # approx. value\n'
        '    "Xx": (1.0, 2.0),\n'
        "}\n",
    )
    result = run(tmp_path, refs.scan_error_geometry_reference)
    assert result.errors == [
        f"{EG_FILE}: REFERENCE_C_GPA['Xx'] is not a (C11, C12, C44) tuple or a labelled dict"
    ]
    res = by_id(result)
    assert sorted(res) == [
        "reference:error_geometry_reference_c:Al/C11",
        "reference:error_geometry_reference_c:Al/C12",
        "reference:error_geometry_reference_c:Al/C44",
        "reference:error_geometry_reference_c:Cu/C11",
        "reference:error_geometry_reference_c:Cu/C12",
        "reference:error_geometry_reference_c:Cu/C44",
        "reference:error_geometry_reference_c:Ni/C11",
        "reference:error_geometry_reference_c:Ni/C44",
    ]
    # An inline comment on the entry is a per-entry citation: it certifies.
    ni = res["reference:error_geometry_reference_c:Ni/C11"]
    assert ni.certified and ni.certification == "cited experiment"
    assert ni.facets["source"] == "Doe & Roe 2001, Table 2"
    assert ni.lineage["pointer"] == "/REFERENCE_C_GPA/Ni/C11"
    assert "inline comment: Doe & Roe 2001, Table 2" in ni.note
    # No structure sets: classified by element, no structure facet.
    assert ni.facets["class"] == "metals-fcc" and "structure" not in ni.facets
    # A tool directive is not a citation, and the docstring cites nothing.
    al = res["reference:error_geometry_reference_c:Al/C11"]
    assert not al.certified and al.certification == "no citation"
    assert "source" not in al.facets
    assert f"{EG_FILE}:Zeta" in result.unmapped
    # A remark that is not a DOI or an author-year does not certify.
    cu = res["reference:error_geometry_reference_c:Cu/C11"]
    assert not cu.certified
    assert cu.certification == "inline comment is not a citation (no DOI or author-year)"


def test_error_geometry_method_only_when_the_module_says_experimental(tmp_path: Path) -> None:
    write_text(
        tmp_path,
        EG_FILE,
        '"""Elastic constants in GPa (Author 1999 compilation)."""\n'
        'REFERENCE_C_GPA = {"Cu": (169.0, 122.0, 75.3)}\n',
    )
    result = run(tmp_path, refs.scan_error_geometry_reference)
    cu = by_id(result)["reference:error_geometry_reference_c:Cu/C11"]
    assert "method" not in cu.facets
    assert not cu.certified and cu.certification == refs.ERROR_GEOMETRY_CERTIFICATION
    assert cu.facets["source"] == "Elastic constants in GPa (Author 1999 compilation)."


@pytest.mark.parametrize(
    ("text", "error"),
    [
        (None, f"missing reference family file {EG_FILE}"),
        ("REFERENCE_C_GPA = {\n", f"{EG_FILE}: cannot parse Python (SyntaxError"),
        (
            "OTHER = {}\n",
            f"{EG_FILE}: expected one module-level dict literal REFERENCE_C_GPA, found 0 assignments",
        ),
        (
            "REFERENCE_C_GPA = dict(Cu=(1.0, 2.0, 3.0))\n",
            f"{EG_FILE}: expected one module-level dict literal REFERENCE_C_GPA, found a non-literal value",
        ),
        (
            'REFERENCE_C_GPA = {"Cu": (169.0, 122.0, 75.3)}\nREFERENCE_C_GPA = {}\n',
            f"{EG_FILE}: expected one module-level dict literal REFERENCE_C_GPA, found 2 assignments",
        ),
        (
            'REFERENCE_C_GPA = {"Cu": (169.0, 122.0, C44_CU)}\n',
            f"{EG_FILE}: REFERENCE_C_GPA entry not a literal at line 1",
        ),
    ],
)
def test_error_geometry_malformed_modules_are_errors(tmp_path: Path, text: str | None, error: str) -> None:
    if text is not None:
        write_text(tmp_path, EG_FILE, text)
    result = run(tmp_path, refs.scan_error_geometry_reference)
    assert result.resources == []
    assert len(result.errors) == 1 and result.errors[0].startswith(error)


def test_error_geometry_scan_is_deterministic(tmp_path: Path) -> None:
    write_text(tmp_path, EG_FILE, EG_MODULE)
    first = refs.scan(SourceSet(rhizo=tmp_path))
    second = refs.scan(SourceSet(rhizo=tmp_path))
    eg_first = [r.to_dict() for r in first.resources if r.facets["family"] == "error_geometry_reference_c"]
    eg_second = [r.to_dict() for r in second.resources if r.facets["family"] == "error_geometry_reference_c"]
    assert eg_first == eg_second and len(eg_first) == 8
    assert [r["id"] for r in eg_first] == sorted(r["id"] for r in eg_first)
    assert not any(EG_FILE in e for e in first.errors)
    assert EG_FILE in first.scanned
    assert not (tmp_path / "replication/error-geometry/EXECUTED").exists()


# ---------------------------------------------------------------------------
# Whole-adapter behaviour
# ---------------------------------------------------------------------------


def test_scan_without_root() -> None:
    result = refs.scan(SourceSet(rhizo=None))
    assert result.resources == [] and result.errors


def test_scan_is_deterministic_and_reports_missing_families(tmp_path: Path) -> None:
    write_json(
        tmp_path,
        "data/y_matrix_targets/eos.json",
        {"entries": [y_entry("Ag", "fcc", "bulk_modulus_0K_extrapolated", 110.9, "experiment")]},
    )
    first = refs.scan(SourceSet(rhizo=tmp_path))
    second = refs.scan(SourceSet(rhizo=tmp_path))
    assert [r.to_dict() for r in first.resources] == [r.to_dict() for r in second.resources]
    assert first.errors == second.errors and first.unmapped == second.unmapped
    assert len(first.resources) == 1
    missing = {e for e in first.errors if e.startswith("missing reference family file")}
    assert "missing reference family file data/candidates/kinetics_targets.json" in missing
    assert "missing reference family file nist_benchmark.csv" in missing
    assert "missing reference family file replication/error-geometry/references.py" in missing
    for resource in first.resources:
        assert resource.kind == "reference"
        assert not Path(resource.path).is_absolute()
    # Through the catalog the adapter's errors are reported, never raised.
    catalog = build_catalog(SourceSet(rhizo=tmp_path), modules=("references",))
    assert catalog.counts() == {"reference": 1}
    assert catalog.adapter_report["references"]["errors"]


# ---------------------------------------------------------------------------
# Real data
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT is not set")
def test_real_rhizo_reference_catalog() -> None:
    sources = SourceSet(rhizo=Path(str(RHIZO_ENV)))
    result = refs.scan(sources)
    assert result.errors == []
    assert all(r.kind == "reference" for r in result.resources)
    assert len({r.id for r in result.resources}) == len(result.resources)
    certified = [r for r in result.resources if r.certified]
    assert len(certified) >= 200

    def query(prop: str, **facets: str) -> list[Resource]:
        return [
            r
            for r in result.resources
            if r.facets.get("property") == prop and all(r.facets.get(k) == v for k, v in facets.items())
        ]

    cu_c11 = query("C11", material="Cu")
    assert cu_c11, "Cu C11 reference values exist on disk"
    assert not any(r.certified for r in cu_c11), "Cu C11 is uncited per value everywhere"
    cu_a0 = query("a0", material="Cu")
    assert any(r.certified and r.facets.get("method") == "experiment" for r in cu_a0)
    li = [r for r in query("E_mig", **{"class": "li-ion-conductors"}) if r.certified]
    assert len(li) >= 30
    assert {r.facets["method"] for r in li} == {"CI-NEB-PBE"}
    assert len({r.facets["material"] for r in li}) >= 30
    mca = [r for r in query("MCA", **{"class": "2d-magnets"}) if r.certified]
    assert len(mca) >= 5
    ads = [r for r in query("E_ads", **{"class": "adsorbate-surfaces"}) if r.certified]
    assert len(ads) >= 20
    families = {r.facets["family"] for r in result.resources}
    assert {
        "y_matrix_targets",
        "round1_targets",
        "round3_targets",
        "round4_references",
        "kinetics_targets",
        "nist_populated_all",
        "nist_benchmark",
        "z1_nebdft2k_barriers",
        "z2_soc_tc_panel",
        "z3_catbench_bm_adsorption",
        "published_reference_cij",
        "error_geometry_reference_c",
    } <= families
    for family in (
        "nist_populated_all",
        "nist_benchmark",
        "published_reference_cij",
        "error_geometry_reference_c",
    ):
        assert not any(r.certified for r in result.resources if r.facets["family"] == family)

    # REFERENCE_C_GPA: 15 elements x (C11, C12, C44), experimental, lineage-cited only,
    # value-identical to the published_reference_cij blocks.
    eg = [r for r in result.resources if r.facets["family"] == "error_geometry_reference_c"]
    assert len(eg) == 45
    assert len({r.facets["material"] for r in eg}) == 15
    assert {r.facets["property"] for r in eg} == {"C11", "C12", "C44"}
    assert {r.facets["method"] for r in eg} == {"experiment"}
    assert all(r.certification.startswith(refs.ERROR_GEOMETRY_CERTIFICATION) for r in eg)
    assert {r.facets["source"] for r in eg} == {
        (
            "Single-crystal elastic constants in GPa, experimental (Simmons & Wang 1971 lineage; "
            "Cr from the 350/67.8/100 experimental compilation)."
        )
    }
    assert sum(r.facets["structure"] == "fcc" for r in eg) == 24
    assert sum(r.facets["structure"] == "bcc" for r in eg) == 21
    assert all("identical to published_reference_cij (5 MLIP result file(s))" in r.note for r in eg)
    published = {
        (r.facets["material"], r.facets["property"]): r.note.split(";")[0]
        for r in result.resources
        if r.facets["family"] == "published_reference_cij"
    }
    assert {(r.facets["material"], r.facets["property"]): r.note.split(";")[0] for r in eg} == published
    # The docstring's Cr figures (350/67.8/100) disagree with the table's 67.0 and 100.8.
    mismatched = sorted(r.id for r in eg if "the docstring gives" in r.certification)
    assert mismatched == [
        "reference:error_geometry_reference_c:Cr/C12",
        "reference:error_geometry_reference_c:Cr/C44",
    ]

    # Kinetics: the five experimental charged-vacancy hops certify as E_mig;
    # the derived Schottky enthalpies (kind 'other') do not.
    kin = [r for r in result.resources if r.facets["family"] == "kinetics_targets"]
    assert len(kin) == 36
    hops = [r for r in kin if r.facets["property"] == "E_mig" and r.certified]
    assert sorted(r.facets["material"] for r in hops) == ["LiBr", "LiCl", "LiF", "LiI", "NaCl"]
    assert {r.facets["method"] for r in hops} == {"experiment"}
    schottky = [r for r in kin if r.facets["property"] == "E_schottky"]
    assert len(schottky) == 5 and not any(r.certified for r in schottky)

    # Z2: seven 2D magnets; T_c certifies as Heisenberg-fit-published, the
    # exchange fields are recorded without a method and do not certify.
    z2 = [r for r in result.resources if r.facets["family"] == "z2_soc_tc_panel"]
    assert len(z2) == 28
    tc = [r for r in z2 if r.facets["property"] == "T_c"]
    assert len(tc) == 7 and all(r.certified for r in tc)
    assert {r.facets["method"] for r in tc} == {"Heisenberg-fit-published"}
    for prop in ("exchange_J", "exchange_anisotropy"):
        rows = [r for r in z2 if r.facets["property"] == prop]
        assert len(rows) == 7 and not any(r.certified for r in rows)
    for resource in result.resources:
        assert not Path(resource.path).is_absolute()
        if "class" in resource.facets:
            assert resource.facets["class"] in refs.facets.CLASSES
