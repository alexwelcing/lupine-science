"""Reference-value adapter: every reference (ground-truth) family in the Rhizo tree.

Emits ``kind="reference"`` resources only, one per (property, material[, method])
reference value, from these families:

* ``data/y_matrix_targets/*.json`` (``lupine.y_matrix_targets.v1``): ``entries``
  with material, structure, property, value, unit, method and
  ``source{citation, doi_or_url}``. The ``unresolved`` arrays are gaps, not
  values: each is recorded in ``unmapped`` as ``unresolved:<file>:<material>/<property>``.
* ``data/candidates/round1_targets.json``, ``round3_targets.json`` and
  ``round4_references.json``: per-candidate ``references`` with ``kind``
  (``exp`` is recorded as method ``experiment``; ``other``, ``exp-derived``
  and ``DFT-PBE-derived`` never certify). A null reference is a recorded gap.
* ``data/candidates/kinetics_targets.json``: per-compound ``entries`` (the
  ``targets`` block repeats the same migration enthalpies and is not read
  twice) and the ``unfindable`` gap list.
* ``distill/benchmarks/nist_populated_all.csv`` and the root
  ``nist_benchmark.csv``: the reference column deduplicated to one resource
  per (material, property). Neither carries a per-value citation, so neither
  certifies.
* the locked campaign panels ``z1_nebdft2k_barriers``,
  ``z1-sign-skew-replication-panel``, ``z1r5_correction_train`` (E_mig per
  NEB path; material is the path's chemical system, the panel's holdout unit),
  ``z2_soc_tc_panel`` (MCA and T_c per 2D magnet) and
  ``z3_catbench_bm_adsorption`` (E_ads per adsorbate-surface pair). A panel
  value certifies only when the lock's ``.sha256`` sidecar matches, its theory
  maps to an accepted reference method and it carries a DOI.
* ``published_reference`` blocks in MLIP result files (gpu_ni_uplift and the
  error-geometry anchors): deduplicated across files and never certified,
  because no per-value citation is recorded.
* ``REFERENCE_C_GPA`` in ``replication/error-geometry/references.py``
  (family ``error_geometry_reference_c``): the module is parsed with ``ast``
  and the table read by literal evaluation; it is never imported or
  executed. Unlabelled tuples are read as (C11, C12, C44); a dict-valued
  entry is read by its keys. Structure comes from the module's FCC/BCC/HCP
  sets, method ``experiment`` only when the module text calls the values
  experimental. The module docstring cites a lineage, not a source per
  value, so a value certifies only when its own entry carries an inline
  comment citation; a docstring figure for an element that disagrees with
  the table is named in the reason. Each note says whether the
  ``published_reference_cij`` value is identical (one shared source).

Certification is fail-closed: a null or non-numeric value, a method outside
``facets.CERTIFIED_REFERENCE_METHODS``, a missing citation, or an absent or
mismatched sidecar on a locked panel each leave ``certified=False`` with the
reason in ``certification``. Source property names go through
``facets.canonical_property``; a panel field may also be looked up with its
unit suffix removed (``reference_barrier_ev`` -> ``barrier``), but the stem
must be a declared alias. Anything else is recorded in ``unmapped``.
"""

from __future__ import annotations

import ast
import csv
import io
import re
import tokenize
from collections import defaultdict
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .. import facets
from ..catalog import ScanResult
from ..lineage import load_json, sha256_file, sidecar_status
from ..model import Resource
from ..sources import SourceSet

NAME = "references"
KIND = "reference"
SOURCE_MAX = 200

Y_MATRIX_DIR = "data/y_matrix_targets"
CAMPAIGN_TARGET_FILES: tuple[str, ...] = (
    "data/candidates/round1_targets.json",
    "data/candidates/round3_targets.json",
    "data/candidates/round4_references.json",
)
KINETICS_FILE = "data/candidates/kinetics_targets.json"
NIST_POPULATED_FILE = "distill/benchmarks/nist_populated_all.csv"
NIST_BENCHMARK_FILE = "nist_benchmark.csv"
Z1_LOCKS: tuple[str, ...] = (
    "data/candidates/z1_nebdft2k_barriers.lock.json",
    "data/candidates/z1-sign-skew-replication-panel.lock.json",
    "data/candidates/z1r5_correction_train.lock.json",
)
Z2_LOCK = "data/candidates/z2_soc_tc_panel.lock.json"
Z2_PROVENANCE = "data/candidates/z2_soc_tc_panel.provenance.json"
Z3_LOCK = "data/candidates/z3_catbench_bm_adsorption.lock.json"
PUBLISHED_REFERENCE_GLOBS: tuple[str, ...] = (
    "data/mlip_benchmarks/*/*_results.json",
    "replication/error-geometry/data/anchors/*_results.json",
)
PUBLISHED_REFERENCE_FAMILY = "published_reference_cij"

ERROR_GEOMETRY_FILE = "replication/error-geometry/references.py"
ERROR_GEOMETRY_TABLE = "REFERENCE_C_GPA"
ERROR_GEOMETRY_FAMILY = "error_geometry_reference_c"
# Unlabelled tuples are read in this order: the order every consumer in the
# replication kit indexes (c = (C11, C12, C44); c[i] / ref[i]) and the
# parameter order of born_stable(c11, c12, c44) in the same module. A tuple
# of any other length is an error, not a guess.
ERROR_GEOMETRY_COLUMNS: tuple[str, ...] = ("C11", "C12", "C44")
# The table name's _GPA suffix and the docstring ("elastic constants in GPa").
ERROR_GEOMETRY_UNIT = "GPa"
# Module-level element sets that record each element's structure.
ERROR_GEOMETRY_STRUCTURE_SETS: dict[str, str] = {"FCC": "fcc", "BCC": "bcc", "HCP": "hcp"}
ERROR_GEOMETRY_CERTIFICATION = "lineage-level citation only (module docstring), no per-value source"
# Tool directives are not citations.
PRAGMA_COMMENTS: tuple[str, ...] = ("noqa", "type:", "pragma", "fmt:", "pylint:")
# What a per-entry citation must contain: a DOI, or an author-year such as
# "Doe & Roe 2001" or "Simmons et al. (1971)".
_CITATION_LIKE = re.compile(
    r"\b10\.\d{4,9}/\S+|\b[A-Z][A-Za-z'-]+(?:\s*(?:&|and)\s*[A-Z][A-Za-z'-]+|\s+et al\.?)?,?\s*\(?(?:19|20)\d{2}\b"
)
_YEAR = re.compile(r"\b(?:1[89]|20)\d{2}\b")
_EXPERIMENTAL = re.compile(r"\bexperiment(?:al|ally|s)?\b", re.IGNORECASE)
_FIGURES = re.compile(r"\d+(?:\.\d+)?(?:/\d+(?:\.\d+)?)+")

