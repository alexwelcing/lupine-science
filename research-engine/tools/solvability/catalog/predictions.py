"""Prediction adapter: model outputs, reference-bound cells and campaign measurement rows.

Emits three resource kinds from the Rhizo tree:

* ``prediction``: one model output per (property, material, model[, arm]).
  Families: the Y-matrix statics runs (``data/y_matrix_runs/{Material}_{structure}_{model}.json``,
  ``lupine.statics_run.v1``), the elastic baseline summary, the per-class
  calibration corpus, the candidate campaign reports (rounds 1, 2-verify, 3
  and 4, the round-1 MEAM leg and the round-1 cloud SevenNet / ORB-v3 cells),
  the discovery-gate subject panels, the kinetics barrier panels, the
  Schottky and perovskite-vacancy defect panels, the Z1 per-path NEB barriers
  (float32 and float64 re-run), the Z3 adsorption energies, the GPU Ni-uplift
  IMMI sweeps, the Kimi cross-MLIP v7 import, the TensorNet MatPES elastic
  benchmark, the error-geometry replication kit (the MPtrj/OMat24 anchor trio
  ``replication/error-geometry/data/anchors/*_results.json`` and the eight
  MatPES ``data/cell_*.json`` cells), the A6 bridge force cells, the LAMMPS
  Ni EAM validation and the classical-potential NIST/KIM benchmark CSVs.
* ``bound``: a prediction the source file already pairs with a reference
  value (``bound/*.evidence.json`` with ``binding_report.json``, the class
  corpus perovskites, the campaign reports, Z1, Z3, the 3x3x3 kinetics panel,
  the IMMI and error-geometry anchor ``published_reference`` blocks, the
  LAMMPS validation and the NIST CSVs). This adapter never pairs values
  itself: the error-geometry MatPES cells carry no reference block (the kit
  pairs them with ``references.py`` in code), so they yield predictions only.
* ``measurement``: one resource per hash-chained ``measurements.jsonl`` row
  file under ``data/candidates`` (Z1, Z1 float64, Z2, Z3, round 4).

Certification is fail-closed. A prediction is certified only when it is a
finite model output with no recorded failure, no mock or synthetic backend,
no declared protocol deviation, and (where the source records one) a
matching artifact hash. Where the source applies the cubic Born screen to its
rows (the error-geometry kit), a Born-unstable row does not certify either;
the outcome is the ``born`` facet (``pass``/``fail``) as in the elastic
baseline. A bound cell additionally needs a reference method
in ``facets.CERTIFIED_REFERENCE_METHODS`` and a citation; observables the
source itself flags as different (charged vs neutral vacancy hops) never
certify. A measurement file is certified when every row parses, the
``previous_row_hash`` chain links and any sibling artifact manifest hash
matches. Every reason lands in ``certification``.

Source names go through ``facets.canonical_property`` and
``facets.canonical_model``; structural field names (``a0_angstrom``,
``b0_gpa``, ...) are translated by the explicit tables below to a source
name first. Anything the facet tables do not know is recorded in
``unmapped`` as ``<file>:<name>`` and never guessed.
"""

from __future__ import annotations

import csv
import json
import math
import re
from collections import Counter
from pathlib import Path
from typing import Any

from .. import facets as F  # noqa: N812 - the core modules' alias
from ..catalog import ScanResult
from ..lineage import load_json, sha256_file, sidecar_status
from ..model import Resource
from ..sources import SourceSet

NAME = "predictions"
SOURCE_MAX = 200

Y_MATRIX_RUNS = "data/y_matrix_runs"
STATICS_SCHEMA = "lupine.statics_run.v1"
EVIDENCE_SCHEMA = "lupine.mlip.calc_evidence.v1"
CANDIDATE_REPORTS: tuple[str, ...] = (
    "data/candidates/round1/report.json",
    "data/candidates/round2-verify/report.json",
    "data/candidates/round3/report.json",
)
ROUND1_TARGETS = "data/candidates/round1_targets.json"
SUBJECT_PANELS: tuple[str, ...] = (
    "data/discovery_gates/report.json",
    "data/climate_targets/halide_panel/report.json",
)
KINETICS_PANELS: tuple[str, ...] = (
    "data/kinetics/barrier_panel/report.json",
    "data/kinetics/barrier_panel_3x3x3/report.json",
)
NIST_FILES: tuple[tuple[str, str], ...] = (
    ("nist_benchmark.csv", "nist_benchmark"),
    ("distill/benchmarks/nist_populated_all.csv", "nist_populated_all"),
)

# Statics-run result blocks: (field in values, source property name).
STATICS_FIELDS: dict[str, tuple[tuple[str, str], ...]] = {
    "lattice": (("a0_angstrom", "a0"), ("cohesive_energy_ev_per_atom", "cohesive_energy")),
    # B0 and B0' come from the dedicated EOS fit (the evidence files use these),
    # not from the lattice block's own E(V) scan.
    "eos": (("b0_gpa", "B0"), ("b0_prime", "B0_prime")),
    "vacancy": (("vacancy_formation_ev", "vacancy_formation_energy"),),
    "sfe": (("sfe_mj_per_m2", "stacking_fault_energy"),),
    "formation": (("formation_enthalpy_ev_per_atom", "formation_enthalpy"),),
}
# Field names in result files that carry a unit suffix -> source property name.
FIELD_NAMES: dict[str, str] = {
    "a0_optimized": "a0",
    "a_opt": "a0",
    # The IMMI strain-energy harness derives C11 and C12 from this modulus,
    # so it is the Voigt (C11 + 2 C12) / 3 value, not an EOS fit.
    "bulk_modulus_GPa": "B0_Cij",
    "forward_barrier_ev": "migration_barrier",
    "schottky_pair_ev": "E_schottky_pair",
    "vacancy_formation_ev": "vacancy_formation_energy",
    "predicted_barrier_ev": "migration_barrier",
    "raw_adsorption_energy_ev": "adsorption_energy",
}
# Bookkeeping keys that are not observables (never recorded as unmapped).
NON_OBSERVABLE_KEYS: frozenset[str] = frozenset(
    {"wall_s", "wall_time_seconds", "elapsed_s", "fit", "elastic_probe_a_angstrom", "elastic_probe_scale"}
)
# Recorded reference kinds and theory strings, shared with the references
# adapter so a bound cell and its reference always certify alike.
KIND_METHODS = F.REFERENCE_KIND_METHODS
KIND_REASONS = F.REFERENCE_KIND_REASONS
THEORY_METHODS = F.REFERENCE_THEORY_METHODS
KIMI_CERTIFICATION = (
    "physically implausible elastic constants (e.g. Cu C11 446-560 GPa against an experimental value "
    "near 168 GPa; solvability data-inventory review); the import README keeps physical-instability flags"
)
CLOUD_FIXED_LATTICE = (
    "protocol deviation: cloud Cij strain a fixed builder-supplied lattice, not the model's relaxed cell; "
    "not claim-grade until the candidate_statics row lands (five_arch_dispersions.json, GAP-1)"
)
PUBLISHED_REFERENCE_UNCITED = "published_reference block has no per-value citation"
# Error-geometry replication kit (replication/error-geometry/README.md, frozen
# protocol): a0 relaxed by a parabolic E(eps) fit, then Cij by strain-energy
# finite strain at that a0 through harness.py; the Born screen is applied
# identically to every model. A file whose ``method`` does not start with the
# frozen protocol string is a declared deviation.
ERROR_GEOMETRY = "replication/error-geometry/data"
ERROR_GEOMETRY_PROTOCOL = "strain-energy, eps_max=0.5%"
# Row field -> source property name. harness.py derives C11 and C12 from the
# isotropic-strain modulus, so bulk_modulus_GPa equals (C11 + 2 C12) / 3: the
# Voigt value B0_Cij, not an EOS B0 (checked per row before it certifies).
# R2_* are fit diagnostics and elapsed_s is bookkeeping, not observables.
ERROR_GEOMETRY_FIELDS: tuple[tuple[str, str], ...] = (
    ("a0_optimized", "a0"),
    ("C11", "C11"),
    ("C12", "C12"),
    ("C44", "C44"),
    ("bulk_modulus_GPa", "B0_Cij"),
)
MISMATCHED_OBSERVABLE = (
    "observable mismatch: the reference is the charged-vacancy hop, the prediction the neutral-lattice "
    "CI-NEB hop (the report's own reference note)"
)


