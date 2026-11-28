"""Tests for the capability, model and gate adapter (tools/solvability/catalog/capabilities.py).

Unit tests build a miniature Rhizo tree under tmp_path (a fake statics
package, cell-runner rows, a backend catalog, campaign manifests and the
discovery-gate registries) and check that capabilities are derived from code
constants, that certification is fail-closed (untested, archived, mock-only,
gated or unpinned resources are never certified) and that gate licenses
honour program overrides. The real-data test runs only when
LUPINE_RHIZO_ROOT names a lupine-rhizo checkout.
"""

from __future__ import annotations

import json
import os
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.catalog import Catalog, ScanResult  # noqa: E402
from tools.solvability.catalog import capabilities as caps  # noqa: E402
from tools.solvability.model import MET, UNCERTIFIED, UNMET, Requirement, Resource  # noqa: E402
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")


# ---------------------------------------------------------------------------
# Fixture tree
# ---------------------------------------------------------------------------


def write_text(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def write_json(root: Path, rel: str, doc: Any) -> Path:
    return write_text(root, rel, json.dumps(doc, indent=1, sort_keys=True))


STATICS = "python/lupine_distill/statics"


def write_statics(root: Path) -> None:
    write_text(
        root,
        f"{STATICS}/__init__.py",
        "from lupine_distill.statics.structures import SUPPORTED_STRUCTURE_TYPES\n"
        "from lupine_distill.statics.elastic import compute_cubic_elastic_constants\n"
        "from lupine_distill.statics.calculations import compute_lattice, compute_formation_enthalpy\n"
        "from lupine_distill.statics.surfaces import SUPPORTED_SURFACES, compute_surface_energies\n"
        "from lupine_distill.statics.defects import compute_schottky_formation, compute_ghost\n",
    )
    write_text(
        root,
        f"{STATICS}/structures.py",
        "from typing import Final\n"
        'SUPPORTED_STRUCTURE_TYPES: Final[tuple[str, ...]] = ("fcc", "bcc", "rocksalt", "b2")\n'
        '_ELEMENTAL_TYPES: Final[frozenset[str]] = frozenset({"fcc", "bcc"})\n',
    )
    write_text(
        root,
        f"{STATICS}/elastic.py",
        "class CubicElasticResult:\n"
        "    def to_dict(self):\n"
        '        values = {"c11_gpa": 1.0, "c12_gpa": 2.0, "c44_gpa": 3.0, "n_atoms_cell": 4}\n'
        "        return values\n\n\n"
        "def compute_cubic_elastic_constants(calculator, formula, structure_type, a0)"
        " -> CubicElasticResult:\n"
        "    return CubicElasticResult()\n",
    )
    write_text(
        root,
        f"{STATICS}/results.py",
        "class LatticeResult:\n"
        "    def to_dict(self):\n"
        '        values = {"a0_angstrom": 1.0, "b0_gpa": 2.0, "e0_ev_per_atom": 3.0}\n'
        "        return values\n",
    )
    write_text(
        root,
        f"{STATICS}/calculations.py",
        "from lupine_distill.statics.results import LatticeResult\n\n\n"
        "def compute_lattice(calculator, formula, structure_type) -> LatticeResult:\n"
        "    return LatticeResult()\n\n\n"
        "def compute_formation_enthalpy(calculator, formula, structure_type):\n"
        "    counts = {}\n"
        "    if len(counts) < 2:\n"
        "        raise ValueError('needs a compound')\n",
    )
    write_text(
        root,
        f"{STATICS}/surfaces.py",
        'SUPPORTED_SURFACES = {"fcc": ("100", "111")}\n\n\n'
        "def compute_surface_energies(calculator, formula, structure_type, a0):\n"
        "    return ()\n",
    )
    write_text(
        root,
        f"{STATICS}/defects.py",
        'from typing import Final\n_SCHOTTKY_TYPES: Final[frozenset[str]] = frozenset({"rocksalt"})\n\n\n'
        "def compute_schottky_formation(calculator, formula, structure_type, a0):\n"
        "    return None\n",
    )
    write_text(
        root,
        "python/tests/test_statics.py",
        "from lupine_distill.statics import compute_cubic_elastic_constants, compute_surface_energies\n"
        "from lupine_distill.statics import compute_schottky_formation, compute_formation_enthalpy\n",
    )


def write_phonon_gap(root: Path) -> None:
    write_text(root, "archive/2026-01-01/old/phonon_sentinel.py", "# archived\n")
    write_text(root, "python/lupine_distill/suite.py", 'BENCHMARK_SUITE = ("static_energy", "phonon_dos")\n')
    write_text(
        root, "python/lupine_distill/backends/mock.py", 'TABLE = {"phonon_dos": {"max_freq_thz": 1.0}}\n'
    )
    write_text(root, "python/lupine_distill/backends/lammps.py", "TABLE = {}\n")


def write_cell_runner(root: Path) -> None:
    write_text(
        root,
        "python/lupine_distill/fixture_contract.py",
        'ROW_IDS = ("adsorption_energy", "energy_volume", "forces", "mystery_row")\n\n\n'
        "def adsorption_energy_prediction(record, calc, row_spec):\n"
        "    return {}\n",
    )
    write_text(
        root,
        "gcp/mlip-cell-runner/mlip_cell_runner.py",
        "from lupine_distill.fixture_contract import run_row, select_row\n"
        "from z1_barrier import BARRIER_ROW_ID, run_barrier_row\n"
        "from z1_sparse_dft import SPARSE_DFT_ROW_ID\n",
    )
    write_text(root, "gcp/mlip-cell-runner/z1_barrier.py", 'BARRIER_ROW_ID = "barrier"\n')
    write_text(
        root,
        "gcp/mlip-cell-runner/z1_sparse_dft.py",
        'SPARSE_DFT_ROW_ID = "sparse_dft_barrier"\n'
        'FROZEN_GPAW_PARAMS = {"mode": "fd", "xc": "PBE", "h": 0.18, "kpts": (2, 2, 2), "txt": None}\n\n\n'
        "def make():\n"
        "    from gpaw import GPAW\n"
        "    return GPAW(**FROZEN_GPAW_PARAMS)\n",
    )
    write_text(root, "gcp/sparse-dft-pilot/Dockerfile", "RUN pip install ase==3.29.0 gpaw==26.7.0\n")
    write_text(
        root,
        "gcp/mlip-cell-runner/z2_soc_tc.py",
        'SOC_TC_ROW_ID = "soc_tc"\n\n\n'
        "def derive_spin_observables(material, fm, afm):\n"
        '    return {"mae_xz_mev_per_cell": 1.0, "tc_k": 2.0, "exchange_mev": 3.0, "easy_axis": "x"}\n\n\n'
        "def band_energy(calc):\n"
        "    from gpaw.spinorbit import soc_eigenstates\n"
        "    return soc_eigenstates(calc)\n",
    )
    write_text(root, "gcp/mlip-cell-runner/Dockerfile.z2", "RUN python3 -m pip install gpaw==26.7.0\n")
    write_text(
        root,
        "gcp/mlip-cell-runner/test_runner_rows.py",
        "import mlip_cell_runner\nimport z1_sparse_dft\n"
        'from lupine_distill.fixture_contract import run_row\nrun_row("adsorption_energy", {}, None)\n',
    )


def write_models(root: Path) -> None:
    write_json(
        root,
        "gcp/mlip-cell-runner/backend_catalog.json",
        {
            "schema": "lupine.mlip.backend_catalog.v1",
            "backends": [
                {
                    "mlip_id": "chgnet",
                    "label": "CHGNet",
                    "target_job": "mlip-cell-chgnet",
                    "local_windows": {"status": "supported", "reason": "verified"},
                    "notes": "Fastest first canary.",
                },
                {
                    "mlip_id": "m3gnet",
                    "label": "M3GNet",
                    "target_job": "mlip-cell-m3gnet",
                    "local_windows": {"status": "blocked", "reason": "Linux-only wheel."},
                    "notes": "MatGL backend.",
                },
                {
                    "mlip_id": "orb-v3",
                    "label": "ORB v3",
                    "target_job": "mlip-cell-orb",
                    "local_windows": {"status": "heavy", "reason": "separate torch stack"},
                    "notes": "Heavier stack.",
                },
                {
                    "mlip_id": "uma-s-1p1",
                    "label": "UMA small",
                    "target_job": "mlip-cell-uma",
                    "local_windows": {"status": "cloud-first", "reason": "isolated image"},
                    "notes": "Image wiring is verified. The gated repo returned 403 until access is granted.",
                },
                {
                    "mlip_id": "mystery-net",
                    "label": "Unknown",
                    "target_job": "mlip-cell-mystery",
                    "notes": "",
                },
            ],
        },
    )
    write_text(
        root,
        "python/scripts/run_y_matrix_statics.py",
        'MODEL_REGISTRY: dict = {\n    "chgnet": None,\n    "mace-mp-small": None,\n}\n',
    )
    write_json(
        root,
        "campaigns/v1/a.campaign-manifest.v1.json",
        {
            "campaign_id": "test.campaign.a",
            "available_models": [
                {"model_id": "chgnet", "version": "chgnet 0.4.2", "artifact_hash": "sha256:" + "ab" * 32},
                {
                    "model_id": "mace-mp-small",
                    "version": "mace small",
                    "artifact_hash": "sha256:" + "cd" * 32,
                },
            ],
            "exclusions": [{"subject": "uma-family", "disposition": "excluded", "rationale": "gated"}],
        },
    )
    write_json(
        root,
        "data/mlip_benchmarks/evidence_campaigns/race.json",
        {
            "campaign_id": "race-v1",
            "mlips": [
                {"mlip_id": "chgnet", "enabled": True},
                {
                    "mlip_id": "m3gnet",
                    "enabled": False,
                    "blocked_reason": "Hold until an import canary passes.",
                },
            ],
        },
    )


def threshold_entry(n: int) -> dict:
    return {
        "flag": 0.01,
        "refuse": 0.02,
        "flag_percentile": 75.0,
        "refuse_percentile": 95.0,
        "n_samples": n,
        "source": "p75/p95 over an absolute local path that must never be copied",
    }


def write_gates(root: Path) -> None:
    write_json(
        root,
        "data/discovery_gates/thresholds.v2.json",
        {
            "schema": "lupine.discovery_gates.thresholds.v2",
            "per_class": {"metals-hcp": {"per_property": {"a0": threshold_entry(5)}}},
        },
    )
    write_json(
        root,
        "data/discovery_gates/thresholds.v3.json",
        {
            "schema": "lupine.discovery_gates.thresholds.v3",
            "dispersion_metric": {"version": "floored-v1"},
            "per_class": {
                "metals-bcc": {
                    "per_property": {
                        "a0": threshold_entry(7),
                        "c44": threshold_entry(7),
                        "zz": threshold_entry(7),
                    }
                },
                "perovskites": {
                    "status": "provisional/in-sample: no claim gates on v3",
                    "per_property": {"a0": threshold_entry(5)},
                },
            },
            "classes_without_thresholds": {"covalent-intermetallic": "only 3 material(s) < 5 required"},
        },
    )
    write_json(
        root,
        "data/discovery_gates/licenses.v1.json",
        {
            "schema": "lupine.discovery_gates.licenses.v1",
            "program_overrides": [
                {"property": "b0", "license_ceiling": "descriptive", "provenance": "errata 4"}
            ],
            "by_class": {
                "metals-bcc": {
                    "a0": {"status": "licensed", "rho": 0.89, "n": 7, "corpus_kind": "reference-bound"},
                    "b0": {"status": "licensed", "rho": 0.7, "n": 7, "corpus_kind": "reference-bound"},
                },
                "metals-fcc": {
                    "b0": {
                        "status": "anti-correlated",
                        "rho": -0.63,
                        "n": 9,
                        "corpus_kind": "reference-bound",
                    }
                },
            },
        },
    )


def write_misc(root: Path) -> None:
    write_text(
        root,
        "tools/mlip_md_local.py",
        "import argparse\nfrom ase.md.langevin import Langevin\nfrom ase.md.verlet import VelocityVerlet\n"
        "p = argparse.ArgumentParser()\n"
        'p.add_argument("--mode", choices=["relax", "nve", "langevin"], default="relax")\n'
        'p.add_argument("--crystal", choices=["fcc", "bcc"], default="fcc")\n',
    )
    write_text(
        root,
        "gcp/compute/property_recipes.py",
        "def _lattice_line(structure, lattice):\n"
        '    if structure.lower() in ("fcc", "bcc"):\n'
        '        return "x"\n'
        '    return "y"\n\n\n'
        'def _extract_lattice_constant(log):\n    return {"a0": 1.0}\n\n\n'
        'def _extract_surface(log):\n    return {"gamma_surf": 1.0}\n\n\n'
        "def _extract_sf(log):\n    return {}\n\n\n"
        "RECIPES = {\n"
        '    "lattice_constant": Recipe(\n'
        '        name="lattice_constant", property="a0", _extract=_extract_lattice_constant\n'
        '    ),\n'
        '    "surface_energy": Recipe(\n'
        '        name="surface_energy", property="gamma_surf", _extract=_extract_surface\n'
        '    ),\n'
        '    "stacking_fault": Recipe(name="stacking_fault", property="gamma_sf", _extract=_extract_sf),\n'
        "}\n",
    )
    write_text(
        root,
        "lean-spec/lakefile.toml",
        'name = "Pkg"\ndefaultTargets = ["Pkg", "Evidence"]\n\n'
        '[[lean_lib]]\nname = "Pkg"\n\n[[lean_lib]]\nname = "Evidence"\n',
    )
    write_text(root, ".github/workflows/lean-spec.yml", "jobs:\n  b:\n    steps:\n      - run: lake build\n")
    write_text(root, "tools/test_lean_links.py", 'LEAN = "lean-spec/Pkg.lean"\n')


@pytest.fixture()
def tree(tmp_path: Path) -> Path:
    write_statics(tmp_path)
    write_phonon_gap(tmp_path)
    write_cell_runner(tmp_path)
    write_models(tmp_path)
    write_gates(tmp_path)
    write_misc(tmp_path)
    return tmp_path


def scan(root: Path) -> ScanResult:
    return caps.scan(SourceSet(rhizo=root))


def by_id(result: ScanResult) -> dict[str, Resource]:
    return {r.id: r for r in result.resources}


def cap(result: ScanResult, cid: str) -> Resource:
    return by_id(result)[f"capability:capabilities:{cid}"]


def model(result: ScanResult, mid: str) -> Resource:
    return by_id(result)[f"model:capabilities:{mid}"]


# ---------------------------------------------------------------------------
# Contract
# ---------------------------------------------------------------------------


def test_no_rhizo_root_is_an_error_not_a_raise() -> None:
    result = caps.scan(SourceSet(rhizo=None))
    assert result.resources == []
    assert result.errors and "no Rhizo root" in result.errors[0]


def test_empty_tree_scans_cleanly(tmp_path: Path) -> None:
    result = scan(tmp_path)
    assert result.resources == []
    assert any("statics" in e for e in result.errors)


def test_ids_paths_and_determinism(tree: Path) -> None:
    first, second = scan(tree), scan(tree)
    assert [r.to_dict() for r in first.resources] == [r.to_dict() for r in second.resources]
    assert first.unmapped == second.unmapped and first.scanned == second.scanned
    ids = [r.id for r in first.resources]
    assert len(ids) == len(set(ids))
    for resource in first.resources:
        assert resource.id.startswith(f"{resource.kind}:capabilities:")
        assert not resource.path.startswith("/") and ":" not in resource.path.split("/")[0]
        assert str(tree) not in json.dumps(resource.to_dict())
    assert all(not s.startswith("/") for s in first.scanned)


# ---------------------------------------------------------------------------
# Capabilities
# ---------------------------------------------------------------------------


def test_statics_capabilities_come_from_code_constants(tree: Path) -> None:
    result = scan(tree)
    elastic = cap(result, "calc.elastic.cubic")
    assert elastic.certified
    assert elastic.facet_values("structures") == ["b2", "bcc", "fcc", "rocksalt"]
    assert elastic.facet_values("properties") == ["C11", "C12", "C44"]
    assert elastic.path == f"{STATICS}/elastic.py"

    surface = cap(result, "calc.surface")
    assert surface.certified
    assert surface.facet_values("structures") == ["fcc"]
    assert surface.facet_values("properties") == ["gamma_100", "gamma_111"]
    assert surface.facet_values("surfaces") == ["fcc:100", "fcc:111"]

    assert cap(result, "calc.schottky").facet_values("structures") == ["rocksalt"]
    # compounds = supported minus single-element types, because the calculator rejects < 2 elements
    assert cap(result, "calc.formation_enthalpy").facet_values("structures") == ["b2", "rocksalt"]


def test_untested_implementation_is_not_certified(tree: Path) -> None:
    result = scan(tree)
    lattice = cap(result, "calc.lattice")
    assert not lattice.certified
    assert "no test file references compute_lattice" in lattice.certification
    # result-dataclass fields add properties the facet table does not list (b0_gpa -> B0)
    assert set(lattice.facet_values("properties")) == {"a0", "E_coh", "B0"}


def test_exported_but_undefined_name_is_an_error(tree: Path) -> None:
    write_text(
        tree,
        f"{STATICS}/__init__.py",
        (tree / f"{STATICS}/__init__.py").read_text()
        + "from lupine_distill.statics.eos import compute_eos\n",
    )
    result = scan(tree)
    assert "capability:capabilities:calc.eos" not in by_id(result)


def test_phonon_is_visible_but_uncertified(tree: Path) -> None:
    phonon = cap(scan(tree), "calc.phonon")
    assert not phonon.certified
    assert phonon.certification.startswith("archived only (archive/2026-01-01/old/phonon_sentinel.py)")
    assert "served only by the mock backend" in phonon.certification
    assert phonon.facet_values("properties") == ["omega_phonon"]


def test_phonon_absent_when_no_trace(tmp_path: Path) -> None:
    write_statics(tmp_path)
    assert "capability:capabilities:calc.phonon" not in by_id(scan(tmp_path))


def test_cell_runner_lanes(tree: Path) -> None:
    result = scan(tree)
    lane = cap(result, "lane.cloud.mlip_cells")
    assert lane.certified
    assert lane.facet_values("rows") == [
        "adsorption_energy",
        "barrier",
        "energy_volume",
        "forces",
        "mystery_row",
    ]
    assert lane.facet_values("properties") == ["E_ads", "E_mig", "energy", "forces"]
    assert "python/lupine_distill/fixture_contract.py:row:mystery_row" in result.unmapped

    ads = cap(result, "calc.adsorption.single_point")
    assert ads.certified and ads.facet_values("properties") == ["E_ads"]

    gpaw = cap(result, "dft.gpaw")
    assert gpaw.certified
    assert gpaw.facet_values("properties") == ["E_mig"]
    assert gpaw.lineage["image_pin"] == "gpaw==26.7.0"
    assert "mode=fd, xc=PBE" in gpaw.note

    soc = cap(result, "dft.gpaw.soc")
    assert not soc.certified  # no test references z2_soc_tc
    assert soc.facet_values("properties") == ["MCA", "T_c", "exchange_J"]
    # exchange_mev now maps to exchange_J (unit suffix removed), so it is not unmapped.
    assert "gcp/mlip-cell-runner/z2_soc_tc.py:exchange_mev" not in result.unmapped


def test_gpaw_without_image_pin_is_uncertified(tree: Path) -> None:
    (tree / "gcp/sparse-dft-pilot/Dockerfile").write_text("RUN pip install ase\n", encoding="utf-8")
    gpaw = cap(scan(tree), "dft.gpaw")
    assert not gpaw.certified and "no gpaw== pin" in gpaw.certification


def test_lammps_md_and_lean(tree: Path) -> None:
    result = scan(tree)
    lammps = cap(result, "lammps.classical")
    assert not lammps.certified  # no test references property_recipes
    assert lammps.facet_values("properties") == ["a0"]
    assert lammps.facet_values("structures") == ["bcc", "fcc"]
    assert lammps.facet_values("recipes") == ["lattice_constant", "surface_energy"]
    assert "stub (extract returns {}): stacking_fault" in lammps.note
    assert "gcp/compute/property_recipes.py:gamma_surf" in result.unmapped

    md = cap(result, "calc.md")
    assert not md.certified
    assert md.facet_values("modes") == ["langevin", "nve", "relax"]
    assert md.facet_values("structures") == ["bcc", "fcc"]

    lean = cap(result, "lean.build")
    assert lean.certified
    assert lean.facet_values("targets") == ["Evidence", "Pkg"]
    assert lean.lineage["ci_lake_build"] is True


# ---------------------------------------------------------------------------
# Models
# ---------------------------------------------------------------------------


def test_models_status_lanes_and_pins(tree: Path) -> None:
    result = scan(tree)
    chgnet = model(result, "chgnet")
    assert chgnet.certified
    assert chgnet.facets["status"] == "available"
    assert chgnet.facet_values("lanes") == ["cloud", "local"]
    assert chgnet.facets["pinned"] == "true"
    assert chgnet.lineage["artifact_hashes"] == ["sha256:" + "ab" * 32]
    assert chgnet.facet_values("features") == []

    small = model(result, "mace-mp-small")  # local registry + pinned, no cloud catalog entry
    assert small.certified and small.facet_values("lanes") == ["local"]
    assert small.path == "python/scripts/run_y_matrix_statics.py"

    uma = model(result, "uma-s-1p1")
    assert not uma.certified and uma.facets["status"] == "blocked"
    assert "HTTP 403" in uma.certification
    assert uma.facet_values("lanes") == []
    assert uma.facet_values("configured_lanes") == ["cloud"]
    assert uma.lineage["excluded_in"] == ["test.campaign.a"]

    m3gnet = model(result, "m3gnet")
    assert m3gnet.facets["status"] == "blocked" and not m3gnet.certified
    assert "import canary" in m3gnet.certification and "local_windows blocked" in m3gnet.certification

    orb = model(result, "orb-v3")
    assert orb.facets["status"] == "available"
    assert not orb.certified and "no campaigns/v1 manifest pins" in orb.certification

    assert "gcp/mlip-cell-runner/backend_catalog.json:mystery-net" in result.unmapped
    assert "capability:capabilities:model.spin_aware" not in by_id(result)


def test_model_features_only_from_catalog_text(tree: Path) -> None:
    catalog = json.loads((tree / "gcp/mlip-cell-runner/backend_catalog.json").read_text())
    catalog["backends"][0]["notes"] = "Predicts magmoms alongside energies."
    write_json(tree, "gcp/mlip-cell-runner/backend_catalog.json", catalog)
    result = scan(tree)
    assert model(result, "chgnet").facet_values("features") == ["magmom"]
    spin = cap(result, "model.spin_aware")
    assert spin.certified and "chgnet" in spin.certification


def test_corrupt_catalog_is_recorded_and_others_survive(tree: Path) -> None:
    (tree / "gcp/mlip-cell-runner/backend_catalog.json").write_text("{not json", encoding="utf-8")
    result = scan(tree)
    assert any("backend_catalog.json: invalid JSON" in e for e in result.errors)
    assert model(result, "chgnet").facet_values("lanes") == ["local"]
    assert cap(result, "calc.elastic.cubic").certified


# ---------------------------------------------------------------------------
# Gates
# ---------------------------------------------------------------------------


def test_thresholds_use_newest_registry(tree: Path) -> None:
    result = scan(tree)
    gates = {r.id: r for r in result.resources if r.kind == "gate"}
    a0 = gates["gate:capabilities:thresholds/metals-bcc/a0"]
    assert a0.certified and a0.path == "data/discovery_gates/thresholds.v3.json"
    assert a0.facets == {
        "class": "metals-bcc",
        "family": "discovery_gates",
        "gate_type": "thresholds",
        "property": "a0",
        "status": "present",
    }
    assert a0.count == 7 and "flag 0.01, refuse 0.02" in a0.note
    assert "absolute local path" not in json.dumps(a0.to_dict())
    assert "gate:capabilities:thresholds/metals-bcc/C44" in gates
    assert not any("metals-hcp" in gid for gid in gates)  # v2 is superseded
    assert "data/discovery_gates/thresholds.v3.json:metals-bcc:zz" in result.unmapped
    perov = gates["gate:capabilities:thresholds/perovskites/a0"]
    assert not perov.certified and "provisional" in perov.certification
    assert not any("covalent-intermetallic" in gid for gid in gates)


def test_license_overrides_cap_but_never_erase(tree: Path) -> None:
    gates = {r.id: r for r in scan(tree).resources if r.kind == "gate"}
    assert gates["gate:capabilities:license/metals-bcc/a0"].facets["status"] == "licensed"
    capped = gates["gate:capabilities:license/metals-bcc/B0"]
    assert capped.facets["status"] == "descriptive"
    assert capped.facets["status_recorded"] == "licensed"
    assert "program override caps licensed at descriptive" in capped.note
    anti = gates["gate:capabilities:license/metals-fcc/B0"]
    assert anti.facets["status"] == "anti-correlated" and "status_recorded" not in anti.facets


# ---------------------------------------------------------------------------
# Through the resolver
# ---------------------------------------------------------------------------


def test_resolver_sees_the_adapter_output(tree: Path) -> None:
    sources = SourceSet(rhizo=tree)
    ctx = Context(catalog=Catalog(scan(tree).resources), sources=sources, policy={"compute_tiers": {}})

    def status(kind: str, spec: dict[str, Any]) -> str:
        return resolve(Requirement(id="r", kind=kind, spec=spec), ctx).status

    assert status("capability", {"capability": "calc.elastic.cubic", "structure": "rocksalt"}) == MET
    assert status("capability", {"capability": "calc.surface", "structure": "hcp"}) == UNMET
    assert status("capability", {"capability": "calc.phonon"}) == UNCERTIFIED
    assert status("capability", {"capability": "calc.lattice"}) == UNCERTIFIED
    assert status("model", {"models": ["chgnet", "mace-mp-small"]}) == MET
    assert status("model", {"model": "uma-s-1p1"}) == UNMET
    assert status("model", {"feature": "spin"}) == UNMET
    assert (
        status(
            "gate", {"need": "license", "class": "metals-bcc", "property": "a0", "min_license": "licensed"}
        )
        == MET
    )
    assert (
        status(
            "gate", {"need": "license", "class": "metals-bcc", "property": "B0", "min_license": "licensed"}
        )
        == UNMET
    )
    assert status("gate", {"need": "thresholds", "class": "metals-bcc", "property": "C44"}) == MET


# ---------------------------------------------------------------------------
# Real data
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT is not set")
def test_real_rhizo_capabilities_models_gates() -> None:
    root = Path(str(RHIZO_ENV))
    result = scan(root)
    assert result.errors == []
    resources = by_id(result)

    elastic = cap(result, "calc.elastic.cubic")
    assert elastic.certified
    assert {"fcc", "bcc", "rocksalt", "perovskite"} <= set(elastic.facet_values("structures"))

    phonon = [
        r for r in result.resources if r.kind == "capability" and r.matches("capability", "calc.phonon")
    ]
    assert not any(r.certified for r in phonon)

    soc = cap(result, "dft.gpaw.soc")
    assert {"MCA", "T_c"} <= set(soc.facet_values("properties"))

    uma = model(result, "uma-s-1p1")
    assert uma.facets["status"] == "blocked" and not uma.certified and "403" in uma.certification

    chgnet = model(result, "chgnet")
    assert chgnet.facets["status"] == "available" and chgnet.certified and chgnet.facets["pinned"] == "true"

    license_a0 = resources["gate:capabilities:license/metals-bcc/a0"]
    assert license_a0.facets["status"] == "licensed" and license_a0.certified

    # Known gaps stay gaps unless code appears.
    for gap in ("calc.elastic.noncubic", "calc.surface.hcp", "calc.defect.charged", "model.spin_aware"):
        assert f"capability:capabilities:{gap}" not in resources