NIST_CERTIFICATION = "no per-value citation (NIST/KIM benchmark CSV)"
PUBLISHED_CERTIFICATION = "no per-value citation (published_reference block in an MLIP result file)"

# Shared with the predictions adapter so a reference and its bound cell
# always certify alike.
KIND_METHODS = facets.REFERENCE_KIND_METHODS
KIND_REASONS = facets.REFERENCE_KIND_REASONS
THEORY_METHODS = facets.REFERENCE_THEORY_METHODS
UNIT_SUFFIXES = facets.UNIT_SUFFIXES

# Method id of the Z2 T_c targets (Tiwari et al. Green / MC / RNSW estimates).
Z2_TC_METHOD = "Heisenberg-fit-published"

# Z2 reference fields that describe another field rather than a property.
Z2_DESCRIPTIVE_FIELDS: frozenset[str] = frozenset({"tc_envelope_k", "uncertainty"})


@dataclass
class _Scan:
    """Per-scan state: roots, the result being built and a file-hash cache."""

    sources: SourceSet
    result: ScanResult
    hashes: dict[str, str] = field(default_factory=dict)
    ids: set[str] = field(default_factory=set)
    # published_reference values by (material, property), read once and
    # shared with the error-geometry family for its comparison note.
    published: dict[tuple[str, str], dict[str, Any]] | None = None

    @property
    def root(self) -> Path:
        assert self.sources.rhizo is not None
        return self.sources.rhizo

    def display(self, path: Path) -> str:
        return self.sources.display(path)

    def sha256(self, path: Path) -> str:
        key = str(path)
        if key not in self.hashes:
            self.hashes[key] = sha256_file(path)
        return self.hashes[key]

    def read_json(self, rel: str | Path, required: bool = True) -> tuple[Path, Any] | None:
        path = rel if isinstance(rel, Path) else self.root / rel
        shown = self.display(path) if isinstance(rel, Path) else str(rel)
        if not path.is_file():
            if required:
                self.result.errors.append(f"missing reference family file {shown}")
            return None
        self.result.scanned.append(self.display(path))
        try:
            return path, load_json(path)
        except (OSError, ValueError) as exc:
            self.result.errors.append(f"{shown}: cannot parse JSON ({type(exc).__name__}: {exc})")
            return None

    def read_csv(self, rel: str) -> tuple[Path, list[dict[str, str]]] | None:
        path = self.root / rel
        if not path.is_file():
            self.result.errors.append(f"missing reference family file {rel}")
            return None
        self.result.scanned.append(self.display(path))
        try:
            with path.open(encoding="utf-8-sig", newline="") as handle:
                rows = list(csv.DictReader(handle))
        except (OSError, UnicodeDecodeError, csv.Error) as exc:
            self.result.errors.append(f"{rel}: cannot read CSV ({type(exc).__name__}: {exc})")
            return None
        return path, rows

    def read_text(self, rel: str) -> tuple[Path, str] | None:
        path = self.root / rel
        if not path.is_file():
            self.result.errors.append(f"missing reference family file {rel}")
            return None
        self.result.scanned.append(self.display(path))
        try:
            return path, path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as exc:
            self.result.errors.append(f"{rel}: cannot read ({type(exc).__name__}: {exc})")
            return None

    def unmapped(self, path: Path, name: str) -> None:
        self.result.unmapped.append(f"{self.display(path)}:{name}")

    def unresolved(self, path: Path, material: Any, prop: Any) -> None:
        self.result.unmapped.append(f"unresolved:{self.display(path)}:{material}/{prop}")

    def emit(self, resource: Resource) -> None:
        if resource.id in self.ids:
            self.result.errors.append(f"duplicate reference id {resource.id} ({resource.path})")
            return
        self.ids.add(resource.id)
        self.result.resources.append(resource)


# ---------------------------------------------------------------------------
# Shared helpers
# ---------------------------------------------------------------------------


def _text(value: Any) -> str:
    return value.strip() if isinstance(value, str) else ""


def _truncate(text: str, limit: int = SOURCE_MAX) -> str:
    text = " ".join(text.split())
    return text if len(text) <= limit else text[: limit - 3].rstrip() + "..."


def _is_number(value: Any) -> bool:
    return isinstance(value, (int, float)) and not isinstance(value, bool)


def _value_text(value: Any, unit: Any) -> str:
    unit_text = f" {unit}" if _text(unit) else ""
    return f"value {value}{unit_text}"


def _structure(value: Any) -> str | None:
    text = _text(value).lower()
    return text or None


def _method_for_kind(kind: Any) -> str | None:
    text = _text(kind)
    if not text:
        return None
    return KIND_METHODS.get(text, text)


canonical_field = facets.canonical_field


def certify(
    method: str | None,
    citation: str | None,
    value: Any,
    *,
    has_range: bool = False,
    blockers: tuple[str | None, ...] = (),
) -> tuple[bool, str]:
    """The fail-closed reference gate. Returns (certified, reason)."""
    for blocker in blockers:
        if blocker:
            return False, blocker
    if value is None:
        return False, "value_range only (no point value)" if has_range else "null value"
    if not _is_number(value):
        return False, "non-numeric value"
    if not method:
        return False, "no reference method recorded"
    if method in KIND_REASONS:
        return False, KIND_REASONS[method]
    if not facets.reference_method_certified(method):
        return False, f"method '{method}' is not an accepted reference method"
    if not _text(citation):
        return False, "no citation"
    return True, f"cited {method}"


def _facets(
    *,
    prop: str,
    material: str,
    family: str,
    structure: str | None = None,
    cls: str | None = None,
    method: str | None = None,
    source: str | None = None,
) -> dict[str, Any]:
    out: dict[str, Any] = {"property": prop, "material": material, "family": family}
    if structure:
        out["structure"] = structure
    if cls and cls in facets.CLASSES:
        out["class"] = cls
    if method:
        out["method"] = method
    if source:
        out["source"] = _truncate(source)
    return out


def _lock_state(scan: _Scan, path: Path) -> tuple[dict[str, Any], str | None]:
    """Lineage for a locked panel and the sidecar blocker (None when it matches)."""
    verdict, recorded = sidecar_status(path)
    lineage: dict[str, Any] = {"sha256": scan.sha256(path), "sidecar": verdict}
    if recorded and verdict == "mismatch":
        lineage["sidecar_sha256"] = recorded
    blocker = None if verdict == "match" else f"sha256 sidecar {verdict} for a locked panel"
    return lineage, blocker


def _theory_method(theory: str | None) -> str | None:
    text = _text(theory)
    if not text:
        return None
    return THEORY_METHODS.get(text, _truncate(text, 120))