class _Scan:
    """Per-scan state: roots, the result being built, hash and JSON caches."""

    def __init__(self, sources: SourceSet) -> None:
        assert sources.rhizo is not None
        self.sources = sources
        self.root: Path = sources.rhizo
        self.result = ScanResult()
        self.ids: set[str] = set()
        self._lineage: dict[str, dict[str, Any]] = {}
        self._hash: dict[str, str] = {}

    # -- reading ---------------------------------------------------------
    def display(self, path: Path) -> str:
        return self.sources.display(path)

    def read_json(self, path: Path, required: bool = True) -> Any:
        if not path.is_file():
            if required:
                self.result.errors.append(f"missing prediction file {self.display(path)}")
            return None
        try:
            doc = load_json(path)
        except (OSError, ValueError) as exc:
            self.result.errors.append(f"{self.display(path)}: unreadable JSON ({type(exc).__name__})")
            return None
        self.result.scanned.append(self.display(path))
        return doc

    def sha256(self, path: Path) -> str:
        key = str(path)
        if key not in self._hash:
            self._hash[key] = sha256_file(path)
        return self._hash[key]

    def lineage(self, path: Path) -> dict[str, Any]:
        key = str(path)
        if key not in self._lineage:
            verdict = sidecar_status(path)[0] if path.with_name(path.name + ".sha256").is_file() else "absent"
            self._lineage[key] = {"sha256": self.sha256(path), "sidecar": verdict}
        return dict(self._lineage[key])

    # -- vocabulary --------------------------------------------------------
    def prop(self, path: Path, name: Any) -> str | None:
        text = str(name or "")
        pid = F.canonical_property(FIELD_NAMES.get(text, text))
        if pid is None and text and text not in NON_OBSERVABLE_KEYS:
            self.result.unmapped.append(f"{self.display(path)}:{text}")
        return pid

    def model(self, path: Path, name: Any) -> str | None:
        text = str(name or "")
        mid = F.canonical_model(text)
        if mid is None:
            self.result.unmapped.append(f"{self.display(path)}:model:{text}")
        return mid

    # -- emitting ----------------------------------------------------------
    def emit(
        self,
        kind: str,
        key: str,
        path: Path,
        facets: dict[str, Any],
        certified: bool,
        certification: str,
        note: str = "",
        count: int | None = None,
        lineage: dict[str, Any] | None = None,
    ) -> None:
        rid = f"{kind}:{NAME}:{key}"
        if rid in self.ids:
            self.result.errors.append(f"duplicate resource id {rid}")
            return
        self.ids.add(rid)
        self.result.resources.append(
            Resource(
                id=rid,
                kind=kind,
                path=self.display(path),
                facets=facets,
                certified=certified,
                certification=certification,
                count=count,
                lineage=lineage if lineage is not None else self.lineage(path),
                note=note,
            )
        )


# ---------------------------------------------------------------------------
# small helpers
# ---------------------------------------------------------------------------


def _text(value: Any) -> str:
    return "" if value is None else str(value).strip()


def _num(value: Any) -> float | None:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    number = float(value)
    return number if math.isfinite(number) else None


def _fmt(value: float | None, unit: Any = "") -> str:
    if value is None:
        return "null"
    unit_text = _text(unit)
    return f"{value:.6g}" + (f" {unit_text}" if unit_text else "")


def _cite(text: Any) -> str:
    return _text(text)[:SOURCE_MAX]


def _facets(
    family: str,
    prop: str | None,
    material: str | list[str] | None = None,
    structure: str | None = None,
    model: str | None = None,
    hint: str | None = None,
    cls: str | None = None,
    **extra: Any,
) -> dict[str, Any]:
    out: dict[str, Any] = {"family": family}
    if prop:
        out["property"] = prop
    if material:
        out["material"] = sorted(set(material)) if isinstance(material, list) else material
    struct = _text(structure).lower() or None
    if struct:
        out["structure"] = struct
    if model:
        out["model"] = model
    corpus = cls or (F.classify_material(material, struct, hint) if isinstance(material, str) else None)
    if corpus and corpus in F.CLASSES:
        out["class"] = corpus
    for name, value in extra.items():
        if value is None or value == "" or value == []:
            continue
        if isinstance(value, (list, tuple, set)):
            out[name] = sorted({str(v) for v in value if v is not None and str(v) != ""})
        else:
            out[name] = str(value)
    return out


def _method(kind: Any) -> str | None:
    text = _text(kind)
    return KIND_METHODS.get(text, text) if text else None


def _ref_gate(method: str | None, citation: Any, value: float | None) -> tuple[bool, str]:
    """Reference half of the bound gate (the prediction half is checked by the caller)."""
    if value is None:
        return False, "reference value is null or non-numeric"
    if not method:
        return False, "reference method not recorded"
    if method in KIND_REASONS:
        return False, KIND_REASONS[method]
    if not F.reference_method_certified(method):
        return False, f"reference method '{method}' is not an accepted evidence method"
    if not _text(citation):
        return False, "reference has no citation"
    return True, f"cited {method} reference"


_SYNTHETIC_KEYS = ("engine_version", "backend", "backend_id", "description", "schema", "mlip_id", "model_id")


def _synthetic_reason(doc: Any, depth: int = 0) -> str | None:
    """A mock or synthetic backend marker in a result document, or None."""
    if not isinstance(doc, dict) or depth > 2:
        return None
    for key in _SYNTHETIC_KEYS:
        value = doc.get(key)
        if isinstance(value, str):
            low = value.lower()
            if "mock" in low or "synthetic" in low:
                return f"mock or synthetic output ({key}: {value[:80]})"
    for value in doc.values():
        if isinstance(value, dict):
            reason = _synthetic_reason(value, depth + 1)
            if reason:
                return reason
    return None


def _manifest_hashes(scan: _Scan, manifest: Path) -> dict[str, str]:
    """Repo-relative path -> recorded sha256 from an artifact manifest."""
    doc = scan.read_json(manifest, required=False)
    hashes: dict[str, str] = {}
    if not isinstance(doc, dict):
        return hashes

    def take(entry: Any) -> None:
        if isinstance(entry, dict) and _text(entry.get("path")) and _text(entry.get("sha256")):
            digest = _text(entry["sha256"])
            hashes[_text(entry["path"])] = digest if digest.startswith("sha256:") else "sha256:" + digest

    for key in ("files", "artifacts", "source_artifacts"):
        for entry in doc.get(key) or []:
            take(entry)
    for key in ("source_artifact", "delta_correction_artifact"):
        take(doc.get(key))
    if _text(doc.get("measurements_path")) and _text(doc.get("measurements_sha256")):
        take({"path": doc["measurements_path"], "sha256": doc["measurements_sha256"]})
    return hashes


def _manifest_verdict(scan: _Scan, path: Path, hashes: dict[str, str]) -> str:
    recorded = hashes.get(scan.display(path))
    if recorded is None:
        return "absent"
    return "match" if recorded == scan.sha256(path) else "mismatch"


def _split_stem(stem: str) -> tuple[str, str, str] | None:
    parts = stem.split("_")
    if len(parts) != 3 or not all(parts):
        return None
    return parts[0], parts[1], parts[2]


# ---------------------------------------------------------------------------
# Y-matrix statics, classical baselines, bound cells, elastic baseline, corpus
# ---------------------------------------------------------------------------


def _statics(scan: _Scan) -> None:
    base = scan.root / Y_MATRIX_RUNS
    if not base.is_dir():
        scan.result.errors.append(f"missing prediction directory {Y_MATRIX_RUNS}")
        return
    files = sorted(p for p in base.glob("*_*_*.json") if not p.name.endswith(".evidence.json"))
    for path in files:
        doc = scan.read_json(path)
        if not isinstance(doc, dict) or doc.get("schema") != STATICS_SCHEMA:
            continue
        material = _text(doc.get("material"))
        structure = _text(doc.get("structure_type")).lower()
        raw_model = _text(doc.get("model_id"))
        if path.stem != f"{material}_{structure}_{raw_model}":
            scan.result.errors.append(
                f"{scan.display(path)}: file name does not match material/structure/model"
            )
            continue
        model = scan.model(path, raw_model)
        if model is None:
            continue
        synthetic = _synthetic_reason(doc)
        results = doc.get("results") or {}
        for block_name in sorted(results):
            block = results[block_name]
            if block_name == "surfaces":
                cells = [
                    (
                        f"gamma_{_text(s.get('values', {}).get('miller'))}",
                        (s.get("values") or {}).get("gamma_j_per_m2"),
                        _text(s.get("unit")),
                    )
                    for s in block
                    if isinstance(s, dict)
                ]
            elif block_name in STATICS_FIELDS and isinstance(block, dict):
                values = block.get("values") or {}
                units = block.get("units") or {}
                cells = [
                    (name, values.get(field), _text(units.get(field)))
                    for field, name in STATICS_FIELDS[block_name]
                ]
            else:
                scan.result.unmapped.append(f"{scan.display(path)}:results.{block_name}")
                continue
            for name, raw_value, unit in cells:
                pid = scan.prop(path, name)
                if pid is None:
                    continue
                value = _num(raw_value)
                certified, reason = (True, "statics model output")
                if synthetic:
                    certified, reason = False, synthetic
                elif value is None:
                    certified, reason = False, "value is null or non-numeric"
                scan.emit(
                    "prediction",
                    f"y_matrix_runs/{path.stem}/{pid}",
                    path,
                    _facets("y_matrix_runs", pid, material, structure, model),
                    certified,
                    reason,
                    note=_fmt(value, unit) + f"; {_text(doc.get('calculator_version'))}",
                )