# ---------------------------------------------------------------------------
# y_matrix_targets
# ---------------------------------------------------------------------------


def scan_y_matrix(scan: _Scan) -> None:
    directory = scan.root / Y_MATRIX_DIR
    if not directory.is_dir():
        scan.result.errors.append(f"missing reference family directory {Y_MATRIX_DIR}")
        return
    files = sorted(directory.glob("*.json"))
    if not files:
        scan.result.errors.append(f"no reference family files in {Y_MATRIX_DIR}")
    for path in files:
        loaded = scan.read_json(path)
        if loaded is None:
            continue
        _, doc = loaded
        try:
            _y_matrix_file(scan, path, doc)
        except (AttributeError, KeyError, TypeError, ValueError) as exc:
            scan.result.errors.append(
                f"{scan.display(path)}: unexpected structure ({type(exc).__name__}: {exc})"
            )


def _y_matrix_file(scan: _Scan, path: Path, doc: dict[str, Any]) -> None:
    entries = doc.get("entries")
    if not isinstance(entries, list):
        scan.result.errors.append(f"{scan.display(path)}: no entries array")
        return
    stem = path.stem
    unresolved = [u for u in doc.get("unresolved") or [] if isinstance(u, dict)]
    for item in unresolved:
        scan.unresolved(path, item.get("material"), item.get("property"))
    file_hash = scan.sha256(path)

    # Two entries with the same (material, property, method) get the structure and
    # the source property name appended to their id, so ids stay unique and stable.
    collisions: dict[tuple[str, str | None, str | None], int] = defaultdict(int)
    for entry in entries:
        if isinstance(entry, dict):
            key3 = (
                _text(entry.get("material")),
                facets.canonical_property(entry.get("property")),
                _text(entry.get("method")) or None,
            )
            collisions[key3] += 1

    for index, entry in enumerate(entries):
        if not isinstance(entry, dict):
            scan.result.errors.append(f"{scan.display(path)}: entries/{index} is not an object")
            continue
        raw_prop = _text(entry.get("property"))
        material = _text(entry.get("material"))
        if not raw_prop or not material:
            scan.result.errors.append(f"{scan.display(path)}: entries/{index} lacks material or property")
            continue
        pid = facets.canonical_property(raw_prop)
        if pid is None:
            scan.unmapped(path, raw_prop)
            continue
        value = entry.get("value")
        if value is None:
            scan.unresolved(path, material, raw_prop)
            continue
        structure = _structure(entry.get("structure"))
        # A polycrystalline sample still belongs to its element's class.
        cls = facets.classify_material(material, None if structure == "polycrystalline" else structure)
        method = _text(entry.get("method")) or None
        source = entry.get("source") if isinstance(entry.get("source"), dict) else {}
        citation = _text(source.get("citation"))
        ok, reason = certify(method, citation, value)
        key = f"{stem}/{material}/{pid}/{method}"
        if collisions[(material, pid, method)] > 1:
            key += f"/{structure}/{raw_prop}"
        caveats = [
            u
            for u in unresolved
            if u.get("material") == material
            and u.get("property") == raw_prop
            and (u.get("method") in (None, method))
        ]
        note = _value_text(value, entry.get("unit"))
        if caveats:
            note += "; caveat recorded in unresolved[]: " + _truncate(_text(caveats[0].get("note")), 160)
        lineage: dict[str, Any] = {"sha256": file_hash, "pointer": f"/entries/{index}"}
        if _text(source.get("doi_or_url")):
            lineage["doi_or_url"] = _text(source.get("doi_or_url"))
        scan.emit(
            Resource(
                id=f"{KIND}:y_matrix_targets:{key}",
                kind=KIND,
                path=scan.display(path),
                facets=_facets(
                    prop=pid,
                    material=material,
                    family="y_matrix_targets",
                    structure=structure,
                    cls=cls,
                    method=method,
                    source=citation,
                ),
                certified=ok,
                certification=reason,
                lineage=lineage,
                note=note,
            )
        )


# ---------------------------------------------------------------------------
# Campaign candidate targets (rounds 1, 3, 4)
# ---------------------------------------------------------------------------


def scan_campaign_targets(scan: _Scan) -> None:
    for rel in CAMPAIGN_TARGET_FILES:
        loaded = scan.read_json(rel)
        if loaded is None:
            continue
        path, doc = loaded
        try:
            _campaign_file(scan, path, doc)
        except (AttributeError, KeyError, TypeError, ValueError) as exc:
            scan.result.errors.append(f"{rel}: unexpected structure ({type(exc).__name__}: {exc})")


def _campaign_file(scan: _Scan, path: Path, doc: dict[str, Any]) -> None:
    family = path.stem
    candidates = doc.get("candidates")
    if not isinstance(candidates, list):
        scan.result.errors.append(f"{scan.display(path)}: no candidates array")
        return
    file_hash = scan.sha256(path)
    for c_index, cand in enumerate(candidates):
        if not isinstance(cand, dict):
            scan.result.errors.append(f"{scan.display(path)}: candidates/{c_index} is not an object")
            continue
        cand_id = _text(cand.get("id"))
        material = _text(cand.get("formula"))
        refs = cand.get("references")
        if not cand_id or not material or not isinstance(refs, dict):
            scan.result.errors.append(
                f"{scan.display(path)}: candidates/{c_index} lacks id, formula or references"
            )
            continue
        structure = _structure(cand.get("structure_type"))
        cls = facets.classify_material(material, structure, _text(cand.get("group")) or None)
        for raw_prop in sorted(refs):
            ref = refs[raw_prop]
            pid = facets.canonical_property(raw_prop)
            if pid is None:
                scan.unmapped(path, raw_prop)
                continue
            if not isinstance(ref, dict) or (ref.get("value") is None and ref.get("value_range") is None):
                scan.unresolved(path, material, raw_prop)
                continue
            method = _method_for_kind(ref.get("kind"))
            citation = _text(ref.get("source"))
            value = ref.get("value")
            ok, reason = certify(method, citation, value, has_range=ref.get("value_range") is not None)
            note = _value_text(value, ref.get("unit"))
            if ok and citation.lower().startswith("derived"):
                note += "; source states the value is derived"
            scan.emit(
                Resource(
                    id=f"{KIND}:{family}:{cand_id}/{pid}",
                    kind=KIND,
                    path=scan.display(path),
                    facets=_facets(
                        prop=pid,
                        material=material,
                        family=family,
                        structure=structure,
                        cls=cls,
                        method=method,
                        source=citation,
                    ),
                    certified=ok,
                    certification=reason,
                    lineage={"sha256": file_hash, "pointer": f"/candidates/{c_index}/references/{raw_prop}"},
                    note=note,
                )
            )


# ---------------------------------------------------------------------------
# Halide kinetics targets
# ---------------------------------------------------------------------------


def scan_kinetics(scan: _Scan) -> None:
    loaded = scan.read_json(KINETICS_FILE)
    if loaded is None:
        return
    path, doc = loaded
    try:
        _kinetics_file(scan, path, doc)
    except (AttributeError, KeyError, TypeError, ValueError) as exc:
        scan.result.errors.append(f"{KINETICS_FILE}: unexpected structure ({type(exc).__name__}: {exc})")


def _kinetics_file(scan: _Scan, path: Path, doc: dict[str, Any]) -> None:
    family = path.stem
    entries = doc.get("entries")
    if not isinstance(entries, dict):
        scan.result.errors.append(f"{scan.display(path)}: no entries object")
        return
    for item in doc.get("unfindable") or []:
        if isinstance(item, dict):
            scan.unresolved(path, item.get("compound"), item.get("property"))
    file_hash = scan.sha256(path)
    default_structure = _structure(doc.get("structure"))
    caveat = _text(doc.get("convention_caveat"))
    for material in sorted(entries):
        block = entries[material]
        if not isinstance(block, dict):
            scan.result.errors.append(f"{scan.display(path)}: entries/{material} is not an object")
            continue
        structure = _structure(block.get("structure")) or default_structure
        cls = facets.classify_material(material, structure)
        for raw_prop in sorted(block):
            ref = block[raw_prop]
            if not isinstance(ref, dict):
                continue  # scalar descriptors such as "structure"
            pid = facets.canonical_property(raw_prop)
            if pid is None:
                scan.unmapped(path, raw_prop)
                continue
            value = ref.get("value")
            if value is None and ref.get("value_range") is None:
                scan.unresolved(path, material, raw_prop)
                continue
            method = _method_for_kind(ref.get("kind"))
            citation = _text(ref.get("source"))
            ok, reason = certify(method, citation, value, has_range=ref.get("value_range") is not None)
            note = (
                _value_text(value, ref.get("unit"))
                if value is not None
                else f"value_range {ref.get('value_range')}"
            )
            if pid == "E_mig" and caveat:
                note += "; " + _truncate(caveat, 160)
            scan.emit(
                Resource(
                    id=f"{KIND}:{family}:{material}/{raw_prop}",
                    kind=KIND,
                    path=scan.display(path),
                    facets=_facets(
                        prop=pid,
                        material=material,
                        family=family,
                        structure=structure,
                        cls=cls,
                        method=method,
                        source=citation,
                    ),
                    certified=ok,
                    certification=reason,
                    lineage={"sha256": file_hash, "pointer": f"/entries/{material}/{raw_prop}"},
                    note=note,
                )
            )


# ---------------------------------------------------------------------------
# NIST / KIM benchmark CSVs (uncited per value)
# ---------------------------------------------------------------------------


def scan_nist_populated(scan: _Scan) -> None:
    # distill/benchmarks/README.md documents the reference column as experimental.
    _nist_csv(scan, NIST_POPULATED_FILE, "nist_populated_all", method="experiment")


def scan_nist_benchmark(scan: _Scan) -> None:
    # The root CSV does not state a reference method; none is recorded.
    _nist_csv(scan, NIST_BENCHMARK_FILE, "nist_benchmark", method=None)


def _nist_csv(scan: _Scan, rel: str, family: str, method: str | None) -> None:
    loaded = scan.read_csv(rel)
    if loaded is None:
        return
    path, rows = loaded
    required = {"material", "property", "reference", "unit"}
    if rows and not required.issubset(rows[0].keys()):
        scan.result.errors.append(f"{rel}: missing columns {sorted(required - set(rows[0].keys()))}")
        return
    grouped: dict[tuple[str, str], dict[str, Any]] = {}
    for row in rows:
        material = _text(row.get("material"))
        raw_prop = _text(row.get("property"))
        if not material or not raw_prop:
            continue
        pid = facets.canonical_property(raw_prop)
        if pid is None:
            scan.unmapped(path, raw_prop)
            continue
        slot = grouped.setdefault((material, pid), {"values": set(), "rows": 0, "raw": raw_prop})
        slot["rows"] += 1
        reference = _text(row.get("reference"))
        if reference:
            slot["values"].add((reference, _text(row.get("unit"))))
    file_hash = scan.sha256(path)
    for (material, pid), slot in sorted(grouped.items()):
        values = sorted(slot["values"])
        if not values:
            scan.unresolved(path, material, slot["raw"])
            continue
        blocker = NIST_CERTIFICATION
        note = "; ".join(_value_text(v, u) for v, u in values)
        if len(values) > 1:
            note = "conflicting reference values in the CSV: " + note
        ok, reason = certify(method, None, _parse_float(values[0][0]), blockers=(blocker,))
        scan.emit(
            Resource(
                id=f"{KIND}:{family}:{material}/{pid}",
                kind=KIND,
                path=scan.display(path),
                facets=_facets(
                    prop=pid,
                    material=material,
                    family=family,
                    cls=facets.classify_material(material),
                    method=method,
                ),
                certified=ok,
                certification=reason,
                count=slot["rows"],
                lineage={"sha256": file_hash, "rows": slot["rows"]},
                note=note,
            )
        )


def _parse_float(text: str) -> float | None:
    try:
        return float(text)
    except ValueError:
        return None


# ---------------------------------------------------------------------------
# Locked campaign panels
# ---------------------------------------------------------------------------


def scan_z1_panels(scan: _Scan) -> None:
    loaded: list[tuple[Path, dict[str, Any]]] = []
    for rel in Z1_LOCKS:
        got = scan.read_json(rel)
        if got is None:
            continue
        path, doc = got
        if not isinstance(doc, dict):
            scan.result.errors.append(f"{rel}: lock is not an object")
            continue
        loaded.append((path, doc))
    # A panel that omits its theory inherits it only from a sibling lock that
    # records the same LiTraj source archive (identical sha256).
    theory_by_archive: dict[str, str] = {}
    for _, doc in loaded:
        prov = doc.get("reference_provenance") or {}
        archive, theory = _text(prov.get("source_archive_sha256")), _text(prov.get("theory"))
        if archive and theory:
            theory_by_archive.setdefault(archive, theory)
    for path, doc in loaded:
        try:
            _z1_lock(scan, path, doc, theory_by_archive)
        except (AttributeError, KeyError, TypeError, ValueError) as exc:
            scan.result.errors.append(
                f"{scan.display(path)}: unexpected structure ({type(exc).__name__}: {exc})"
            )