def _classical_statics(scan: _Scan) -> None:
    """eam_foiles_statics.json / eam_zhou_surfaces.json: EAM values without run provenance."""
    for name in ("eam_foiles_statics.json", "eam_zhou_surfaces.json"):
        path = scan.root / Y_MATRIX_RUNS / name
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        family = path.stem
        for material in sorted(doc):
            entry = doc[material]
            if not isinstance(entry, dict):
                continue
            for field in sorted(entry):
                pid = scan.prop(path, field)
                if pid is None:
                    continue
                value = _num(entry[field])
                scan.emit(
                    "prediction",
                    f"{family}/{material}/{pid}",
                    path,
                    _facets(family, pid, material, None, "eam"),
                    False,
                    "no run provenance recorded (potential file, code version, recipe)"
                    if value is not None
                    else "value is null or non-numeric",
                    note=_fmt(value) + "; classical EAM baseline, potential named only by the file name",
                )


def _bound_y_matrix(scan: _Scan) -> None:
    base = scan.root / Y_MATRIX_RUNS / "bound"
    report = scan.read_json(base / "binding_report.json")
    status: dict[tuple[str, str], dict[str, Any]] = {}
    cell_meta: dict[str, dict[str, Any]] = {}
    if isinstance(report, dict):
        for entry in report.get("files") or []:
            evidence = _text(entry.get("evidence"))
            cell_meta[evidence] = entry
            for item in entry.get("properties") or []:
                status[(evidence, _text(item.get("name")))] = item
    for path in sorted(base.glob("*.evidence.json")):
        doc = scan.read_json(path)
        if not isinstance(doc, dict) or doc.get("schema") != EVIDENCE_SCHEMA:
            continue
        stem = path.name.removesuffix(".evidence.json")
        split = _split_stem(stem)
        meta = cell_meta.get(path.name, {})
        if split is None:
            scan.result.errors.append(f"{scan.display(path)}: cannot split material_structure_model")
            continue
        material, structure, raw_model = split
        model = scan.model(path, (doc.get("source") or {}).get("model_id") or raw_model)
        if model is None:
            continue
        synthetic = _synthetic_reason(doc)
        for item in doc.get("properties") or []:
            ref_value = _num(item.get("reference_value"))
            if item.get("reference_value") is None:
                continue
            name = _text(item.get("name"))
            pid = scan.prop(path, name)
            if pid is None:
                continue
            value = _num(item.get("value"))
            entry = status.get((path.name, name))
            method = _text((entry or {}).get("method")) or None
            citation = item.get("reference_source")
            certified, reason = _ref_gate(method, citation, ref_value)
            if entry is None:
                certified, reason = False, "cell not listed in binding_report.json"
            elif _text(entry.get("status")) != "bound":
                certified, reason = False, f"binding_report status '{_text(entry.get('status'))}'"
            elif synthetic:
                certified, reason = False, synthetic
            elif value is None:
                certified, reason = False, "prediction value is null or non-numeric"
            lineage = scan.lineage(path)
            if meta.get("lean_status"):
                lineage["lean"] = _text(meta.get("lean_status"))
            scan.emit(
                "bound",
                f"y_matrix_bound/{stem}/{pid}",
                path,
                _facets(
                    "y_matrix_bound",
                    pid,
                    material,
                    _text(meta.get("structure")) or structure,
                    model,
                    method=method,
                    source=_cite(citation),
                    target_family=(entry or {}).get("family"),
                ),
                certified,
                reason,
                note=f"{_fmt(value, item.get('unit'))} vs reference {_fmt(ref_value, item.get('unit'))}",
                lineage=lineage,
            )


def _elastic_baseline(scan: _Scan) -> None:
    path = scan.root / Y_MATRIX_RUNS / "elastic_baseline" / "baseline_summary.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    models = sorted((_text(m) for m in doc.get("models") or []), key=lambda m: (-len(m), m))
    synthetic = _synthetic_reason(doc)
    cells = doc.get("cells") or {}
    for cell_id in sorted(cells):
        cell = cells[cell_id]
        raw_model = next((m for m in models if cell_id.endswith("_" + m)), None)
        if raw_model is None or not isinstance(cell, dict):
            scan.result.errors.append(f"{scan.display(path)}: cannot parse cell {cell_id}")
            continue
        material, _, structure = cell_id[: -len(raw_model) - 1].rpartition("_")
        model = scan.model(path, raw_model)
        if model is None or not material:
            continue
        born = (
            "pass"
            if cell.get("born_passed") is True
            else ("fail" if cell.get("born_passed") is False else None)
        )
        for field, raw_value in sorted((cell.get("properties") or {}).items()):
            pid = scan.prop(path, field)
            if pid is None:
                continue
            value = _num(raw_value)
            certified, reason = (True, "elastic-baseline model output")
            if synthetic:
                certified, reason = False, synthetic
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            scan.emit(
                "prediction",
                f"elastic_baseline/{cell_id}/{pid}",
                path,
                _facets("elastic_baseline", pid, material, structure, model, born=born),
                certified,
                reason,
                note=_fmt(value) + (f"; Born stability {born}" if born else ""),
            )


def _targets_index(scan: _Scan, rel: str) -> dict[str, dict[str, Any]]:
    """Candidate id -> {formula, structure, group, refs{key: entry}} from a targets file."""
    doc = scan.read_json(scan.root / rel)
    index: dict[str, dict[str, Any]] = {}
    if not isinstance(doc, dict):
        return index
    for cand in doc.get("candidates") or []:
        if isinstance(cand, dict) and _text(cand.get("id")):
            index[_text(cand["id"])] = cand
    return index


def _target_ref(cand: dict[str, Any] | None, pid: str) -> dict[str, Any] | None:
    if not cand:
        return None
    for key, entry in (cand.get("references") or {}).items():
        if F.canonical_property(key) == pid and isinstance(entry, dict):
            return entry
    return None


def _same(a: float | None, b: float | None) -> bool:
    return a is not None and b is not None and math.isclose(a, b, rel_tol=1e-9, abs_tol=1e-12)


def _evidence_cells(
    scan: _Scan, path: Path
) -> tuple[str, str, str, list[dict[str, Any]], dict[str, Any]] | None:
    doc = scan.read_json(path)
    if not isinstance(doc, dict) or doc.get("schema") != EVIDENCE_SCHEMA:
        return None
    split = _split_stem(path.name.removesuffix(".evidence.json"))
    if split is None:
        scan.result.errors.append(f"{scan.display(path)}: cannot split material_structure_model")
        return None
    material, structure, raw_model = split
    model = scan.model(path, (doc.get("source") or {}).get("model_id") or raw_model)
    if model is None:
        return None
    return material, structure, model, list(doc.get("properties") or []), doc


def _class_corpus(scan: _Scan) -> None:
    base = scan.root / Y_MATRIX_RUNS / "class_corpus"
    if not base.is_dir():
        scan.result.errors.append(f"missing prediction directory {Y_MATRIX_RUNS}/class_corpus")
        return
    round1 = _targets_index(scan, ROUND1_TARGETS)
    for path in sorted(base.glob("*/*.evidence.json")):
        corpus = path.parent.name
        parsed = _evidence_cells(scan, path)
        if parsed is None:
            continue
        material, structure, model, props, doc = parsed
        stem = path.name.removesuffix(".evidence.json")
        synthetic = _synthetic_reason(doc)
        run_label = _text((doc.get("provenance") or {}).get("run_label"))
        for item in props:
            name = _text(item.get("name"))
            pid = scan.prop(path, name)
            if pid is None:
                continue
            value = _num(item.get("value"))
            certified, reason = (True, "class-corpus model output")
            if synthetic:
                certified, reason = False, synthetic
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            facets = _facets("class_corpus", pid, material, structure, model, hint=corpus, corpus=corpus)
            scan.emit(
                "prediction",
                f"class_corpus/{corpus}/{stem}/{name}",
                path,
                facets,
                certified,
                reason,
                note=_fmt(value, item.get("unit")) + (f"; {run_label}" if run_label else ""),
            )
            if item.get("reference_value") is None:
                continue
            ref_value = _num(item.get("reference_value"))
            match = re.search(r"\(candidate ([^)]+)\)", _text(item.get("reference_source")))
            target = _target_ref(round1.get(match.group(1)) if match else None, pid)
            method = _method((target or {}).get("kind"))
            b_ok, b_reason = _ref_gate(method, (target or {}).get("source"), ref_value)
            if target is None:
                b_ok, b_reason = False, "reference provenance not traceable to round1_targets.json"
            elif not _same(_num(target.get("value")), ref_value):
                b_ok, b_reason = False, "reference value differs from round1_targets.json"
            elif not certified:
                b_ok, b_reason = False, reason
            scan.emit(
                "bound",
                f"class_corpus/{corpus}/{stem}/{name}",
                path,
                {
                    **facets,
                    **_facets("class_corpus", pid, method=method, source=_cite((target or {}).get("source"))),
                },
                b_ok,
                b_reason,
                note=f"{_fmt(value, item.get('unit'))} vs reference {_fmt(ref_value, item.get('unit'))}",
            )


# ---------------------------------------------------------------------------
# candidate campaign reports
# ---------------------------------------------------------------------------


def _born(per_model: dict[str, Any]) -> str | None:
    passed = per_model.get("born_passed")
    return "pass" if passed is True else ("fail" if passed is False else None)


def _candidate_reports(scan: _Scan) -> None:
    for rel in CANDIDATE_REPORTS:
        path = scan.root / rel
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        family = path.parent.name
        targets_name = Path(_text((doc.get("parameters") or {}).get("targets")).replace("\\", "/")).name
        targets = _targets_index(scan, f"data/candidates/{targets_name}") if targets_name else {}
        if not targets:
            scan.result.errors.append(f"{rel}: targets file not resolvable; bound cells left uncertified")
        synthetic = _synthetic_reason(doc)
        candidates = doc.get("candidates") or {}
        for cid in sorted(candidates):
            cand = candidates[cid]
            formula = _text(cand.get("formula"))
            structure = _text(cand.get("structure_type"))
            group = _text(cand.get("group"))
            references = cand.get("references") or {}
            for raw_model in sorted(cand.get("per_model") or {}):
                pm = cand["per_model"][raw_model]
                model = scan.model(path, raw_model)
                if model is None or not isinstance(pm, dict):
                    continue
                born = _born(pm)
                failed = _text(pm.get("error"))
                for field, raw_value in sorted((pm.get("properties") or {}).items()):
                    pid = scan.prop(path, field)
                    if pid is None:
                        continue
                    value = _num(raw_value)
                    certified, reason = (True, "candidate-campaign model output")
                    if synthetic:
                        certified, reason = False, synthetic
                    elif failed:
                        certified, reason = False, f"cell recorded an error: {failed[:120]}"
                    elif value is None:
                        certified, reason = False, "value is null or non-numeric"
                    facets = _facets(
                        family, pid, formula, structure, model, hint=group, candidate=cid, born=born
                    )
                    key = f"{family}/{cid}/{raw_model}/{pid}"
                    scan.emit(
                        "prediction",
                        key,
                        path,
                        facets,
                        certified,
                        reason,
                        note=_fmt(value) + (f"; Born stability {born}" if born else ""),
                    )
                    ref_value = _num(references.get(field))
                    if references.get(field) is None:
                        continue
                    target = _target_ref(targets.get(cid), pid)
                    method = _method((target or {}).get("kind"))
                    b_ok, b_reason = _ref_gate(method, (target or {}).get("source"), ref_value)
                    if target is None:
                        b_ok, b_reason = False, f"no {targets_name or 'targets'} entry for this reference"
                    elif not _same(_num(target.get("value")), ref_value):
                        b_ok, b_reason = False, f"report reference differs from {targets_name}"
                    elif not certified:
                        b_ok, b_reason = False, reason
                    scan.emit(
                        "bound",
                        key,
                        path,
                        {
                            **facets,
                            **_facets(family, pid, method=method, source=_cite((target or {}).get("source"))),
                        },
                        b_ok,
                        b_reason,
                        note=f"{_fmt(value)} vs reference {_fmt(ref_value)}",
                    )


def _round1_lammps(scan: _Scan) -> None:
    path = scan.root / "data/candidates/round1_lammps/report.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    potential = _text(doc.get("potential"))
    model = scan.model(path, potential.split()[0] if potential else "")
    if model is None:
        return
    targets = _targets_index(scan, ROUND1_TARGETS)
    for cid in sorted(doc.get("candidates") or {}):
        cand = doc["candidates"][cid]
        target = targets.get(cid) or {}
        formula = _text(target.get("formula"))
        if not formula:
            scan.result.errors.append(f"{scan.display(path)}: candidate {cid} not in {ROUND1_TARGETS}")
            continue
        born = _born(cand)
        for field, raw_value in sorted((cand.get("properties") or {}).items()):
            pid = scan.prop(path, field)
            if pid is None:
                continue
            value = _num(raw_value)
            scan.emit(
                "prediction",
                f"round1_lammps/{cid}/{pid}",
                path,
                _facets(
                    "round1_lammps",
                    pid,
                    formula,
                    _text(target.get("structure_type")),
                    model,
                    hint=_text(target.get("group")),
                    candidate=cid,
                    born=born,
                ),
                value is not None,
                "classical LAMMPS leg output" if value is not None else "value is null or non-numeric",
                note=_fmt(value) + f"; {potential[:80]}",
            )


def _round4(scan: _Scan) -> None:
    path = scan.root / "data/candidates/round4/report.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    refs = _targets_index(scan, "data/candidates/round4_references.json")
    synthetic = _synthetic_reason(doc)
    cells = doc.get("cells") or {}
    for cell_key in sorted(cells):
        cell = cells[cell_key]
        cid = _text(cell.get("candidate_id"))
        raw_model = _text(cell.get("model_id"))
        model = scan.model(path, raw_model)
        if model is None or not cid:
            continue
        group = _text(cell.get("group"))
        artifact_problem = None
        artifacts = cell.get("cloud_artifacts") or {}
        for row in sorted(artifacts):
            entry = artifacts[row] or {}
            local = scan.root / _text(entry.get("path"))
            if not _text(entry.get("path")) or not local.is_file():
                artifact_problem = f"cloud artifact for {row} missing locally"
            elif scan.sha256(local) != _text(entry.get("sha256")):
                artifact_problem = f"cloud artifact hash mismatch for {row}"
            else:
                scan.result.scanned.append(scan.display(local))
        if not artifacts:
            artifact_problem = "no cloud artifact recorded"
        references = cell.get("references") or {}
        for field, raw_value in sorted((cell.get("properties") or {}).items()):
            if F.canonical_property(field) is None and not isinstance(raw_value, (int, float)):
                continue  # descriptive strings such as the E(V) fit label
            pid = scan.prop(path, field)
            if pid is None:
                continue
            value = _num(raw_value)
            certified, reason = (True, "round-4 cloud cell output; artifact hash verified")
            if synthetic:
                certified, reason = False, synthetic
            elif artifact_problem:
                certified, reason = False, artifact_problem
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            note = _fmt(value) + "; clamped-ion finite strain"
            if pid == "B0":
                note += "; B0 descriptive-only (preregistration)"
            elif pid in F.ELASTIC_PROPERTIES and group == "perovskites":
                note += "; perovskite Cij exploratory-only (round-4 amendment)"
            facets = _facets(
                "round4",
                pid,
                _text(cell.get("formula")),
                _text(cell.get("structure_type")),
                model,
                hint=group,
                candidate=cid,
            )
            key = f"round4/{cid}/{raw_model}/{pid}"
            scan.emit("prediction", key, path, facets, certified, reason, note=note)
            if references.get(field) is None:
                continue
            ref_value = _num(references.get(field))
            target = _target_ref(refs.get(cid), pid)
            method = _method((target or {}).get("kind"))
            b_ok, b_reason = _ref_gate(method, (target or {}).get("source"), ref_value)
            if target is None:
                b_ok, b_reason = False, "no round4_references.json entry for this reference"
            elif not _same(_num(target.get("value")), ref_value):
                b_ok, b_reason = False, "report reference differs from round4_references.json"
            elif not certified:
                b_ok, b_reason = False, reason
            scan.emit(
                "bound",
                key,
                path,
                {
                    **facets,
                    **_facets("round4", pid, method=method, source=_cite((target or {}).get("source"))),
                },
                b_ok,
                b_reason,
                note=f"{_fmt(value)} vs reference {_fmt(ref_value)}",
            )


def _round1_cloud(scan: _Scan) -> None:
    path = scan.root / "data/candidates/round1_cloud/five_arch_dispersions.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    targets = _targets_index(scan, ROUND1_TARGETS)
    cloud_models = sorted(doc.get("cloud_cell_meta") or {})
    for entry in doc.get("elastic_dispersions") or []:
        cid = _text(entry.get("material"))
        field = _text(entry.get("property"))
        pid = scan.prop(path, field)
        target = targets.get(cid) or {}
        formula = _text(target.get("formula"))
        if pid is None or not formula:
            if not formula:
                scan.result.errors.append(f"{scan.display(path)}: candidate {cid} not in {ROUND1_TARGETS}")
            continue
        values = entry.get("values_gpa") or {}
        ref_value = _num(entry.get("reference_gpa"))
        for raw_model in cloud_models:
            if raw_model not in values:
                continue
            model = scan.model(path, raw_model)
            if model is None:
                continue
            value = _num(values[raw_model])
            facets = _facets(
                "round1_cloud",
                pid,
                formula,
                _text(target.get("structure_type")),
                model,
                hint=_text(target.get("group")),
                candidate=cid,
                protocol="fixed_lattice",
            )
            key = f"round1_cloud/{cid}/{raw_model}/{pid}"
            scan.emit("prediction", key, path, facets, False, CLOUD_FIXED_LATTICE, note=_fmt(value, "GPa"))
            if entry.get("reference_gpa") is not None:
                scan.emit(
                    "bound",
                    key,
                    path,
                    facets,
                    False,
                    CLOUD_FIXED_LATTICE,
                    note=f"{_fmt(value, 'GPa')} vs reference {_fmt(ref_value, 'GPa')}",
                )