def _z1_lock(scan: _Scan, path: Path, doc: dict[str, Any], theory_by_archive: dict[str, str]) -> None:
    family = path.name.removesuffix(".lock.json")
    prov = doc.get("reference_provenance") or {}
    theory = _text(prov.get("theory"))
    inherited = False
    if not theory:
        theory = theory_by_archive.get(_text(prov.get("source_archive_sha256")), "")
        inherited = bool(theory)
    method = _theory_method(theory)
    doi = _text(prov.get("doi"))
    source = (
        f"{_text(prov.get('dataset')) or 'unnamed dataset'}; doi:{doi}" if doi else _text(prov.get("dataset"))
    )
    lineage_base, sidecar_blocker = _lock_state(scan, path)
    if _text(prov.get("source_archive_sha256")):
        lineage_base["source_archive_sha256"] = _text(prov.get("source_archive_sha256"))
    paths = doc.get("paths")
    if not isinstance(paths, list):
        scan.result.errors.append(f"{scan.display(path)}: no paths array")
        return
    for index, item in enumerate(paths):
        if not isinstance(item, dict):
            scan.result.errors.append(f"{scan.display(path)}: paths/{index} is not an object")
            continue
        path_id = _text(item.get("path_id"))
        chemistry = _text(item.get("chemical_system"))
        if not path_id or not chemistry:
            scan.result.errors.append(f"{scan.display(path)}: paths/{index} lacks path_id or chemical_system")
            continue
        value_fields = sorted(k for k in item if canonical_field(k) is not None and _is_value_field(k))
        if not value_fields:
            scan.unmapped(path, "paths/*/reference_barrier_ev")
            continue
        raw_field = value_fields[0]
        pid = canonical_field(raw_field)
        assert pid is not None
        value = item.get(raw_field)
        if value is None:
            scan.unresolved(path, chemistry, raw_field)
            continue
        ok, reason = certify(method, doi, value, blockers=(sidecar_blocker,))
        note = f"{_value_text(value, 'eV')}; path {path_id}"
        if _text(item.get("material_id")):
            note += f" ({_text(item.get('material_id'))})"
        if _text(item.get("split")):
            note += f"; split {_text(item.get('split'))}"
        if inherited:
            note += "; theory taken from a sibling lock with the same source archive sha256"
        scan.emit(
            Resource(
                id=f"{KIND}:{family}:{path_id}",
                kind=KIND,
                path=scan.display(path),
                facets=_facets(
                    prop=pid,
                    material=chemistry,
                    family=family,
                    cls=facets.classify_material(chemistry, None, "li-ion-conductors"),
                    method=method,
                    source=source,
                ),
                certified=ok,
                certification=reason,
                lineage={**lineage_base, "pointer": f"/paths/{index}/{raw_field}"},
                note=note,
            )
        )


def _is_value_field(name: str) -> bool:
    return name.lower().startswith("reference_")


def scan_z2_panel(scan: _Scan) -> None:
    got = scan.read_json(Z2_LOCK)
    if got is None:
        return
    path, doc = got
    try:
        _z2_lock(scan, path, doc)
    except (AttributeError, KeyError, TypeError, ValueError) as exc:
        scan.result.errors.append(f"{Z2_LOCK}: unexpected structure ({type(exc).__name__}: {exc})")


def _z2_lock(scan: _Scan, path: Path, doc: dict[str, Any]) -> None:
    family = path.name.removesuffix(".lock.json")
    prov = doc.get("reference_provenance") or {}
    doi = _text(prov.get("doi"))
    parts = [_text(prov.get("authors")), _text(prov.get("article")), _text(prov.get("supplement_table"))]
    source = ", ".join(p for p in parts if p) + (f"; doi:{doi}" if doi else "")
    mca_method = _theory_method(prov.get("c2db_mae_method"))
    lineage_base, sidecar_blocker = _lock_state(scan, path)
    mae_sources = _z2_mae_sources(scan, path)
    materials = doc.get("materials")
    if not isinstance(materials, list):
        scan.result.errors.append(f"{scan.display(path)}: no materials array")
        return
    for index, item in enumerate(materials):
        if not isinstance(item, dict) or not isinstance(item.get("reference"), dict):
            scan.result.errors.append(f"{scan.display(path)}: materials/{index} lacks a reference object")
            continue
        material = _text(item.get("formula"))
        if not material:
            scan.result.errors.append(f"{scan.display(path)}: materials/{index} lacks a formula")
            continue
        ref = item["reference"]
        structure = _structure(item.get("lattice"))
        grouped: dict[str, list[str]] = defaultdict(list)
        for name in sorted(ref):
            if name in Z2_DESCRIPTIVE_FIELDS:
                continue
            pid = canonical_field(name)
            if pid is None:
                scan.unmapped(path, name)
                continue
            grouped[pid].append(name)
        for pid in sorted(grouped):
            names = grouped[pid]
            if pid == "T_c":
                _z2_tc(
                    scan,
                    path,
                    family,
                    index,
                    item,
                    ref,
                    names,
                    structure,
                    source,
                    doi,
                    lineage_base,
                    sidecar_blocker,
                )
                continue
            values = [ref[n] for n in names if ref[n] is not None]
            if not values:
                scan.unresolved(path, material, "/".join(names))
                continue
            method = mca_method if pid == "MCA" else None
            row_source, row_doi, row_blocker = source, doi, None
            if pid == "MCA":
                # The MAE fields come from C2DB, not from the Tc article: cite
                # the provenance sidecar's mae_source, or nothing.
                row_source, row_doi, row_blocker = mae_sources.get(material) or mae_sources["*"]
            ok, reason = certify(method, row_doi, values[0], blockers=(sidecar_blocker, row_blocker))
            note = "; ".join(f"{n} {ref[n]}" for n in names)
            if _text(item.get("c2db_uid")):
                note += f"; C2DB {_text(item.get('c2db_uid'))}"
            scan.emit(
                Resource(
                    id=f"{KIND}:{family}:{material}/{pid}",
                    kind=KIND,
                    path=scan.display(path),
                    facets=_facets(
                        prop=pid,
                        material=material,
                        family=family,
                        structure=structure,
                        cls=facets.classify_material(material, structure, "2d-magnets"),
                        method=method,
                        source=row_source,
                    ),
                    certified=ok,
                    certification=reason,
                    lineage={**lineage_base, "pointer": f"/materials/{index}/reference"},
                    note=note,
                )
            )