def _subject_panels(scan: _Scan) -> None:
    for rel in SUBJECT_PANELS:
        path = scan.root / rel
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        family = str(Path(rel).parent.relative_to("data").as_posix())
        hint = _text(doc.get("panel")) or None
        synthetic = _synthetic_reason(doc)
        subjects = doc.get("subjects") or {}
        for sid in sorted(subjects):
            subject = subjects[sid]
            formula = _text(subject.get("formula"))
            structure = _text(subject.get("structure_type"))
            for raw_model in sorted(subject.get("per_model") or {}):
                pm = subject["per_model"][raw_model]
                model = scan.model(path, raw_model)
                if model is None or not isinstance(pm, dict):
                    continue
                born = _born(pm)
                failed = _text(pm.get("error"))
                for field, raw_value in sorted((pm.get("properties") or {}).items()):
                    pid = scan.prop(path, field)
                    if pid is None:
                        continue
                    value = _num(raw_value)
                    certified, reason = (True, "discovery-gate panel model output")
                    if synthetic:
                        certified, reason = False, synthetic
                    elif failed:
                        certified, reason = False, f"cell recorded an error: {failed[:120]}"
                    elif value is None:
                        certified, reason = False, "value is null or non-numeric"
                    scan.emit(
                        "prediction",
                        f"{family}/{sid}/{raw_model}/{pid}",
                        path,
                        _facets(family, pid, formula, structure, model, hint=hint, born=born),
                        certified,
                        reason,
                        note=_fmt(value) + (f"; Born stability {born}" if born else ""),
                    )


# ---------------------------------------------------------------------------
# kinetics and defect panels
# ---------------------------------------------------------------------------


def _kinetics(scan: _Scan) -> None:
    for rel in KINETICS_PANELS:
        path = scan.root / rel
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        family = str(Path(rel).parent.relative_to("data").as_posix())
        params = doc.get("parameters") or {}
        structure = _text(params.get("structure_type"))
        supercell = _text(params.get("supercell"))
        synthetic = _synthetic_reason(doc)
        compounds = doc.get("compounds") or {}
        cells = doc.get("cells") or {}
        for ckey in sorted(cells):
            formula = _text((compounds.get(ckey) or {}).get("formula")) or ckey.split("_")[0]
            comparison = (compounds.get(ckey) or {}).get("reference_comparison")
            for raw_model in sorted(cells[ckey] or {}):
                cell = cells[ckey][raw_model]
                model = scan.model(path, raw_model)
                pid = scan.prop(path, "forward_barrier_ev")
                if model is None or pid is None or not isinstance(cell, dict):
                    continue
                if _text(cell.get("error")):
                    continue  # a failed cell is not a prediction
                value = _num(cell.get("forward_barrier_ev"))
                certified, reason = (True, "neutral-lattice CI-NEB model output")
                if synthetic:
                    certified, reason = False, synthetic
                elif value is None:
                    certified, reason = False, "value is null or non-numeric"
                facets = _facets(family, pid, formula, structure, model, supercell=supercell)
                key = f"{family}/{ckey}/{raw_model}/{pid}"
                scan.emit(
                    "prediction",
                    key,
                    path,
                    facets,
                    certified,
                    reason,
                    note=_fmt(value, "eV") + "; neutral vacancy hop, no charge corrections",
                )
                if isinstance(comparison, dict) and comparison.get("reference_barrier_ev") is not None:
                    ref_value = _num(comparison.get("reference_barrier_ev"))
                    scan.emit(
                        "bound",
                        key,
                        path,
                        {**facets, **_facets(family, pid, source=_cite(comparison.get("source")))},
                        False,
                        MISMATCHED_OBSERVABLE,
                        note=f"{_fmt(value, 'eV')} vs reference {_fmt(ref_value, 'eV')}",
                    )


def _schottky(scan: _Scan) -> None:
    base = scan.root / "data/defects/schottky_panel"
    if not base.is_dir():
        scan.result.errors.append("missing prediction directory data/defects/schottky_panel")
        return
    for path in sorted(base.glob("*.evidence.json")):
        parsed = _evidence_cells(scan, path)
        if parsed is None:
            continue
        material, structure, model, props, doc = parsed
        stem = path.name.removesuffix(".evidence.json")
        synthetic = _synthetic_reason(doc)
        for item in props:
            name = _text(item.get("name"))
            pid = scan.prop(path, name)
            if pid is None:
                continue
            value = _num(item.get("value"))
            certified, reason = (True, "charge-balanced Schottky pair model output")
            if synthetic:
                certified, reason = False, synthetic
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            scan.emit(
                "prediction",
                f"schottky_panel/{stem}/{name}",
                path,
                _facets("schottky_panel", pid, material, structure, model),
                certified,
                reason,
                note=_fmt(value, item.get("unit"))
                + "; neutral pair, 2x2x2 supercell, no alignment corrections",
            )


def _perovskite_vacancy(scan: _Scan) -> None:
    path = scan.root / "data/candidates/perovskite_vacancy_panel/report.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    structure = _text((doc.get("parameters") or {}).get("structure_type"))
    synthetic = _synthetic_reason(doc)
    compounds = doc.get("compounds") or {}
    cells = doc.get("cells") or {}
    for cid in sorted(cells):
        info = compounds.get(cid) or {}
        formula = _text(info.get("formula"))
        if not formula:
            scan.result.errors.append(f"{scan.display(path)}: no formula for {cid}")
            continue
        for raw_model in sorted(cells[cid] or {}):
            cell = cells[cid][raw_model]
            if not isinstance(cell, dict) or _text(cell.get("error")):
                continue  # failed cells (e.g. BM3 convergence) are not predictions
            model = scan.model(path, raw_model)
            pid = scan.prop(path, "vacancy_formation_ev")
            if model is None or pid is None:
                continue
            value = _num(cell.get("vacancy_formation_ev"))
            certified, reason = (True, "referenced neutral vacancy model output")
            if synthetic:
                certified, reason = False, synthetic
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            scan.emit(
                "prediction",
                f"perovskite_vacancy_panel/{cid}/{raw_model}/{pid}",
                path,
                _facets(
                    "perovskite_vacancy_panel",
                    pid,
                    formula,
                    structure,
                    model,
                    candidate=cid,
                    vacancy_species=_text(info.get("vacancy_species")),
                ),
                certified,
                reason,
                note=_fmt(value, "eV") + "; neutral B-site vacancy, metal-rich limit, 2x2x2 supercell",
            )


# ---------------------------------------------------------------------------
# Z1 and Z3 locked-panel campaigns
# ---------------------------------------------------------------------------


def _lock_reference(scan: _Scan, rel: str) -> tuple[str | None, str, str, str | None]:
    """(method, citation, source label, blocker) for a locked reference panel.

    The method is the accepted id for the lock's exact theory string (or the
    theory as written, which never certifies); the citation is the lock's DOI.
    """
    path = scan.root / rel
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return None, "", "", f"missing reference lock {rel}"
    prov = doc.get("reference_provenance") or {}
    theory = _text(prov.get("theory"))
    doi = _text(prov.get("doi") or prov.get("dataset_doi") or prov.get("original_publication_doi"))
    label = "; ".join(t for t in (_text(prov.get("dataset")), f"doi:{doi}" if doi else "", theory) if t)
    verdict = scan.lineage(path)["sidecar"]
    blocker = None if verdict == "match" else f"reference lock sha256 sidecar {verdict}"
    return THEORY_METHODS.get(theory, theory or None), doi, label, blocker


def _z1(scan: _Scan) -> None:
    method, citation, label, lock_blocker = _lock_reference(
        scan, "data/candidates/z1_nebdft2k_barriers.lock.json"
    )
    for campaign in ("z1", "z1/f64"):
        base = scan.root / "data/candidates" / campaign
        hashes = _manifest_hashes(scan, base / "artifact-manifest.json")
        for path in sorted((base / "raw").glob("*/cell_result.json")):
            doc = scan.read_json(path)
            if not isinstance(doc, dict):
                continue
            model = scan.model(path, doc.get("mlip_id"))
            pid = scan.prop(path, "predicted_barrier_ev")
            if model is None or pid is None:
                continue
            verdict = _manifest_verdict(scan, path, hashes)
            lineage = {**scan.lineage(path), "manifest": verdict}
            synthetic = _synthetic_reason(doc)
            family = campaign.replace("/", "_")
            for item in doc.get("predictions") or []:
                path_id = _text(item.get("path_id"))
                chemistry = _text(item.get("chemical_system"))
                if not path_id or not chemistry:
                    continue
                value = _num(item.get("predicted_barrier_ev"))
                converged = all(
                    item.get(k) is True
                    for k in ("neb_converged", "endpoint_initial_converged", "endpoint_final_converged")
                )
                certified, reason = (
                    True,
                    "converged CI-NEB model output; artifact hash matches the manifest",
                )
                if synthetic:
                    certified, reason = False, synthetic
                elif _text(item.get("status")) != "completed":
                    certified, reason = False, f"path status '{_text(item.get('status'))}'"
                elif not converged:
                    certified, reason = False, "NEB or endpoint relaxation not converged"
                elif value is None:
                    certified, reason = False, "value is null or non-numeric"
                elif verdict != "match":
                    certified, reason = False, f"artifact-manifest hash {verdict}"
                if _text(item.get("status")) != "completed" and value is None:
                    continue  # failed path recorded without imputation: no prediction
                facets = _facets(
                    family,
                    pid,
                    chemistry,
                    None,
                    model,
                    cls="li-ion-conductors",
                    material_id=_text(item.get("material_id")),
                    campaign=campaign,
                )
                key = f"{family}/{model}/{path_id}"
                scan.emit(
                    "prediction",
                    key,
                    path,
                    facets,
                    certified,
                    reason,
                    note=_fmt(value, "eV"),
                    lineage=dict(lineage),
                )
                if item.get("reference_barrier_ev") is None:
                    continue
                ref_value = _num(item.get("reference_barrier_ev"))
                b_ok, b_reason = _ref_gate(method, citation, ref_value)
                if lock_blocker:
                    b_ok, b_reason = False, lock_blocker
                elif not certified:
                    b_ok, b_reason = False, reason
                scan.emit(
                    "bound",
                    key,
                    path,
                    {**facets, **_facets(family, pid, method=method, source=_cite(label))},
                    b_ok,
                    b_reason,
                    note=f"{_fmt(value, 'eV')} vs reference {_fmt(ref_value, 'eV')}",
                    lineage=dict(lineage),
                )


def _z3(scan: _Scan) -> None:
    method, citation, label, lock_blocker = _lock_reference(
        scan, "data/candidates/z3_catbench_bm_adsorption.lock.json"
    )
    base = scan.root / "data/candidates/z3"
    hashes = _manifest_hashes(scan, base / "artifact-manifest.json")
    path = base / "source" / "z3-candidate-measurements.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    verdict = _manifest_verdict(scan, path, hashes)
    lineage = {**scan.lineage(path), "manifest": verdict}
    synthetic = _synthetic_reason(doc)
    for cand in doc.get("candidates") or []:
        cid = _text(cand.get("candidate_id"))
        if not cid:
            continue
        for meas in cand.get("model_measurements") or []:
            model = scan.model(path, meas.get("model_id"))
            pid = scan.prop(path, "raw_adsorption_energy_ev")
            if model is None or pid is None:
                continue
            value = _num(meas.get("raw_adsorption_energy_ev"))
            systems_ok = all(_text(s.get("status")) == "completed" for s in meas.get("systems") or [])
            certified, reason = (
                True,
                "single-point adsorption model output; source hash matches the manifest",
            )
            if synthetic:
                certified, reason = False, synthetic
            elif not systems_ok:
                certified, reason = False, "a component system did not complete"
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            elif verdict != "match":
                certified, reason = False, f"artifact-manifest hash {verdict}"
            facets = _facets(
                "z3",
                pid,
                cid,
                _text(cand.get("surface_facet")),
                model,
                cls="adsorbate-surfaces",
                surface=_text(cand.get("surface_element")),
                adsorbate=_text(cand.get("adsorbate_formula")),
                split=_text(cand.get("split")),
            )
            key = f"z3/{model}/{cid}"
            scan.emit(
                "prediction",
                key,
                path,
                facets,
                certified,
                reason,
                note=_fmt(value, "eV"),
                lineage=dict(lineage),
            )
            if meas.get("reference_adsorption_energy_ev") is None:
                continue
            ref_value = _num(meas.get("reference_adsorption_energy_ev"))
            b_ok, b_reason = _ref_gate(method, citation, ref_value)
            if lock_blocker:
                b_ok, b_reason = False, lock_blocker
            elif not certified:
                b_ok, b_reason = False, reason
            scan.emit(
                "bound",
                key,
                path,
                {**facets, **_facets("z3", pid, method=method, source=_cite(label))},
                b_ok,
                b_reason,
                note=f"{_fmt(value, 'eV')} vs reference {_fmt(ref_value, 'eV')}",
                lineage=dict(lineage),
            )


# ---------------------------------------------------------------------------
# MLIP benchmark imports
# ---------------------------------------------------------------------------


def _ni_uplift(scan: _Scan) -> None:
    base = scan.root / "data/mlip_benchmarks/gpu_ni_uplift_2026-06-16"
    for path in sorted(base.glob("*_immi_results.json")):
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        model = scan.model(path, doc.get("model"))
        if model is None:
            continue
        synthetic = _synthetic_reason(doc)
        published = doc.get("published_reference") or {}
        for row in doc.get("results") or []:
            element = _text(row.get("element"))
            failures = [str(f) for f in row.get("failures") or []]
            for field in ("a0_optimized", "bulk_modulus_GPa", "C11", "C12", "C44"):
                if field not in row:
                    continue
                pid = scan.prop(path, field)
                if pid is None:
                    continue
                value = _num(row.get(field))
                certified, reason = (True, "IMMI strain-energy model output")
                if synthetic:
                    certified, reason = False, synthetic
                elif failures:
                    certified, reason = False, "cell recorded fit failure(s): " + "; ".join(failures)[:150]
                elif value is None:
                    certified, reason = False, "value is null or non-numeric"
                facets = _facets("gpu_ni_uplift", pid, element, _text(row.get("structure")), model)
                key = f"gpu_ni_uplift/{path.stem}/{element}/{pid}"
                scan.emit("prediction", key, path, facets, certified, reason, note=_fmt(value))
                ref = (published.get(element) or {}).get(field)
                if ref is not None:
                    scan.emit(
                        "bound",
                        key,
                        path,
                        facets,
                        False,
                        PUBLISHED_REFERENCE_UNCITED,
                        note=f"{_fmt(value, 'GPa')} vs reference {_fmt(_num(ref), 'GPa')}",
                    )
    # elastic_constants.json: one Ni comparison (the directory README names the Ni FCC lane).
    path = base / "elastic_constants.json"
    doc = scan.read_json(path, required=False)
    readme = base / "README.md"
    if isinstance(doc, dict) and readme.is_file() and "Ni FCC" in readme.read_text(encoding="utf-8"):
        scan.result.scanned.append(scan.display(readme))
        for block, raw_model in (("mace_mp_0_gpa", "mace-mp-0"),):
            model = scan.model(path, raw_model)
            preds = doc.get(block) or {}
            refs = doc.get("reference_gpa") or {}
            for field in sorted(preds):
                pid = scan.prop(path, field)
                if pid is None or model is None:
                    continue
                value = _num(preds[field])
                facets = _facets("gpu_ni_uplift", pid, "Ni", "fcc", model)
                key = f"gpu_ni_uplift/elastic_constants/Ni/{pid}"
                scan.emit(
                    "prediction",
                    key,
                    path,
                    facets,
                    value is not None,
                    "fitted Cij model output" if value is not None else "value is null or non-numeric",
                    note=_fmt(value, "GPa") + "; material Ni per the directory README",
                )
                if refs.get(field) is not None:
                    scan.emit(
                        "bound",
                        key,
                        path,
                        facets,
                        False,
                        "reference_gpa has no per-value citation",
                        note=f"{_fmt(value, 'GPa')} vs reference {_fmt(_num(refs[field]), 'GPa')}",
                    )


def _kimi(scan: _Scan) -> None:
    path = scan.root / "data/mlip_benchmarks/kimi_2026_06_07/cross_mlip_cloud_v7_results.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    for row in doc.get("elastic_constants") or []:
        element = _text(row.get("element"))
        raw_model = _text(row.get("model"))
        model = scan.model(path, raw_model)
        if model is None or not element:
            continue
        for field in ("a_opt", "C11", "C12", "C44"):
            if field not in row:
                continue
            pid = scan.prop(path, field)
            if pid is None:
                continue
            value = _num(row.get(field))
            scan.emit(
                "prediction",
                f"kimi_cross_mlip_v7/{element}/{raw_model}/{pid}",
                path,
                _facets("kimi_cross_mlip_v7", pid, element, None, model),
                False,
                KIMI_CERTIFICATION,
                note=_fmt(value),
            )