def _z2_mae_sources(scan: _Scan, lock_path: Path) -> dict[str, tuple[str, str, str | None]]:
    """formula -> (source, doi, blocker) for the MAE fields, from the provenance sidecar.

    The key "*" carries a file-level blocker (missing, unparsable or drifted
    sidecar) for formulas the sidecar does not list. The sidecar must also
    pin the lock bytes it was transcribed for (``panel.sha256``, as Rhizo's
    own panel test asserts): a lock edited and re-hashed after the
    transcription no longer holds the values the citation names.
    """
    got = scan.read_json(Z2_PROVENANCE, required=False)
    if got is None:
        state = "unparsable" if (scan.root / Z2_PROVENANCE).is_file() else "missing"
        return {"*": ("", "", f"no MAE source: {Z2_PROVENANCE} is {state}")}
    path, doc = got
    _lineage, blocker = _lock_state(scan, path)
    blocker = blocker and f"{blocker} ({Z2_PROVENANCE})"
    panel = doc.get("panel") if isinstance(doc, dict) else None
    pinned = _text(panel.get("sha256")) if isinstance(panel, dict) else ""
    actual = scan.sha256(lock_path)
    if not blocker and (not isinstance(panel, dict) or _text(panel.get("path")) != Z2_LOCK or pinned != actual):
        blocker = f"{Z2_PROVENANCE} pins {Z2_LOCK} at {pinned or 'no hash'}, not {actual}"
    out: dict[str, tuple[str, str, str | None]] = {"*": ("", "", blocker or "no MAE source recorded in the provenance sidecar")}
    entries = doc.get("entries") if isinstance(doc, dict) else None
    for entry in entries if isinstance(entries, list) else []:
        if not isinstance(entry, dict) or not isinstance(entry.get("mae_source"), dict):
            continue
        formula = _text(entry.get("formula"))
        mae = entry["mae_source"]
        doi = _text(mae.get("doi"))
        parts = [_text(mae.get("database")), _text(mae.get("url"))]
        source = ", ".join(p for p in parts if p) + (f"; doi:{doi}" if doi else "")
        if formula:
            out[formula] = (source, doi, blocker)
    return out


def _z2_tc(
    scan: _Scan,
    path: Path,
    family: str,
    index: int,
    item: dict[str, Any],
    ref: dict[str, Any],
    names: list[str],
    structure: str | None,
    source: str,
    doi: str,
    lineage_base: dict[str, Any],
    sidecar_blocker: str | None,
) -> None:
    material = _text(item.get("formula"))
    raw = ref[names[0]]
    if isinstance(raw, dict):
        # The registered secondary metric is the RNSW value; the rest is the envelope.
        value = raw.get("rnsw")
        note = "T_c " + ", ".join(f"{k} {raw[k]}" for k in sorted(raw)) + " K"
    else:
        value = raw
        note = _value_text(raw, "K")
    if value is None:
        scan.unresolved(path, material, names[0])
        return
    if ref.get("tc_envelope_k") is not None:
        note += f"; envelope {ref.get('tc_envelope_k')} K"
    # The values are Tiwari et al.'s nearest-neighbour Heisenberg estimates
    # (the registered target is RNSW); "published_method_envelope" names the
    # uncertainty (the spread across those methods), not the method.
    uncertainty = ref.get("uncertainty") if isinstance(ref.get("uncertainty"), dict) else {}
    kind = _text(uncertainty.get("kind"))
    method = Z2_TC_METHOD if kind == "published_method_envelope" else (kind or None)
    ok, reason = certify(method, doi, value, blockers=(sidecar_blocker,))
    scan.emit(
        Resource(
            id=f"{KIND}:{family}:{material}/T_c",
            kind=KIND,
            path=scan.display(path),
            facets=_facets(
                prop="T_c",
                material=material,
                family=family,
                structure=structure,
                cls=facets.classify_material(material, structure, "2d-magnets"),
                method=method,
                source=source,
            ),
            certified=ok,
            certification=reason,
            lineage={**lineage_base, "pointer": f"/materials/{index}/reference/{names[0]}"},
            note=note,
        )
    )


def scan_z3_panel(scan: _Scan) -> None:
    got = scan.read_json(Z3_LOCK)
    if got is None:
        return
    path, doc = got
    try:
        _z3_lock(scan, path, doc)
    except (AttributeError, KeyError, TypeError, ValueError) as exc:
        scan.result.errors.append(f"{Z3_LOCK}: unexpected structure ({type(exc).__name__}: {exc})")


def _z3_lock(scan: _Scan, path: Path, doc: dict[str, Any]) -> None:
    family = path.name.removesuffix(".lock.json")
    prov = doc.get("reference_provenance") or {}
    doi = _text(prov.get("dataset_doi")) or _text(prov.get("original_publication_doi"))
    source = _text(prov.get("dataset")) or "unnamed dataset"
    if _text(prov.get("dataset_doi")):
        source += f"; doi:{_text(prov.get('dataset_doi'))}"
    if _text(prov.get("original_publication_doi")):
        source += f"; original publication doi:{_text(prov.get('original_publication_doi'))}"
    method = _theory_method(prov.get("theory"))
    lineage_base, sidecar_blocker = _lock_state(scan, path)
    candidates = doc.get("candidates")
    if not isinstance(candidates, list):
        scan.result.errors.append(f"{scan.display(path)}: no candidates array")
        return
    for index, item in enumerate(candidates):
        if not isinstance(item, dict) or not isinstance(item.get("reference"), dict):
            scan.result.errors.append(f"{scan.display(path)}: candidates/{index} lacks a reference object")
            continue
        cand_id = _text(item.get("candidate_id"))
        if not cand_id:
            scan.result.errors.append(f"{scan.display(path)}: candidates/{index} lacks a candidate_id")
            continue
        ref = item["reference"]
        value_fields = sorted(k for k in ref if canonical_field(k) is not None)
        if not value_fields:
            scan.unmapped(path, "candidates/*/reference")
            continue
        raw_field = value_fields[0]
        pid = canonical_field(raw_field)
        assert pid is not None
        value = ref.get(raw_field)
        if value is None:
            scan.unresolved(path, cand_id, raw_field)
            continue
        ok, reason = certify(method, doi, value, blockers=(sidecar_blocker,))
        note = (
            f"{_value_text(value, 'eV')}; {_text(item.get('adsorbate_formula'))} on "
            f"{_text(item.get('surface_element'))} {_text(item.get('surface_facet'))}; split {_text(item.get('split'))}"
        )
        scan.emit(
            Resource(
                id=f"{KIND}:{family}:{cand_id}",
                kind=KIND,
                path=scan.display(path),
                facets=_facets(
                    prop=pid,
                    material=cand_id,
                    family=family,
                    structure=_structure(item.get("surface_facet")),
                    cls=facets.classify_material(cand_id, None, "adsorbate-surfaces"),
                    method=method,
                    source=source,
                ),
                certified=ok,
                certification=reason,
                lineage={**lineage_base, "pointer": f"/candidates/{index}/reference/{raw_field}"},
                note=note,
            )
        )


# ---------------------------------------------------------------------------
# published_reference blocks in MLIP result files
# ---------------------------------------------------------------------------


def _published_grouped(scan: _Scan) -> dict[tuple[str, str], dict[str, Any]]:
    """published_reference values by (material, property): repr values and files. Read once per scan."""
    if scan.published is not None:
        return scan.published
    files = sorted(
        {p for pattern in PUBLISHED_REFERENCE_GLOBS for p in scan.root.glob(pattern) if p.is_file()}
    )
    grouped: dict[tuple[str, str], dict[str, Any]] = {}
    for path in files:
        got = scan.read_json(path, required=False)
        if got is None:
            continue
        _, doc = got
        block = doc.get("published_reference") if isinstance(doc, dict) else None
        if not isinstance(block, dict):
            continue
        for material in sorted(block):
            props = block[material]
            if not isinstance(props, dict):
                scan.result.errors.append(
                    f"{scan.display(path)}: published_reference/{material} is not an object"
                )
                continue
            for raw_prop in sorted(props):
                pid = facets.canonical_property(raw_prop)
                if pid is None:
                    scan.unmapped(path, raw_prop)
                    continue
                slot = grouped.setdefault((material, pid), {"values": set(), "files": set()})
                slot["values"].add(repr(props[raw_prop]))
                slot["files"].add(scan.display(path))
    scan.published = grouped
    return grouped


def scan_published_reference(scan: _Scan) -> None:
    for (material, pid), slot in sorted(_published_grouped(scan).items()):
        files_shown = sorted(slot["files"])
        values = sorted(slot["values"])
        note = (
            f"value {', '.join(values)} GPa"
            if pid in facets.ELASTIC_PROPERTIES
            else f"value {', '.join(values)}"
        )
        if len(values) > 1:
            note = "conflicting values across files: " + note
        note += f"; carried identically by {len(files_shown)} file(s)" if len(values) == 1 else ""
        first = values[0]
        ok, reason = certify(None, None, _parse_float(first), blockers=(PUBLISHED_CERTIFICATION,))
        scan.emit(
            Resource(
                id=f"{KIND}:{PUBLISHED_REFERENCE_FAMILY}:{material}/{pid}",
                kind=KIND,
                path=files_shown[0],
                facets=_facets(
                    prop=pid,
                    material=material,
                    family=PUBLISHED_REFERENCE_FAMILY,
                    cls=facets.classify_material(material),
                ),
                certified=ok,
                certification=reason,
                count=len(files_shown),
                lineage={"files": files_shown, "pointer": f"/published_reference/{material}"},
                note=note,
            )
        )


# ---------------------------------------------------------------------------
# REFERENCE_C_GPA in the error-geometry replication kit (Python source)
# ---------------------------------------------------------------------------
# The module is parsed, never imported: ast.parse and ast.literal_eval run no
# Rhizo code, and comments come from the tokenizer. Its docstring claims the
# table is identical to REFERENCE_ELASTIC_GPA in tools/mlip_kimi_evidence.py;
# that file holds different values for most elements, so the claim is not
# relied on here.


def scan_error_geometry_reference(scan: _Scan) -> None:
    loaded = scan.read_text(ERROR_GEOMETRY_FILE)
    if loaded is None:
        return
    path, text = loaded
    try:
        tree = ast.parse(text, filename=ERROR_GEOMETRY_FILE)
    except (SyntaxError, ValueError) as exc:
        scan.result.errors.append(f"{ERROR_GEOMETRY_FILE}: cannot parse Python ({type(exc).__name__}: {exc})")
        return
    try:
        _error_geometry_module(scan, path, text, tree)
    except (AttributeError, KeyError, TypeError, ValueError) as exc:
        scan.result.errors.append(
            f"{ERROR_GEOMETRY_FILE}: unexpected structure ({type(exc).__name__}: {exc})"
        )


def _comment_lines(text: str) -> dict[int, tuple[str, bool]]:
    """Comment text by line, with whether it stands on its own line. Nothing is executed."""
    out: dict[int, tuple[str, bool]] = {}
    try:
        for tok in tokenize.generate_tokens(io.StringIO(text).readline):
            if tok.type != tokenize.COMMENT:
                continue
            body = tok.string.lstrip("#").strip()
            if body and not body.lower().startswith(PRAGMA_COMMENTS):
                out[tok.start[0]] = (body, tok.line.lstrip().startswith("#"))
    except (tokenize.TokenError, SyntaxError):
        pass
    return out


def _module_assignments(tree: ast.Module) -> dict[str, list[ast.Assign | ast.AnnAssign]]:
    """Top-level assignments to a plain name (nothing nested, nothing conditional)."""
    out: dict[str, list[ast.Assign | ast.AnnAssign]] = defaultdict(list)
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    out[target.id].append(node)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name) and node.value is not None:
            out[node.target.id].append(node)
    return out


def _literal(node: ast.AST | None) -> Any:
    """ast.literal_eval with every failure as ValueError."""
    if node is None:
        raise ValueError("no value")
    try:
        return ast.literal_eval(node)
    except (ValueError, TypeError, SyntaxError, MemoryError, RecursionError) as exc:
        raise ValueError(f"not a literal at line {getattr(node, 'lineno', '?')}") from exc


def _citation_text(text: str) -> str:
    """The sentences of ``text`` that carry a year: what the module offers as a citation."""
    sentences = re.split(r"(?<=[.!?])\s+", " ".join(text.split()))
    return " ".join(s for s in sentences if _YEAR.search(s))


def _element_mention(text: str, element: str) -> str:
    """A docstring phrase naming one element's own source ("Cr from the ..."), or ''."""
    match = re.search(rf"(?<![A-Za-z]){re.escape(element)}(?![a-z]) from [^;()\n]+", text)
    return match.group(0).strip() if match else ""


def _published_comparison(scan: _Scan, material: str, pid: str, value: Any) -> str:
    slot = _published_grouped(scan).get((material, pid))
    if slot is None or not _is_number(value):
        return ""
    files = len(slot["files"])
    if {_parse_float(v) for v in slot["values"]} == {float(value)}:
        return f"; identical to {PUBLISHED_REFERENCE_FAMILY} ({files} MLIP result file(s)): one shared source"
    return f"; differs from {PUBLISHED_REFERENCE_FAMILY} ({', '.join(sorted(slot['values']))})"