def _tensornet(scan: _Scan) -> None:
    path = scan.root / "data/mlip-elastic-benchmark/mlip_elastic_benchmark_results.json"
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    status = _text(doc.get("certification_status"))
    for row in doc.get("per_element") or []:
        element = _text(row.get("element"))
        arm = _text(row.get("arm"))
        if not element or not arm:
            continue
        members = [scan.model(path, m) for m in row.get("models") or []]
        model = scan.model(path, row.get("model")) if row.get("model") else None
        for field in ("c11", "c12", "c44"):
            pid = scan.prop(path, field)
            if pid is None:
                continue
            value = _num(row.get(field))
            if arm.startswith("corrected"):
                certified, reason = False, status[:200] or "corrected arm is a correction diagnostic"
            elif not row.get("model"):
                certified, reason = False, "ensemble mean of several models, not a single-model prediction"
            elif model is None:
                certified, reason = False, "model not in the facet vocabulary"
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            else:
                certified, reason = (
                    True,
                    "TensorNet MatPES model output (source outputs live in the lupine repo)",
                )
            scan.emit(
                "prediction",
                f"mlip-elastic-benchmark/{arm}/{element}/{pid}",
                path,
                _facets(
                    "mlip-elastic-benchmark",
                    pid,
                    element,
                    None,
                    model,
                    arm=arm,
                    members=[m for m in members if m],
                ),
                certified,
                reason,
                note=_fmt(value, "GPa") + f"; arm {arm}, supercell {_text(row.get('supercell'))}",
            )


def _cubic_born(row: dict[str, Any]) -> tuple[str | None, str]:
    """The kit's cubic Born screen (C11 > 0, C44 > 0, C11 > |C12|): (facet value, failure reason)."""
    c11, c12, c44 = (_num(row.get(k)) for k in ("C11", "C12", "C44"))
    if c11 is None or c12 is None or c44 is None:
        return None, "cubic Born screen not evaluable (C11, C12, C44 not all numeric)"
    broken = [
        text
        for ok, text in (
            (c11 > 0, f"C11 = {c11:.4g} GPa <= 0"),
            (c44 > 0, f"C44 = {c44:.4g} GPa <= 0"),
            (c11 > abs(c12), f"C11 = {c11:.4g} GPa <= |C12| = {abs(c12):.4g} GPa"),
        )
        if not ok
    ]
    if broken:
        return "fail", "cubic Born screen fails (C11>0, C44>0, C11>|C12|): " + ", ".join(broken)
    return "pass", ""


def _error_geometry(scan: _Scan) -> None:
    """The error-geometry kit: the anchor trio and the eight MatPES functional x architecture cells."""
    base = scan.root / ERROR_GEOMETRY
    if not base.is_dir():
        scan.result.errors.append(f"missing prediction directory {ERROR_GEOMETRY}")
        return
    for path in sorted((base / "anchors").glob("*_results.json")):
        _error_geometry_file(scan, path, "anchors", path.stem.removesuffix("_results"))
    for path in sorted(base.glob("cell_*.json")):
        _error_geometry_file(scan, path, "cells", path.stem.removeprefix("cell_"))


def _error_geometry_file(scan: _Scan, path: Path, group: str, label: str) -> None:
    doc = scan.read_json(path)
    if not isinstance(doc, dict):
        return
    rows = doc.get("results")
    if not isinstance(rows, list):
        scan.result.errors.append(f"{scan.display(path)}: no results[] array")
        return
    cell = _text(doc.get("cell"))
    if group == "cells" and cell and cell != label:
        scan.result.errors.append(f"{scan.display(path)}: file name does not match cell '{cell}'")
        return
    cell = cell or (label if group == "cells" else "")
    model = scan.model(path, doc.get("model"))
    if model is None:
        return
    family = f"error_geometry/{group}"
    method = _text(doc.get("method"))
    file_reason = _synthetic_reason(doc)
    if file_reason is None and not method.startswith(ERROR_GEOMETRY_PROTOCOL):
        file_reason = (
            f"protocol deviation: method '{method[:80]}' is not the frozen error-geometry protocol "
            f"'{ERROR_GEOMETRY_PROTOCOL}'"
        )
    published = doc.get("published_reference") if group == "anchors" else None
    published = published if isinstance(published, dict) else {}
    for index, row in enumerate(rows):
        element = _text(row.get("element")) if isinstance(row, dict) else ""
        if not element:
            scan.result.errors.append(f"{scan.display(path)}: /results/{index} has no element")
            continue
        structure = _text(row.get("structure")).lower()
        born, born_reason = _cubic_born(row)
        raw_failures = row.get("failures")
        items = raw_failures if isinstance(raw_failures, list) else ([raw_failures] if raw_failures else [])
        failures = [_text(f) for f in items if _text(f)]
        error = _text(row.get("error"))
        # The frozen protocol screens by Born stability only (README:
        # "Born screen applied identically to every model"); the harness's
        # fit-quality flags are diagnostics its analysis keeps, so they
        # become a note, not an uncertification.
        row_reasons = [
            text
            for text in (
                born_reason,
                f"cell recorded an error: {error[:120]}" if error else "",
            )
            if text
        ]
        fit_note = ("; harness fit flag(s): " + "; ".join(failures)[:150]) if failures else ""
        c11, c12 = _num(row.get("C11")), _num(row.get("C12"))
        ref_block = published.get(element)
        ref_block = ref_block if isinstance(ref_block, dict) else {}
        for field, name in ERROR_GEOMETRY_FIELDS:
            if field not in row:
                continue
            pid = scan.prop(path, name)
            if pid is None:
                continue
            value = _num(row.get(field))
            certified, reason = (
                True,
                "error-geometry strain-energy model output (relaxed a0, frozen harness)",
            )
            if file_reason:
                certified, reason = False, file_reason
            elif value is None:
                certified, reason = False, "value is null or non-numeric"
            elif row_reasons:
                certified, reason = False, "; ".join(row_reasons)
            elif pid == "B0_Cij" and not (
                c11 is not None and c12 is not None and math.isclose(value, (c11 + 2 * c12) / 3, rel_tol=1e-6)
            ):
                certified, reason = (
                    False,
                    "bulk_modulus_GPa is not (C11 + 2 C12) / 3, so not the Voigt B0_Cij",
                )
            facets = _facets(
                family,
                pid,
                element,
                structure,
                model,
                born=born,
                cell=cell,
                functional=_text(doc.get("functional")),
                architecture=_text(doc.get("architecture")),
            )
            unit = F.PROPERTIES[pid][1] if pid in F.PROPERTIES else ""
            born_note = f"; Born stability {born}" if born else ""
            note = _fmt(value, unit) + born_note + fit_note
            if pid == "B0_Cij":
                note += "; isotropic-strain modulus, (C11 + 2 C12) / 3 by construction (harness.py)"
            key = f"{family}/{label}/{element}_{structure or 'unknown'}/{pid}"
            lineage = {**scan.lineage(path), "pointer": f"/results/{index}/{field}"}
            scan.emit("prediction", key, path, facets, certified, reason, note=note, lineage=dict(lineage))
            ref_key = next((k for k in sorted(ref_block) if F.canonical_property(k) == pid), None)
            if ref_key is None or ref_block[ref_key] is None:
                continue
            scan.emit(
                "bound",
                key,
                path,
                facets,
                False,
                PUBLISHED_REFERENCE_UNCITED + ("" if certified else f"; prediction uncertified: {reason}"),
                note=f"{_fmt(value, unit)} vs reference {_fmt(_num(ref_block[ref_key]), unit)}" + born_note,
                lineage={**lineage, "reference_pointer": f"/published_reference/{element}/{ref_key}"},
            )


def _a6_bridge(scan: _Scan) -> None:
    base = scan.root / "data/a6_bridge"
    for manifest in sorted(base.glob("manifest_*.json")):
        doc = scan.read_json(manifest)
        if not isinstance(doc, dict):
            continue
        description = _text(doc.get("description"))
        pid = scan.prop(manifest, doc.get("field"))
        if pid is None:
            continue
        family = "a6_bridge"
        for raw_model in sorted(doc.get("models") or {}):
            model = scan.model(manifest, raw_model)
            for rel in doc["models"][raw_model] or []:
                path = scan.root / _text(rel)
                cell = scan.read_json(path)
                if model is None or not isinstance(cell, dict):
                    continue
                preds = [p for p in cell.get("predictions") or [] if isinstance(p, dict)]
                reason = _synthetic_reason(cell) or _synthetic_reason(doc)
                if "synthetic" in scan.display(path).lower() and not reason:
                    reason = "synthetic subset (path)"
                certified = reason is None and bool(preds)
                scan.emit(
                    "prediction",
                    f"{family}/{manifest.stem}/{raw_model}/{path.stem}",
                    path,
                    _facets(
                        family,
                        pid,
                        [_text(p.get("material_id")) for p in preds if _text(p.get("material_id"))],
                        None,
                        model,
                        manifest=scan.display(manifest),
                    ),
                    certified,
                    reason or ("force-cell model output" if preds else "no predictions in the cell file"),
                    count=len(preds),
                    note=description[:160],
                )


def _lammps_validation(scan: _Scan) -> None:
    for path in sorted((scan.root / "data/lammps_validation").glob("*/evidence.json")):
        doc = scan.read_json(path)
        if not isinstance(doc, dict):
            continue
        material = _text(doc.get("material"))
        potential = _text((doc.get("source") or {}).get("potential_id"))
        model = F.canonical_model(potential) or F.canonical_model(Path(potential).suffix.lstrip("."))
        if model is None:
            scan.result.unmapped.append(f"{scan.display(path)}:model:{potential}")
            continue
        family = f"lammps_validation/{path.parent.name}"
        for item in doc.get("properties") or []:
            name = _text(item.get("name"))
            pid = scan.prop(path, name)
            if pid is None:
                continue
            value = _num(item.get("value"))
            facets = _facets(family, pid, material, None, model, potential=potential)
            key = f"{family}/{name}"
            scan.emit(
                "prediction",
                key,
                path,
                facets,
                value is not None,
                "LAMMPS classical potential output" if value is not None else "value is null or non-numeric",
                note=_fmt(value, item.get("unit")) + f"; potential {potential}",
            )
            if item.get("reference_value") is None:
                continue
            ref_value = _num(item.get("reference_value"))
            scan.emit(
                "bound",
                key,
                path,
                {**facets, **_facets(family, pid, source=_cite(item.get("reference_source")))},
                False,
                "reference method not recorded (source named only)",
                note=f"{_fmt(value, item.get('unit'))} vs reference {_fmt(ref_value, item.get('unit'))}",
            )


def _nist(scan: _Scan) -> None:
    for rel, family in NIST_FILES:
        path = scan.root / rel
        if not path.is_file():
            scan.result.errors.append(f"missing prediction file {rel}")
            continue
        try:
            with path.open(encoding="utf-8", newline="") as handle:
                rows = list(csv.DictReader(handle))
        except (OSError, csv.Error, UnicodeDecodeError) as exc:
            scan.result.errors.append(f"{rel}: unreadable CSV ({type(exc).__name__})")
            continue
        scan.result.scanned.append(scan.display(path))
        unknown_styles: set[str] = set()
        seen: Counter[str] = Counter()
        for row in rows:
            material = _text(row.get("material"))
            style = _text(row.get("pair_style"))
            model = F.canonical_model(style)
            if model is None:
                unknown_styles.add(style)
                continue
            pid = scan.prop(path, row.get("property"))
            if pid is None or not material:
                continue
            value = _parse_float(row.get("predicted"))
            ident = _text(row.get("nist_id")) or _text(row.get("potential"))
            base_key = f"{family}/{material}/{_text(row.get('potential'))}/{ident}/{pid}"
            seen[base_key] += 1
            key = base_key if seen[base_key] == 1 else f"{base_key}#{seen[base_key]}"
            facets = _facets(family, pid, material, None, model, potential=_text(row.get("potential")))
            scan.emit(
                "prediction",
                key,
                path,
                facets,
                value is not None,
                "classical potential output" if value is not None else "value is null or non-numeric",
                note=_fmt(value, row.get("unit")) + f"; {style}",
                lineage={"sha256": scan.sha256(path)},
            )
            ref_value = _parse_float(row.get("reference"))
            if ref_value is not None:
                scan.emit(
                    "bound",
                    key,
                    path,
                    facets,
                    False,
                    "reference column has no per-value citation",
                    note=f"{_fmt(value, row.get('unit'))} vs reference {_fmt(ref_value, row.get('unit'))}",
                    lineage={"sha256": scan.sha256(path)},
                )
        for style in sorted(unknown_styles):
            scan.result.unmapped.append(f"{rel}:model:{style}")


def _parse_float(text: Any) -> float | None:
    try:
        return _num(float(_text(text)))
    except ValueError:
        return None


# ---------------------------------------------------------------------------
# campaign measurement rows
# ---------------------------------------------------------------------------


def _measurements(scan: _Scan) -> None:
    base = scan.root / "data/candidates"
    for path in sorted(base.rglob("measurements.jsonl")):
        disp = scan.display(path)
        try:
            lines = path.read_text(encoding="utf-8").splitlines()
        except (OSError, UnicodeDecodeError) as exc:
            scan.result.errors.append(f"{disp}: unreadable ({type(exc).__name__})")
            continue
        scan.result.scanned.append(disp)
        rows: list[dict[str, Any]] = []
        bad = 0
        for line in lines:
            if not line.strip():
                continue
            try:
                row = json.loads(line)
            except ValueError:
                bad += 1
                continue
            if isinstance(row, dict):
                rows.append(row)
            else:
                bad += 1
        chain_ok = True
        previous = None
        for row in rows:
            if "row_hash" in row or "previous_row_hash" in row:
                if row.get("previous_row_hash") != previous:
                    chain_ok = False
                previous = row.get("row_hash")
        hashes = _manifest_hashes(scan, path.parent / "artifact-manifest.json")
        verdict = _manifest_verdict(scan, path, hashes)
        campaign = path.parent.relative_to(base).as_posix()
        values: dict[str, set[str]] = {
            k: set()
            for k in (
                "claim_id",
                "claim_predicate",
                "claim_contract",
                "metric",
                "model",
                "epistemic_status",
                "outcome",
                "property",
                "run_id",
                "premise_id",
                "win",
            )
        }
        for row in rows:
            scope = row.get("scope") or {}
            aggregate = row.get("aggregate_result") or {}
            test = row.get("acceptance_test") or aggregate.get("acceptance_test") or {}
            for key, value in (
                ("claim_id", row.get("claim_id")),
                ("claim_predicate", row.get("claim_predicate")),
                ("claim_contract", scope.get("claim_contract")),
                ("metric", row.get("metric") or aggregate.get("metric")),
                ("epistemic_status", row.get("epistemic_status")),
                ("outcome", test.get("outcome")),
                ("run_id", row.get("run_id")),
                ("premise_id", row.get("premise_id")),
            ):
                if _text(value):
                    values[key].add(_text(value))
            win = (scope.get("conditions") or {}).get("win")
            if isinstance(win, bool):
                values["win"].add("true" if win else "false")
            if _text(row.get("model_id")):
                mid = scan.model(path, row["model_id"])
                if mid:
                    values["model"].add(mid)
            for name in scope.get("properties") or []:
                pid = scan.prop(path, name)
                if pid:
                    values["property"].add(pid)
        certified, reason = True, "all rows parse; hash chain links"
        if bad or not rows:
            certified, reason = False, f"{bad} unparseable row(s)" if bad else "no rows"
        elif not chain_ok:
            certified, reason = False, "previous_row_hash chain does not link"
        elif verdict == "mismatch":
            certified, reason = False, "artifact-manifest sha256 mismatch"
        if certified and verdict == "match":
            reason += "; artifact-manifest sha256 matches"
        status_counts = Counter(_text(r.get("epistemic_status")) or "unrecorded" for r in rows)
        outcome_counts = Counter(
            _text(
                (
                    r.get("acceptance_test") or (r.get("aggregate_result") or {}).get("acceptance_test") or {}
                ).get("outcome")
            )
            or "unrecorded"
            for r in rows
        )
        note = "epistemic_status " + ", ".join(f"{k} x{v}" for k, v in sorted(status_counts.items()))
        note += "; outcome " + ", ".join(f"{k} x{v}" for k, v in sorted(outcome_counts.items()))
        facets: dict[str, Any] = {"family": "measurements", "campaign": campaign}
        for key in sorted(values):
            if values[key]:
                facets[key] = sorted(values[key])
        scan.emit(
            "measurement",
            f"measurements/{campaign}",
            path,
            facets,
            certified,
            reason,
            note=note,
            count=len(rows),
            lineage={**scan.lineage(path), "manifest": verdict},
        )


# ---------------------------------------------------------------------------
# entry point
# ---------------------------------------------------------------------------

FAMILIES = (
    ("y_matrix_runs", _statics),
    ("classical_statics", _classical_statics),
    ("y_matrix_bound", _bound_y_matrix),
    ("elastic_baseline", _elastic_baseline),
    ("class_corpus", _class_corpus),
    ("candidate_reports", _candidate_reports),
    ("round1_lammps", _round1_lammps),
    ("round4", _round4),
    ("round1_cloud", _round1_cloud),
    ("subject_panels", _subject_panels),
    ("kinetics", _kinetics),
    ("schottky_panel", _schottky),
    ("perovskite_vacancy_panel", _perovskite_vacancy),
    ("z1", _z1),
    ("z3", _z3),
    ("gpu_ni_uplift", _ni_uplift),
    ("kimi_cross_mlip_v7", _kimi),
    ("mlip-elastic-benchmark", _tensornet),
    ("error_geometry", _error_geometry),
    ("a6_bridge", _a6_bridge),
    ("lammps_validation", _lammps_validation),
    ("nist", _nist),
    ("measurements", _measurements),
)


def scan(sources: SourceSet) -> ScanResult:
    if sources.rhizo is None:
        return ScanResult(errors=["no Rhizo root: predictions cannot be scanned"])
    state = _Scan(sources)
    for name, reader in FAMILIES:
        try:
            reader(state)
        except Exception as exc:  # noqa: BLE001 - one bad family never hides the others
            state.result.errors.append(f"{name}: {type(exc).__name__}: {exc}")
    result = state.result
    result.resources.sort(key=lambda r: (r.kind, r.id))
    result.unmapped = sorted(set(result.unmapped))
    result.errors = sorted(set(result.errors))
    result.scanned = sorted(set(result.scanned))
    return result