def _error_geometry_module(scan: _Scan, path: Path, text: str, tree: ast.Module) -> None:
    shown = scan.display(path)
    assigned = _module_assignments(tree)
    statements = assigned.get(ERROR_GEOMETRY_TABLE, [])
    if len(statements) != 1 or not isinstance(statements[0].value, ast.Dict):
        found = f"{len(statements)} assignments" if len(statements) != 1 else "a non-literal value"
        scan.result.errors.append(
            f"{shown}: expected one module-level dict literal {ERROR_GEOMETRY_TABLE}, found {found}"
        )
        return
    statement = statements[0]
    table = statement.value
    assert isinstance(table, ast.Dict)
    comments = _comment_lines(text)

    # Table-level text: the module docstring, the comment block directly above
    # the assignment and a comment on its opening line.
    first_key_line = next((k.lineno for k in table.keys if k is not None), None)
    above: list[str] = []
    line = statement.lineno - 1
    while line in comments and comments[line][1]:
        above.insert(0, comments[line][0])
        line -= 1
    if statement.lineno in comments and statement.lineno != first_key_line:
        above.append(comments[statement.lineno][0])
    doc = " ".join((ast.get_docstring(tree) or "").split())
    table_text = " ".join([doc, *above]).strip()
    lineage_citation = _citation_text(table_text)

    structures: dict[str, set[str]] = defaultdict(set)
    for set_name, label in ERROR_GEOMETRY_STRUCTURE_SETS.items():
        for node in assigned.get(set_name, []):
            try:
                members = _literal(node.value)
            except ValueError as exc:
                scan.result.errors.append(f"{shown}: {set_name} {exc}")
                continue
            if isinstance(members, (set, frozenset, list, tuple)):
                for member in members:
                    if isinstance(member, str):
                        structures[member].add(label)

    file_hash = scan.sha256(path)
    for key_node, value_node in zip(table.keys, table.values):
        if key_node is None:
            scan.result.errors.append(
                f"{shown}: {ERROR_GEOMETRY_TABLE} unpacks another mapping at line {value_node.lineno}; "
                "not read"
            )
            continue
        try:
            element = _literal(key_node)
            value = _literal(value_node)
        except ValueError as exc:
            scan.result.errors.append(f"{shown}: {ERROR_GEOMETRY_TABLE} entry {exc}")
            continue
        if not isinstance(element, str) or not element.strip():
            scan.result.errors.append(
                f"{shown}: {ERROR_GEOMETRY_TABLE} key at line {key_node.lineno} is not an element name"
            )
            continue
        if isinstance(value, dict):
            cells = [(str(k), str(k), value[k]) for k in sorted(value, key=str)]
        elif isinstance(value, (tuple, list)) and len(value) == len(ERROR_GEOMETRY_COLUMNS):
            cells = [(col, str(i), v) for i, (col, v) in enumerate(zip(ERROR_GEOMETRY_COLUMNS, value))]
        else:
            columns = ", ".join(ERROR_GEOMETRY_COLUMNS)
            scan.result.errors.append(
                f"{shown}: {ERROR_GEOMETRY_TABLE}[{element!r}] is not a ({columns}) tuple or a labelled dict"
            )
            continue
        # An inline comment on the entry's own lines is that entry's citation.
        last = value_node.end_lineno or value_node.lineno
        entry_comment = "; ".join(
            comments[n][0] for n in range(key_node.lineno, last + 1) if n in comments
        )
        method = "experiment" if _EXPERIMENTAL.search(f"{table_text} {entry_comment}") else None
        found = structures.get(element, set())
        structure = next(iter(found)) if len(found) == 1 else None
        cls = facets.classify_material(element, structure)
        mention = _element_mention(doc, element)
        figures_match = _FIGURES.search(mention)
        figures = [float(f) for f in figures_match.group(0).split("/")] if figures_match else []
        for raw_name, locator, cell in cells:
            pid = facets.canonical_property(raw_name)
            if pid is None:
                scan.unmapped(path, raw_name)
                continue
            if cell is None:
                scan.unresolved(path, element, raw_name)
                continue
            mismatch = None
            if len(figures) == len(ERROR_GEOMETRY_COLUMNS) and pid in ERROR_GEOMETRY_COLUMNS:
                figure = figures[ERROR_GEOMETRY_COLUMNS.index(pid)]
                if _is_number(cell) and float(cell) != figure:
                    mismatch = f"the docstring gives {element} {pid} as {figure:g}, the table holds {cell}"
            # A row comment counts only when it reads as a citation (a DOI or
            # an author-year), so a remark such as "approx." never certifies.
            entry_citation = entry_comment if _CITATION_LIKE.search(entry_comment) else ""
            comment_blocker = (
                "inline comment is not a citation (no DOI or author-year)" if entry_comment and not entry_citation else None
            )
            lineage_blocker = ERROR_GEOMETRY_CERTIFICATION if lineage_citation and not entry_citation else None
            blocker = "; ".join(b for b in (comment_blocker, lineage_blocker, mismatch) if b) or None
            ok, reason = certify(method, entry_citation or None, cell, blockers=(blocker,))
            note = _value_text(cell, ERROR_GEOMETRY_UNIT)
            if entry_comment:
                note += f"; inline comment: {_truncate(entry_comment, 120)}"
            if mention:
                note += f"; docstring: '{_truncate(mention, 120)}'"
            if len(found) > 1:
                note += f"; listed under several structures ({', '.join(sorted(found))})"
            note += _published_comparison(scan, element, pid, cell)
            scan.emit(
                Resource(
                    id=f"{KIND}:{ERROR_GEOMETRY_FAMILY}:{element}/{pid}",
                    kind=KIND,
                    path=shown,
                    facets=_facets(
                        prop=pid,
                        material=element,
                        family=ERROR_GEOMETRY_FAMILY,
                        structure=structure,
                        cls=cls,
                        method=method,
                        source=entry_comment or lineage_citation,
                    ),
                    certified=ok,
                    certification=reason,
                    lineage={
                        "sha256": file_hash,
                        "pointer": f"/{ERROR_GEOMETRY_TABLE}/{element}/{locator}",
                        "line": key_node.lineno,
                    },
                    note=note,
                )
            )


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------

FAMILY_SCANNERS: tuple[Callable[[_Scan], None], ...] = (
    scan_y_matrix,
    scan_campaign_targets,
    scan_kinetics,
    scan_nist_populated,
    scan_nist_benchmark,
    scan_z1_panels,
    scan_z2_panel,
    scan_z3_panel,
    scan_published_reference,
    scan_error_geometry_reference,
)


def scan(sources: SourceSet) -> ScanResult:
    result = ScanResult()
    if sources.rhizo is None:
        result.errors.append("no Rhizo root: reference families cannot be scanned")
        return result
    state = _Scan(sources=sources, result=result)
    for scanner in FAMILY_SCANNERS:
        try:
            scanner(state)
        except Exception as exc:  # noqa: BLE001 - one bad family never hides the others
            result.errors.append(f"{scanner.__name__}: {type(exc).__name__}: {exc}")
    result.resources.sort(key=lambda r: r.id)
    result.unmapped = sorted(set(result.unmapped))
    result.errors = sorted(set(result.errors))
    result.scanned = sorted(set(result.scanned))
    return result
