"""Capability, model and gate adapter: what the Rhizo tree can compute, with what, under which gates.

Everything here is read from code and configuration, never from prose (the
READMEs and playbooks drift; the constants do not). Rhizo source is parsed
with :mod:`ast` and regular expressions only: nothing from Rhizo is imported,
so the adapter runs without ase, torch or a GPU.

``kind="capability"`` (one resource per capability id in
``facets.CAPABILITIES`` that the code proves exists):

* ``python/lupine_distill/statics/__init__.py`` exports (``compute_lattice``
  ... ``compute_migration_barrier``, ``build_rss_supercell``). An export
  counts only when the module it is imported from defines it. Structure
  types come from the code constants ``SUPPORTED_STRUCTURE_TYPES``,
  ``_ELEMENTAL_TYPES`` (single-element cells: the elemental vacancy),
  their complement (compound cells: referenced vacancy and formation
  enthalpy, both of which reject formulas with fewer than two elements),
  ``SUPPORTED_SURFACES``, ``_SCHOTTKY_TYPES``, ``_HOP_STRUCTURE_TYPES`` (plus
  fcc when ``build_fcc_vacancy_hop`` is exported), ``RSS_STRUCTURE_TYPES``
  and the slab builder call of the stacking-fault calculator. Properties are
  the ``facets.CAPABILITIES`` entry plus any field of the result
  dataclass's ``to_dict`` values that resolves through
  ``facets.canonical_property`` (unit suffix removed); surface properties
  come from the Miller indices in ``SUPPORTED_SURFACES``.
* the cloud MLIP cell runner (``lane.cloud.mlip_cells``): the row ids it
  dispatches, read from ``fixture_contract.ROW_IDS`` and
  ``z1_barrier.BARRIER_ROW_ID``; the single-point adsorption row
  (``calc.adsorption.single_point``); the GPAW sparse-DFT row (``dft.gpaw``,
  ``z1_sparse_dft.SPARSE_DFT_ROW_ID`` plus a ``gpaw==`` image pin); the Z2
  spin-orbit row (``dft.gpaw.soc``, ``z2_soc_tc.SOC_TC_ROW_ID``, properties
  from the keys ``derive_spin_observables`` returns).
* ``gcp/compute/property_recipes.py`` ``RECIPES`` (``lammps.classical``):
  properties are the keys each recipe's extractor returns; a recipe whose
  extractor returns only ``{}`` is a stub and contributes nothing.
* ``tools/mlip_md_local.py`` (``calc.md``) and ``lean-spec/lakefile.toml``
  (``lean.build``).
* known gaps: ``calc.phonon`` is emitted *uncertified* when the only phonon
  code is archived or the ``phonon_dos`` benchmark is served only by the mock
  backend; the other known-gap ids are emitted only if a matching statics
  export appears.

Certification is fail-closed: ``certified=True`` needs the implementation
*and* at least one test file (``python/tests``, ``tools/**/test_*``,
``gcp/**/test_*``) that references it. Archived, mock-only or untested code
is emitted with ``certified=False`` and the reason.

``kind="model"`` (one resource per canonical model id): from
``gcp/mlip-cell-runner/backend_catalog.json`` (cloud), the ``MODEL_REGISTRY``
dicts of the local statics scripts, the ``available_models`` and
``exclusions`` of ``campaigns/v1`` manifests, and the per-MLIP
``enabled``/``blocked_reason`` of the evidence-campaign configs. A model is
usable (``certified``) only when at least one lane is open and a campaign
manifest pins its artifact hash; an HTTP 403 recorded in the catalog notes
closes every lane, a recorded hold closes the cloud lane and a
``local_windows`` status of ``blocked`` closes the local lane. Features are
only what catalog labels or notes state (spin, magmom, SOC, dispersion).

``kind="gate"``: the newest ``data/discovery_gates/thresholds.v<N>.json``
(one resource per class and property, ``gate_type="thresholds"``) and
``licenses.v<N>.json`` (``gate_type="license"``, status as recorded with the
program overrides applied as a ceiling that never erases an
anti-correlated warning). A class entry that its registry marks
provisional or in-sample is emitted uncertified.
"""

from __future__ import annotations

import ast
import re
from collections import defaultdict
from collections.abc import Callable, Iterable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .. import facets
from ..catalog import ScanResult
from ..lineage import load_json, sha256_file, sidecar_status
from ..model import Resource
from ..sources import SourceSet, engine_owned

NAME = "capabilities"
NOTE_MAX = 200

# ---------------------------------------------------------------------------
# Source locations (repo-relative)
# ---------------------------------------------------------------------------

PYTHON_ROOT = "python"
STATICS_DIR = "python/lupine_distill/statics"
STATICS_INIT = f"{STATICS_DIR}/__init__.py"
FIXTURE_CONTRACT = "python/lupine_distill/fixture_contract.py"
SUITE_MODULE = "python/lupine_distill/suite.py"
BACKENDS_DIR = "python/lupine_distill/backends"
CELL_RUNNER = "gcp/mlip-cell-runner/mlip_cell_runner.py"
Z1_BARRIER = "gcp/mlip-cell-runner/z1_barrier.py"
Z1_SPARSE_DFT = "gcp/mlip-cell-runner/z1_sparse_dft.py"
Z2_SOC_TC = "gcp/mlip-cell-runner/z2_soc_tc.py"
SPARSE_DFT_DOCKERFILE = "gcp/sparse-dft-pilot/Dockerfile"
Z2_DOCKERFILE = "gcp/mlip-cell-runner/Dockerfile.z2"
LAMMPS_RECIPES = "gcp/compute/property_recipes.py"
MD_HARNESS = "tools/mlip_md_local.py"
LAKEFILE = "lean-spec/lakefile.toml"
LEAN_WORKFLOW = ".github/workflows/lean-spec.yml"
ARCHIVE_DIR = "archive"

BACKEND_CATALOG = "gcp/mlip-cell-runner/backend_catalog.json"
LOCAL_MODEL_SCRIPTS: tuple[str, ...] = (
    "python/scripts/run_y_matrix_statics.py",
    "python/scripts/run_discovery_gates.py",
)
MANIFEST_GLOB = "campaigns/v1/*.json"
EVIDENCE_CAMPAIGN_GLOB = "data/mlip_benchmarks/evidence_campaigns/*.json"
GATES_DIR = "data/discovery_gates"

TEST_GLOBS: tuple[str, ...] = ("python/tests/**/test_*.py", "tools/**/test_*.py", "gcp/**/test_*.py")
EXCLUDED_PARTS: frozenset[str] = frozenset({"__pycache__", "archive", "node_modules", ".git"})

# ---------------------------------------------------------------------------
# Capability tables
# ---------------------------------------------------------------------------

# statics export -> capability id.
STATICS_EXPORTS: tuple[tuple[str, str], ...] = (
    ("compute_lattice", "calc.lattice"),
    ("compute_eos", "calc.eos"),
    ("compute_cubic_elastic_constants", "calc.elastic.cubic"),
    ("compute_vacancy_formation", "calc.vacancy"),
    ("compute_referenced_vacancy_formation", "calc.vacancy.referenced"),
    ("compute_schottky_formation", "calc.schottky"),
    ("compute_formation_enthalpy", "calc.formation_enthalpy"),
    ("compute_surface_energies", "calc.surface"),
    ("compute_stacking_fault_energy", "calc.sfe"),
    ("compute_migration_barrier", "calc.migration.neb"),
    ("build_rss_supercell", "calc.alloy.rss"),
)

# capability -> where its structure types come from: a constant name, or
# "compounds" (supported types minus single-element types) or "slab_builder".
STRUCTURE_RULES: dict[str, str] = {
    "calc.lattice": "SUPPORTED_STRUCTURE_TYPES",
    "calc.eos": "SUPPORTED_STRUCTURE_TYPES",
    "calc.elastic.cubic": "SUPPORTED_STRUCTURE_TYPES",
    "calc.vacancy": "_ELEMENTAL_TYPES",
    "calc.vacancy.referenced": "compounds",
    "calc.formation_enthalpy": "compounds",
    "calc.schottky": "_SCHOTTKY_TYPES",
    "calc.surface": "SUPPORTED_SURFACES",
    "calc.sfe": "slab_builder",
    "calc.migration.neb": "_HOP_STRUCTURE_TYPES",
    "calc.alloy.rss": "RSS_STRUCTURE_TYPES",
}

# Known-gap capability -> regex over exported compute_* names. A match is
# treated like any other statics capability (tests decide certification).
GAP_EXPORT_PATTERNS: dict[str, str] = {
    "calc.phonon": r"(?<!electron_)phonon",
    "calc.elastic.noncubic": r"^compute_(?!cubic_).*elastic",
    "calc.defect.charged": r"charged",
    "calc.band_gap": r"band_gap",
    "calc.thermal_conductivity": r"thermal_conductivity|kappa",
    "calc.electron_phonon": r"electron_phonon",
    "calc.finite_t": r"melting|thermal_expansion|finite_t",
    "calc.apb": r"apb|antiphase",
    "calc.alloy.sro": r"(?:^|_)sro(?:_|$)|short_range_order|warren_cowley",
    "calc.cascade": r"cascade|(?:^|_)pka(?:_|$)|primary_knock",
    "calc.okmc_rate_theory": r"okmc|kinetic_monte_carlo|rate_theory",
}
# Gaps whose deliverable is a structure, so a build_* export closes them too
# (an SRO supercell builder). A builder computes nothing, so it never stands
# in for a calculator that produces a property (build_phonon_supercell is
# not calc.phonon).
GAP_BUILD_CAPS: frozenset[str] = frozenset({"calc.alloy.sro"})

# Known-gap capabilities that would not be statics exports -> regex over
# top-level function names in active code (tools/, python/, gcp/; tests,
# archive and the engine itself excluded). Tests decide certification.
# Terms are anchored on identifier-token boundaries, so define_tuning_grid
# is not a fine-tune and overall_electronegativity is not all-electron; an
# all-electron density helper (a PAW reconstruction) is not FHI-aims/WIEN2k.
GAP_FUNCTION_PATTERNS: dict[str, str] = {
    "calc.delta.embedding_gpr": r"(?:^|_)(?:delta|residual|embedding)s?(?:_\w+)?_(?:gpr|gaussian_process)(?:_|$)"
    r"|(?:^|_)(?:gpr|gaussian_process)(?:_\w+)?_(?:delta|residual|embedding)s?(?:_|$)",
    "train.finetune": r"(?:^|_)fine_?tun(?:e|ed|ing)(?:_|$)",
    "dft.allelectron": r"(?:^|_)(?:all_?electron(?!_density)|fhi_?aims|wien2k)(?:_|$)",
}
GAP_FUNCTION_GLOBS: tuple[str, ...] = ("tools/**/*.py", "python/**/*.py", "gcp/**/*.py")
TOP_LEVEL_DEF_RE = re.compile(r"^(?:async\s+)?def\s+(\w+)\s*\(", re.MULTILINE)

# Cell-runner row id -> canonical properties it scores. Row ids the code
# declares but this table does not know are recorded as unmapped.
ROW_PROPERTIES: dict[str, tuple[str, ...]] = {
    "adsorption_energy": ("E_ads",),
    "elastic_constants": ("C11", "C12", "C44"),
    "energy_volume": ("energy",),
    "forces": ("forces",),
    "stress": ("stress",),
    "relaxation_stability": (),
    "barrier": ("E_mig",),
    "sparse_dft_barrier": ("E_mig",),
    "soc_tc": ("MCA", "T_c", "exchange_J"),
}

# Unit suffixes stripped from result-field names before property lookup.
UNIT_SUFFIXES: tuple[str, ...] = (
    "_ev_per_atom",
    "_mev_per_cell",
    "_mj_per_m2",
    "_j_per_m2",
    "_angstrom",
    "_gpa",
    "_mev",
    "_ev",
    "_k",
)

# ---------------------------------------------------------------------------
# Model tables
# ---------------------------------------------------------------------------

LOCAL_USABLE_STATUSES: frozenset[str] = frozenset({"supported", "heavy"})
ACCESS_BLOCK_RE = re.compile(r"\b403\b")
FEATURE_PATTERNS: dict[str, re.Pattern[str]] = {
    "soc": re.compile(r"\bSOC\b|spin[- ]orbit", re.IGNORECASE),
    "spin": re.compile(r"\bspin(?:-polari[sz]ed)?\b(?![- ]orbit)", re.IGNORECASE),
    "magmom": re.compile(r"\bmagmoms?\b|magnetic moments?", re.IGNORECASE),
    "dispersion": re.compile(r"\bD3\b|dispersion[- ]correct", re.IGNORECASE),
}

# ---------------------------------------------------------------------------
# Gate tables
# ---------------------------------------------------------------------------

THRESHOLDS_RE = re.compile(r"^thresholds\.v(\d+)\.json$")
LICENSES_RE = re.compile(r"^licenses\.v(\d+)\.json$")
LICENSE_ORDER: dict[str, int] = {"anti-correlated": 0, "descriptive": 1, "licensed": 2}
PROVISIONAL_RE = re.compile(r"provisional|in-sample", re.IGNORECASE)


# ---------------------------------------------------------------------------
# Scan state and small helpers
# ---------------------------------------------------------------------------


@dataclass
class _Py:
    """One parsed Python module."""

    rel: str
    text: str
    tree: ast.Module

    def source(self, node: ast.AST) -> str:
        return ast.get_source_segment(self.text, node) or ""


@dataclass
class _Ctx:
    sources: SourceSet
    root: Path
    result: ScanResult
    py: dict[str, _Py | None] = field(default_factory=dict)
    texts: dict[str, str | None] = field(default_factory=dict)
    tests: list[tuple[str, str]] | None = None
    ids: set[str] = field(default_factory=set)

    # -- file access ---------------------------------------------------------

    def path(self, rel: str) -> Path:
        return self.root / rel

    def text(self, rel: str) -> str | None:
        if rel in self.texts:
            return self.texts[rel]
        path = self.path(rel)
        if not path.is_file():
            self.texts[rel] = None
            return None
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError as exc:
            self.result.errors.append(f"{rel}: cannot read ({exc})")
            self.texts[rel] = None
            return None
        self.result.scanned.append(self.sources.display(path))
        self.texts[rel] = text
        return text

    def parse(self, rel: str) -> _Py | None:
        if rel in self.py:
            return self.py[rel]
        text = self.text(rel)
        module: _Py | None = None
        if text is not None:
            try:
                module = _Py(rel, text, ast.parse(text, filename=rel))
            except (SyntaxError, ValueError) as exc:
                self.result.errors.append(f"{rel}: cannot parse ({type(exc).__name__}: {exc})")
        self.py[rel] = module
        return module

    def json(self, rel: str) -> Any:
        path = self.path(rel)
        if not path.is_file():
            return None
        try:
            doc = load_json(path)
        except (OSError, ValueError) as exc:
            self.result.errors.append(f"{rel}: invalid JSON ({type(exc).__name__}: {exc})")
            return None
        self.result.scanned.append(self.sources.display(path))
        return doc

    def glob(self, pattern: str) -> list[str]:
        out = []
        for path in self.root.glob(pattern):
            if not path.is_file():
                continue
            rel = path.relative_to(self.root).as_posix()
            if EXCLUDED_PARTS & set(rel.split("/")[:-1]):
                continue
            out.append(rel)
        return sorted(out)

    # -- tests ---------------------------------------------------------------

    def test_index(self) -> list[tuple[str, str]]:
        if self.tests is None:
            # The engine's own tests (once ported) never certify Rhizo code:
            # their fixtures name the functions the detectors look for.
            rels = sorted(
                {rel for pattern in TEST_GLOBS for rel in self.glob(pattern) if not engine_owned(rel)}
            )
            self.tests = [(rel, text) for rel in rels if (text := self.text(rel)) is not None]
        return self.tests

    def tests_referencing(self, terms: Iterable[str | re.Pattern[str]]) -> list[str]:
        patterns = [
            t if isinstance(t, re.Pattern) else re.compile(r"(?<![\w-])" + re.escape(t) + r"(?![\w-])")
            for t in terms
        ]
        return sorted(rel for rel, text in self.test_index() if any(p.search(text) for p in patterns))

    # -- emission ------------------------------------------------------------

    def add(self, resource: Resource) -> None:
        if resource.id in self.ids:
            self.result.errors.append(f"duplicate resource id {resource.id}")
            return
        self.ids.add(resource.id)
        self.result.resources.append(resource)

    def sha(self, rel: str) -> str | None:
        path = self.path(rel)
        try:
            return sha256_file(path) if path.is_file() else None
        except OSError:
            return None


def _clip(text: str, limit: int = NOTE_MAX) -> str:
    text = " ".join(text.split())
    return text if len(text) <= limit else text[: limit - 3].rstrip() + "..."


def _literal(node: ast.AST | None) -> Any:
    """``ast.literal_eval`` that also unwraps ``frozenset({...})``/``tuple(...)`` calls."""
    if node is None:
        raise ValueError("no value")
    if (
        isinstance(node, ast.Call)
        and isinstance(node.func, ast.Name)
        and node.func.id in ("frozenset", "set", "tuple", "list")
        and len(node.args) == 1
        and not node.keywords
    ):
        return _literal(node.args[0])
    return ast.literal_eval(node)


def _assignments(tree: ast.Module) -> dict[str, ast.AST]:
    """Module-level ``NAME = value`` / ``NAME: T = value`` nodes."""
    out: dict[str, ast.AST] = {}
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name):
                    out[target.id] = node.value
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name) and node.value is not None:
            out[node.target.id] = node.value
    return out


def _constant(module: _Py | None, name: str) -> Any:
    """A module-level literal constant, or None when absent or not a literal."""
    if module is None:
        return None
    node = _assignments(module.tree).get(name)
    try:
        return _literal(node)
    except (ValueError, TypeError, SyntaxError, RecursionError):
        return None


def _definitions(module: _Py | None) -> dict[str, ast.AST]:
    if module is None:
        return {}
    return {
        node.name: node
        for node in module.tree.body
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef))
    }


def _import_sources(module: _Py | None) -> dict[str, str]:
    """Imported name -> dotted module for every ``from X import name``."""
    out: dict[str, str] = {}
    if module is None:
        return out
    for node in ast.walk(module.tree):
        if isinstance(node, ast.ImportFrom) and node.module:
            for alias in node.names:
                out[alias.asname or alias.name] = node.module
    return out


def _imported_modules(module: _Py | None) -> set[str]:
    out: set[str] = set()
    if module is None:
        return out
    for node in ast.walk(module.tree):
        if isinstance(node, ast.ImportFrom) and node.module:
            out.add(node.module)
        elif isinstance(node, ast.Import):
            out.update(alias.name for alias in node.names)
    return out


def _module_rel(dotted: str) -> str:
    return f"{PYTHON_ROOT}/{dotted.replace('.', '/')}.py"


def _dict_keys(node: ast.AST) -> list[str]:
    """String keys of every dict literal inside ``node``."""
    keys: set[str] = set()
    for sub in ast.walk(node):
        if isinstance(sub, ast.Dict):
            for key in sub.keys:
                if isinstance(key, ast.Constant) and isinstance(key.value, str):
                    keys.add(key.value)
    return sorted(keys)


def _strip_unit(name: str) -> tuple[str, bool]:
    lower = name.lower()
    for suffix in UNIT_SUFFIXES:
        if lower.endswith(suffix) and len(lower) > len(suffix):
            return name[: -len(suffix)], True
    return name, False


def _property_of_field(name: str) -> tuple[str | None, bool]:
    """(canonical property, has_unit_suffix) for a result field name."""
    direct = facets.canonical_property(name)
    if direct:
        return direct, False
    stem, had_unit = _strip_unit(name)
    return (facets.canonical_property(stem) if had_unit else None), had_unit


def _strings(value: Any) -> list[str]:
    if isinstance(value, dict):
        return sorted(str(k) for k in value)
    if isinstance(value, (list, tuple, set, frozenset)):
        return sorted({str(v) for v in value})
    return []


# ---------------------------------------------------------------------------
# Capability emission
# ---------------------------------------------------------------------------


@dataclass
class _Cap:
    cap: str
    path: str
    note: str
    terms: tuple[str | re.Pattern[str], ...]
    properties: list[str] = field(default_factory=list)
    structures: list[str] = field(default_factory=list)
    family: str = ""
    extra: dict[str, Any] = field(default_factory=dict)
    blocked: str = ""  # a reason that forbids certification regardless of tests
    lineage: dict[str, Any] = field(default_factory=dict)


def _emit_capability(ctx: _Ctx, spec: _Cap) -> None:
    if spec.cap not in facets.CAPABILITIES:
        ctx.result.unmapped.append(f"{spec.path}:capability:{spec.cap}")
        return
    props = sorted({p for p in spec.properties if p in facets.PROPERTIES})
    tests = ctx.tests_referencing(spec.terms) if spec.terms else []
    if spec.blocked:
        certified, certification = False, spec.blocked
    elif tests:
        certified = True
        certification = f"implemented in {spec.path}; referenced by {len(tests)} test file(s)"
    else:
        shown = ", ".join(t if isinstance(t, str) else t.pattern for t in spec.terms[:3])
        certified = False
        certification = f"implementation present ({spec.path}) but no test file references {shown}"
    facet_map: dict[str, Any] = {"capability": spec.cap, "properties": props}
    if spec.structures:
        facet_map["structures"] = sorted({s.lower() for s in spec.structures})
    if spec.family:
        facet_map["family"] = spec.family
    facet_map.update(spec.extra)
    lineage = dict(spec.lineage)
    digest = ctx.sha(spec.path)
    if digest:
        lineage["sha256"] = digest
    lineage["test_files"] = len(tests)
    if tests:
        lineage["tests"] = tests[:5]
    ctx.add(
        Resource(
            id=f"capability:{NAME}:{spec.cap}",
            kind="capability",
            path=spec.path,
            facets=facet_map,
            certified=certified,
            certification=_clip(certification),
            lineage=lineage,
            note=_clip(spec.note),
        )
    )


# -- statics -----------------------------------------------------------------


def _statics_modules(ctx: _Ctx) -> dict[str, _Py]:
    out: dict[str, _Py] = {}
    for rel in ctx.glob(f"{STATICS_DIR}/*.py"):
        module = ctx.parse(rel)
        if module is not None:
            out[rel] = module
    return out


def _result_field_properties(ctx: _Ctx, fn: ast.AST, modules: dict[str, _Py]) -> tuple[list[str], str]:
    """Canonical properties among the ``to_dict`` values of the function's result class."""
    returns = getattr(fn, "returns", None)
    if returns is None:
        return [], ""
    names = sorted({n.id for n in ast.walk(returns) if isinstance(n, ast.Name) and n.id.endswith("Result")})
    props: set[str] = set()
    where = ""
    for class_name in names:
        for rel, module in sorted(modules.items()):
            node = _definitions(module).get(class_name)
            if not isinstance(node, ast.ClassDef):
                continue
            where = f"{rel}:{class_name}"
            for item in node.body:
                if isinstance(item, ast.FunctionDef) and item.name == "to_dict":
                    for sub in ast.walk(item):
                        if (
                            isinstance(sub, ast.Assign)
                            and any(isinstance(t, ast.Name) and t.id == "values" for t in sub.targets)
                            and isinstance(sub.value, ast.Dict)
                        ):
                            for key in _dict_keys(sub.value):
                                prop, _ = _property_of_field(key)
                                if prop:
                                    props.add(prop)
            break
    return sorted(props), where


def _scan_statics(ctx: _Ctx) -> None:
    init = ctx.parse(STATICS_INIT)
    if init is None:
        ctx.result.errors.append(f"{STATICS_INIT}: missing; no statics capabilities")
        return
    modules = _statics_modules(ctx)
    exports = _import_sources(init)
    structures_mod = modules.get(_module_rel(exports.get("SUPPORTED_STRUCTURE_TYPES", "")))
    supported = _strings(_constant(structures_mod, "SUPPORTED_STRUCTURE_TYPES"))
    elemental = [s for s in _strings(_constant(structures_mod, "_ELEMENTAL_TYPES")) if s in supported]
    if not supported:
        ctx.result.errors.append(f"{STATICS_DIR}: SUPPORTED_STRUCTURE_TYPES not found as a literal")

    def impl(name: str) -> tuple[str, ast.AST] | None:
        dotted = exports.get(name)
        if not dotted:
            return None
        rel = _module_rel(dotted)
        module = modules.get(rel)
        node = _definitions(module).get(name)
        return (rel, node) if node is not None else None

    def lookup(constant: str, impl_rel: str) -> tuple[Any, str]:
        candidates = [impl_rel]
        if constant in exports:
            candidates.append(_module_rel(exports[constant]))
        for rel in candidates:
            value = _constant(modules.get(rel), constant)
            if value is not None:
                return value, rel
        return None, ""

    for export, cap in STATICS_EXPORTS:
        found = impl(export)
        if found is None:
            if export in exports:
                ctx.result.errors.append(f"{STATICS_INIT}: {export} exported but not defined in its module")
            continue
        rel, node = found
        module = modules[rel]
        props = set(facets.capability_properties(cap))
        extra_props, result_where = _result_field_properties(ctx, node, modules)
        props.update(extra_props)
        rule = STRUCTURE_RULES.get(cap, "")
        structures: list[str] = []
        provenance = ""
        extra: dict[str, Any] = {}
        if rule == "compounds":
            guarded = bool(re.search(r"len\(\s*counts\s*\)\s*<\s*2", module.source(node)))
            structures = [s for s in supported if s not in elemental] if guarded else list(supported)
            provenance = (
                "SUPPORTED_STRUCTURE_TYPES minus _ELEMENTAL_TYPES (rejects < 2 elements)"
                if guarded
                else "SUPPORTED_STRUCTURE_TYPES"
            )
        elif rule == "slab_builder":
            structures = sorted(
                set(re.findall(r"_build_slab\(\s*[^,()]+,\s*[\"']([a-z0-9]+)[\"']", module.source(node)))
            )
            provenance = "_build_slab structure argument"
        elif rule == "SUPPORTED_STRUCTURE_TYPES":
            structures, provenance = list(supported), "structures.py:SUPPORTED_STRUCTURE_TYPES"
        elif rule == "_ELEMENTAL_TYPES":
            structures, provenance = list(elemental), "structures.py:_ELEMENTAL_TYPES (single-element cells)"
        elif rule:
            value, where = lookup(rule, rel)
            structures = _strings(value)
            provenance = f"{Path(where).name}:{rule}" if where else f"{rule} (not found)"
            if rule == "SUPPORTED_SURFACES" and isinstance(value, dict):
                millers = sorted({str(m) for ms in value.values() for m in ms})
                surface_props = {facets.canonical_property(f"gamma_{m}") for m in millers}
                props = {p for p in props if not p.startswith("gamma_")} | {p for p in surface_props if p}
                extra["surfaces"] = sorted(f"{st}:{m}" for st, ms in value.items() for m in ms)
                for m in millers:
                    if facets.canonical_property(f"gamma_{m}") is None:
                        ctx.result.unmapped.append(f"{where}:gamma_{m}")
        if cap == "calc.migration.neb" and impl("build_fcc_vacancy_hop") is not None:
            structures = sorted(set(structures) | {"fcc"})
            provenance += " + build_fcc_vacancy_hop"
        if not structures and rule:
            ctx.result.errors.append(f"{rel}: no structure types found for {cap} ({rule})")
        note = f"{STATICS_INIT} exports {export}; structures from {provenance}"
        if result_where and extra_props:
            note += f"; properties include result fields of {Path(result_where).name}"
        _emit_capability(
            ctx,
            _Cap(
                cap=cap,
                path=rel,
                note=note,
                terms=(export,),
                properties=sorted(props),
                structures=structures,
                family="statics",
                extra=extra,
            ),
        )
        if cap == "calc.surface" and isinstance(lookup("SUPPORTED_SURFACES", rel)[0], dict):
            surfaces = lookup("SUPPORTED_SURFACES", rel)[0]
            if "hcp" in surfaces:
                _emit_capability(
                    ctx,
                    _Cap(
                        cap="calc.surface.hcp",
                        path=rel,
                        note=f"SUPPORTED_SURFACES lists hcp {', '.join(map(str, surfaces['hcp']))}",
                        terms=(export,),
                        properties=[
                            p for m in surfaces["hcp"] if (p := facets.canonical_property(f"gamma_{m}"))
                        ],
                        structures=["hcp"],
                        family="statics",
                    ),
                )

    # Known gaps that would appear as new statics exports.
    for cap, pattern in sorted(GAP_EXPORT_PATTERNS.items()):
        regex = re.compile(pattern)
        hits = sorted(
            name for name in exports
            if (name.startswith("compute_") or (name.startswith("build_") and cap in GAP_BUILD_CAPS))
            and regex.search(name) and impl(name)
        )
        if not hits:
            continue
        rel, _node = impl(hits[0]) or ("", None)
        _emit_capability(
            ctx,
            _Cap(
                cap=cap,
                path=rel,
                note=f"{STATICS_INIT} exports {', '.join(hits)}",
                terms=tuple(hits),
                properties=list(facets.capability_properties(cap)),
                family="statics",
            ),
        )


# -- known gaps outside the statics package -----------------------------------


def _scan_gap_functions(ctx: _Ctx) -> None:
    pending = {cap: re.compile(p, re.IGNORECASE) for cap, p in GAP_FUNCTION_PATTERNS.items()
               if f"capability:{NAME}:{cap}" not in ctx.ids}
    if not pending:
        return
    found: dict[str, list[tuple[str, str]]] = defaultdict(list)
    rels = sorted({rel for pattern in GAP_FUNCTION_GLOBS for rel in ctx.glob(pattern)})
    for rel in rels:
        if Path(rel).name.startswith("test_") or engine_owned(rel):
            continue
        text = ctx.texts.get(rel)
        if text is None:
            path = ctx.path(rel)
            try:
                text = path.read_text(encoding="utf-8", errors="replace")
            except OSError:
                continue
        for name in TOP_LEVEL_DEF_RE.findall(text):
            for cap, regex in pending.items():
                if regex.search(name):
                    found[cap].append((rel, name))
    for cap in sorted(found):
        hits = found[cap]
        rel = hits[0][0]
        names = sorted({n for r, n in hits if r == rel})
        ctx.result.scanned.append(rel)
        _emit_capability(
            ctx,
            _Cap(
                cap=cap,
                path=rel,
                note=f"{rel} defines {', '.join(names)}",
                terms=tuple(names),
                properties=list(facets.capability_properties(cap)),
                family="gap",
            ),
        )


# -- phonon (known gap with archived / mock-only code) ----------------------


def _scan_phonon_gap(ctx: _Ctx) -> None:
    if f"capability:{NAME}:calc.phonon" in ctx.ids:
        return  # an active, exported phonon calculator was found above
    reasons: list[str] = []
    path = ""
    archived = (
        [
            rel
            for rel in sorted(
                p.relative_to(ctx.root).as_posix() for p in ctx.path(ARCHIVE_DIR).rglob("*phonon*.py")
            )
            if "__pycache__" not in rel
        ]
        if ctx.path(ARCHIVE_DIR).is_dir()
        else []
    )
    if archived:
        reasons.append(f"archived only ({', '.join(archived[:3])})")
        path = archived[0]
    suite = ctx.parse(SUITE_MODULE)
    benchmarks = _strings(_constant(suite, "BENCHMARK_SUITE"))
    if "phonon_dos" in benchmarks:
        servers = []
        for rel in ctx.glob(f"{BACKENDS_DIR}/*.py"):
            text = ctx.text(rel) or ""
            if "phonon_dos" in text:
                servers.append(rel)
        if servers and all("mock" in Path(rel).stem for rel in servers):
            reasons.append(f"suite 'phonon_dos' is served only by the mock backend ({', '.join(servers)})")
        elif not servers:
            reasons.append("suite 'phonon_dos' has no backend that serves it")
        path = path or SUITE_MODULE
    if not reasons:
        return
    _emit_capability(
        ctx,
        _Cap(
            cap="calc.phonon",
            path=path,
            note="known gap: no phonon calculator in active code",
            terms=(),
            properties=list(facets.capability_properties("calc.phonon")),
            family="statics",
            blocked="; ".join(reasons),
        ),
    )


# -- cell runner rows, GPAW lanes ----------------------------------------------


def _row_properties(ctx: _Ctx, rel: str, rows: Iterable[str]) -> list[str]:
    props: set[str] = set()
    for row in rows:
        if row in ROW_PROPERTIES:
            props.update(ROW_PROPERTIES[row])
        else:
            ctx.result.unmapped.append(f"{rel}:row:{row}")
    return sorted(props)


def _gpaw_pin(ctx: _Ctx, rel: str) -> str | None:
    text = ctx.text(rel)
    if text is None:
        return None
    match = re.search(r"\bgpaw==([0-9][\w.]*)", text)
    return f"gpaw=={match.group(1)}" if match else None


def _scan_cell_runner(ctx: _Ctx) -> None:
    contract = ctx.parse(FIXTURE_CONTRACT)
    runner = ctx.parse(CELL_RUNNER)
    row_ids = _strings(_constant(contract, "ROW_IDS")) if contract else []
    contract_defs = _definitions(contract)
    runner_imports = _import_sources(runner)

    if "adsorption_energy" in row_ids and "adsorption_energy_prediction" in contract_defs:
        _emit_capability(
            ctx,
            _Cap(
                cap="calc.adsorption.single_point",
                path=FIXTURE_CONTRACT,
                note=(
                    "fixture_contract.adsorption_energy_prediction: stoichiometric sum of single points, "
                    "no relaxation"
                ),
                terms=(
                    "adsorption_energy_prediction",
                    re.compile(r"run_row\(\s*[\"']adsorption_energy[\"']"),
                ),
                properties=list(ROW_PROPERTIES["adsorption_energy"]),
                family="cell_runner",
            ),
        )

    if runner is None:
        return
    rows = list(row_ids) if runner_imports.get("run_row", "").endswith("fixture_contract") else []
    barrier = _constant(ctx.parse(Z1_BARRIER), "BARRIER_ROW_ID")
    if isinstance(barrier, str) and "BARRIER_ROW_ID" in runner_imports:
        rows.append(barrier)
    if not rows:
        ctx.result.errors.append(f"{CELL_RUNNER}: no row ids resolved from fixture_contract/z1_barrier")
        return
    catalog = ctx.json(BACKEND_CATALOG)
    n_backends = len(catalog.get("backends", [])) if isinstance(catalog, dict) else 0
    _emit_capability(
        ctx,
        _Cap(
            cap="lane.cloud.mlip_cells",
            path=CELL_RUNNER,
            note=(
                "rows from fixture_contract.ROW_IDS + z1_barrier.BARRIER_ROW_ID; "
                f"{n_backends} backends in {BACKEND_CATALOG}"
            ),
            terms=("mlip_cell_runner", "fixture_contract", "run_barrier_row"),
            properties=_row_properties(ctx, FIXTURE_CONTRACT, rows),
            family="cell_runner",
            extra={"rows": sorted(rows)},
        ),
    )

    sparse = ctx.parse(Z1_SPARSE_DFT)
    sparse_row = _constant(sparse, "SPARSE_DFT_ROW_ID")
    if sparse is not None and isinstance(sparse_row, str):
        params = _constant(sparse, "FROZEN_GPAW_PARAMS")
        uses_gpaw = bool(re.search(r"^\s*from gpaw import|^\s*import gpaw", sparse.text, re.MULTILINE))
        pin = _gpaw_pin(ctx, SPARSE_DFT_DOCKERFILE)
        blocked = ""
        if not uses_gpaw:
            blocked = f"{Z1_SPARSE_DFT} does not import gpaw"
        elif pin is None:
            blocked = f"no gpaw== pin in {SPARSE_DFT_DOCKERFILE}"
        settings = ""
        if isinstance(params, dict):
            settings = ", ".join(f"{k}={params[k]}" for k in ("mode", "xc") if k in params)
        _emit_capability(
            ctx,
            _Cap(
                cap="dft.gpaw",
                path=Z1_SPARSE_DFT,
                note=(
                    f"row {sparse_row}; FROZEN_GPAW_PARAMS {settings or 'n/a'}; "
                    f"image {SPARSE_DFT_DOCKERFILE} pins {pin or 'no gpaw'}"
                ),
                terms=("z1_sparse_dft", "run_sparse_dft_row"),
                properties=_row_properties(ctx, Z1_SPARSE_DFT, [sparse_row]),
                family="cell_runner",
                extra={"rows": [sparse_row]},
                blocked=blocked,
                lineage={"image_pin": pin} if pin else {},
            ),
        )

    soc = ctx.parse(Z2_SOC_TC)
    soc_row = _constant(soc, "SOC_TC_ROW_ID")
    if soc is not None and isinstance(soc_row, str):
        uses_soc = "gpaw.spinorbit" in soc.text
        pin = _gpaw_pin(ctx, Z2_DOCKERFILE)
        props: set[str] = set()
        derive = _definitions(soc).get("derive_spin_observables")
        if derive is not None:
            for ret in ast.walk(derive):
                if isinstance(ret, ast.Return) and isinstance(ret.value, ast.Dict):
                    for key in _dict_keys(ret.value):
                        prop, had_unit = _property_of_field(key)
                        if prop:
                            props.add(prop)
                        elif had_unit:
                            ctx.result.unmapped.append(f"{Z2_SOC_TC}:{key}")
        if not props:
            props.update(_row_properties(ctx, Z2_SOC_TC, [soc_row]))
        blocked = ""
        if not uses_soc:
            blocked = f"{Z2_SOC_TC} does not use gpaw.spinorbit"
        elif pin is None:
            blocked = f"no gpaw== pin in {Z2_DOCKERFILE}"
        _emit_capability(
            ctx,
            _Cap(
                cap="dft.gpaw.soc",
                path=Z2_SOC_TC,
                note=(
                    f"row {soc_row}; GPAW spin-polarized PW + soc_eigenstates force theorem; "
                    f"image {Z2_DOCKERFILE} pins {pin or 'no gpaw'}"
                ),
                terms=("z2_soc_tc",),
                properties=sorted(props),
                family="cell_runner",
                extra={"rows": [soc_row]},
                blocked=blocked,
                lineage={"image_pin": pin} if pin else {},
            ),
        )


# -- LAMMPS recipes ------------------------------------------------------------


def _scan_lammps(ctx: _Ctx) -> None:
    module = ctx.parse(LAMMPS_RECIPES)
    if module is None:
        return
    recipes_node = _assignments(module.tree).get("RECIPES")
    if not isinstance(recipes_node, ast.Dict):
        ctx.result.errors.append(f"{LAMMPS_RECIPES}: RECIPES is not a dict literal")
        return
    defs = _definitions(module)
    props: set[str] = set()
    live: list[str] = []
    stubs: list[str] = []
    for key, value in zip(recipes_node.keys, recipes_node.values, strict=True):
        if not (isinstance(key, ast.Constant) and isinstance(key.value, str)):
            continue
        extract = None
        if isinstance(value, ast.Call):
            for kw in value.keywords:
                if kw.arg == "_extract" and isinstance(kw.value, ast.Name):
                    extract = kw.value.id
        keys = _dict_keys(defs[extract]) if extract and extract in defs else []
        if not keys:
            stubs.append(key.value)
            continue
        live.append(key.value)
        for name in keys:
            prop = facets.canonical_property(name)
            if prop:
                props.add(prop)
            else:
                ctx.result.unmapped.append(f"{LAMMPS_RECIPES}:{name}")
    structures: list[str] = []
    lattice_fn = defs.get("_lattice_line")
    if lattice_fn is not None:
        for sub in ast.walk(lattice_fn):
            if isinstance(sub, ast.Compare) and any(isinstance(op, ast.In) for op in sub.ops):
                for comparator in sub.comparators:
                    try:
                        structures.extend(_strings(_literal(comparator)))
                    except (ValueError, TypeError, SyntaxError):
                        continue
    if not live:
        ctx.result.errors.append(f"{LAMMPS_RECIPES}: no recipe extracts a property")
        return
    note = f"RECIPES {', '.join(sorted(live))}"
    if stubs:
        note += f"; stub (extract returns {{}}): {', '.join(sorted(stubs))}"
    _emit_capability(
        ctx,
        _Cap(
            cap="lammps.classical",
            path=LAMMPS_RECIPES,
            note=note,
            terms=("property_recipes", "get_recipe", "nist_helpers"),
            properties=sorted(props),
            structures=sorted(set(structures)),
            family="lammps",
            extra={"recipes": sorted(live)},
        ),
    )


# -- ASE MD harness, Lean build -----------------------------------------------


def _argparse_choices(module: _Py, flag: str) -> list[str]:
    for node in ast.walk(module.tree):
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Attribute)
            and node.func.attr == "add_argument"
            and node.args
            and isinstance(node.args[0], ast.Constant)
            and node.args[0].value == flag
        ):
            for kw in node.keywords:
                if kw.arg == "choices":
                    try:
                        return _strings(_literal(kw.value))
                    except (ValueError, TypeError, SyntaxError):
                        return []
    return []


def _scan_md(ctx: _Ctx) -> None:
    module = ctx.parse(MD_HARNESS)
    if module is None:
        return
    md_imports = sorted(m for m in _imported_modules(module) if m.startswith("ase.md"))
    if not md_imports:
        return
    modes = _argparse_choices(module, "--mode")
    crystals = _argparse_choices(module, "--crystal")
    _emit_capability(
        ctx,
        _Cap(
            cap="calc.md",
            path=MD_HARNESS,
            note=f"imports {', '.join(md_imports)}; --mode {'/'.join(modes) or 'n/a'}",
            terms=("mlip_md_local",),
            properties=list(facets.capability_properties("calc.md")),
            structures=crystals,
            family="md",
            extra={"modes": modes} if modes else {},
        ),
    )


def _scan_lean(ctx: _Ctx) -> None:
    text = ctx.text(LAKEFILE)
    if text is None:
        return
    targets_match = re.search(r"^defaultTargets\s*=\s*\[([^\]]*)\]", text, re.MULTILINE)
    targets = sorted(re.findall(r"\"([^\"]+)\"", targets_match.group(1))) if targets_match else []
    libs = sorted(re.findall(r"\[\[lean_lib\]\]\s*\n\s*name\s*=\s*\"([^\"]+)\"", text))
    workflow = ctx.text(LEAN_WORKFLOW) or ""
    builds = bool(re.search(r"^\s*(?:-\s*)?run:\s*lake build\s*$", workflow, re.MULTILINE))
    note = f"lean_lib {', '.join(libs) or 'none'}"
    if builds:
        note += f"; CI {LEAN_WORKFLOW} runs lake build"
    _emit_capability(
        ctx,
        _Cap(
            cap="lean.build",
            path=LAKEFILE,
            note=note,
            terms=("lean-spec", "lakefile"),
            properties=[],
            family="lean",
            extra={"targets": targets or libs},
            lineage={"ci_lake_build": builds},
        ),
    )


# ---------------------------------------------------------------------------
# Models
# ---------------------------------------------------------------------------


@dataclass
class _ModelInfo:
    model: str
    raw_ids: set[str] = field(default_factory=set)
    catalog: list[dict[str, Any]] = field(default_factory=list)
    local_scripts: set[str] = field(default_factory=set)
    pins: dict[str, set[str]] = field(default_factory=lambda: defaultdict(set))
    versions: set[str] = field(default_factory=set)
    holds: set[str] = field(default_factory=set)
    enabled_in: set[str] = field(default_factory=set)
    exclusions: set[str] = field(default_factory=set)


CHECKPOINT_GETTERS = ("os.environ.get", "os.getenv")


def _lane_checkpoints(ctx: _Ctx) -> dict[str, tuple[str, str]]:
    """Cell-runner lane id -> (env var, default checkpoint) where the lane loads a named checkpoint.

    A lane is an ``if mlip_id == "<id>":`` branch anywhere in the runner;
    its checkpoint is the default of an ``os.environ.get("<X>_MODEL_NAME",
    "<default>")`` call in that branch's own body (its elif and else are
    other branches) or in a module-level function the body calls. A lane
    with more than one such default is ambiguous and recorded as unmapped
    rather than guessed.
    """
    module = ctx.parse(CELL_RUNNER)
    if module is None:
        return {}
    helpers = {f.name: f for f in module.tree.body if isinstance(f, (ast.FunctionDef, ast.AsyncFunctionDef))}
    found: dict[str, set[tuple[str, str]]] = defaultdict(set)
    for node in ast.walk(module.tree):
        test = node.test if isinstance(node, ast.If) else None
        if not (
            isinstance(test, ast.Compare) and isinstance(test.left, ast.Name) and test.left.id == "mlip_id"
            and len(test.ops) == 1 and isinstance(test.ops[0], ast.Eq)
            and isinstance(test.comparators[0], ast.Constant) and isinstance(test.comparators[0].value, str)
        ):
            continue
        lane = test.comparators[0].value
        stmts: list[ast.AST] = list(node.body)
        stmts += [
            helpers[call.func.id]
            for stmt in node.body for call in ast.walk(stmt)
            if isinstance(call, ast.Call) and isinstance(call.func, ast.Name) and call.func.id in helpers
        ]
        for stmt in stmts:
            for call in ast.walk(stmt):
                if (
                    isinstance(call, ast.Call) and ast.unparse(call.func) in CHECKPOINT_GETTERS
                    and len(call.args) == 2
                    and all(isinstance(a, ast.Constant) and isinstance(a.value, str) for a in call.args)
                    and call.args[0].value.endswith("_MODEL_NAME")
                ):
                    found[lane].add((call.args[0].value, call.args[1].value))
    out: dict[str, tuple[str, str]] = {}
    for lane, calls in sorted(found.items()):
        if len(calls) == 1:
            out[lane] = next(iter(calls))
        else:
            ctx.result.unmapped.append(f"{CELL_RUNNER}:lane:{lane}:ambiguous checkpoint")
    return out


def _model_registry_keys(module: _Py | None) -> list[str]:
    node = _assignments(module.tree).get("MODEL_REGISTRY") if module else None
    if not isinstance(node, ast.Dict):
        return []
    return sorted(k.value for k in node.keys if isinstance(k, ast.Constant) and isinstance(k.value, str))


def _sentence_with(text: str, regex: re.Pattern[str]) -> str:
    for sentence in re.split(r"(?<=\.)\s+", text):
        if regex.search(sentence):
            return sentence.strip()
    return text.strip()


def _scan_models(ctx: _Ctx) -> list[Resource]:
    infos: dict[str, _ModelInfo] = {}

    def info(raw: str, where: str) -> _ModelInfo | None:
        model = facets.canonical_model(raw)
        if model is None:
            ctx.result.unmapped.append(f"{where}:{raw}")
            return None
        entry = infos.setdefault(model, _ModelInfo(model))
        entry.raw_ids.add(raw)
        return entry

    # A lane id names the model the lane runs only when the lane loads no
    # other checkpoint: the "m3gnet" lane loads M3GNet-PES-MatPES-PBE-2025.2
    # by default, so it serves m3gnet-matpes-pbe, not the original M3GNet.
    # A lane whose checkpoint facets does not know serves no known model
    # (not the one its id names): it is opaque until the alias is added.
    checkpoints = _lane_checkpoints(ctx)
    lane_model: dict[str, str] = {}
    lane_notes: dict[str, str] = {}
    opaque: set[str] = set()
    for lane, (env, checkpoint) in sorted(checkpoints.items()):
        model = facets.canonical_model(checkpoint)
        if model is None:
            ctx.result.unmapped.append(f"{CELL_RUNNER}:checkpoint:{checkpoint}")
            opaque.add(lane)
            continue
        if model != facets.canonical_model(lane):
            lane_model[lane] = checkpoint
            lane_notes[model] = f"lane {lane} loads {checkpoint} by default ({env} in {CELL_RUNNER})"

    def lane_info(raw: str, where: str) -> _ModelInfo | None:
        if raw in opaque:
            return None  # the checkpoint is already recorded as unmapped
        entry = info(lane_model.get(raw, raw), where)
        if entry is not None:
            entry.raw_ids.add(raw)
        return entry

    catalog = ctx.json(BACKEND_CATALOG)
    for backend in catalog.get("backends", []) if isinstance(catalog, dict) else []:
        if isinstance(backend, dict) and backend.get("mlip_id"):
            entry = lane_info(str(backend["mlip_id"]), BACKEND_CATALOG)
            if entry is not None:
                entry.catalog.append(backend)

    for rel in LOCAL_MODEL_SCRIPTS:
        for raw in _model_registry_keys(ctx.parse(rel)):
            entry = info(raw, rel)
            if entry is not None:
                entry.local_scripts.add(rel)

    for rel in ctx.glob(MANIFEST_GLOB):
        doc = ctx.json(rel)
        if not isinstance(doc, dict):
            continue
        campaign = str(doc.get("campaign_id") or Path(rel).name)
        for item in doc.get("available_models") or []:
            if not isinstance(item, dict) or not item.get("model_id"):
                continue
            # campaigns/v1 model_ids name cell-runner lanes, as evidence
            # campaigns do (the launchers pass them to load_calculator).
            entry = lane_info(str(item["model_id"]), rel)
            if entry is None:
                continue
            if item.get("artifact_hash"):
                entry.pins[str(item["artifact_hash"])].add(campaign)
            if item.get("version"):
                entry.versions.add(str(item["version"]))
        for item in doc.get("exclusions") or []:
            subject = str(item.get("subject", "")) if isinstance(item, dict) else ""
            if subject.endswith("-family"):
                family_prefix = subject[: -len("-family")]
                for model, entry in infos.items():
                    if model.startswith(family_prefix) or any(
                        r.startswith(family_prefix) for r in entry.raw_ids
                    ):
                        entry.exclusions.add(campaign)

    for rel in ctx.glob(EVIDENCE_CAMPAIGN_GLOB):
        doc = ctx.json(rel)
        if not isinstance(doc, dict):
            continue
        campaign = str(doc.get("campaign_id") or Path(rel).name)
        for item in doc.get("mlips") or []:
            if not isinstance(item, dict) or not item.get("mlip_id"):
                continue
            # Evidence campaigns name cell-runner lanes.
            lane = str(item["mlip_id"])
            if lane in opaque:
                continue
            model = facets.canonical_model(lane_model.get(lane, lane))
            if model is None:
                ctx.result.unmapped.append(f"{rel}:{item['mlip_id']}")
                continue
            entry = infos.get(model)
            if entry is None:
                continue  # an evidence campaign alone does not declare a model
            if item.get("enabled") is False:
                reason = str(item.get("blocked_reason") or "disabled")
                entry.holds.add(f"{campaign}: '{reason}'")
            elif item.get("enabled") is True:
                entry.enabled_in.add(campaign)

    resources: list[Resource] = []
    for model in sorted(infos):
        entry = infos[model]
        text = " ".join(f"{b.get('label', '')} {b.get('notes', '')}" for b in entry.catalog)
        features = sorted(name for name, regex in FEATURE_PATTERNS.items() if regex.search(text))
        access = [
            _sentence_with(str(b.get("notes", "")), ACCESS_BLOCK_RE)
            for b in entry.catalog
            if ACCESS_BLOCK_RE.search(str(b.get("notes", "")))
        ]
        local_status = sorted(
            {str((b.get("local_windows") or {}).get("status", "")) for b in entry.catalog} - {""}
        )
        local_blocked = [
            str((b.get("local_windows") or {}).get("reason", ""))
            for b in entry.catalog
            if (b.get("local_windows") or {}).get("status") == "blocked"
        ]
        cloud_configured = any(b.get("target_job") for b in entry.catalog)
        local_configured = bool(entry.local_scripts) or any(
            s in LOCAL_USABLE_STATUSES or s == "blocked" for s in local_status
        )
        configured = sorted(
            lane for lane, ok in (("cloud", cloud_configured), ("local", local_configured)) if ok
        )
        lanes: list[str] = []
        if not access:
            if cloud_configured and not entry.holds:
                lanes.append("cloud")
            if entry.local_scripts or any(s in LOCAL_USABLE_STATUSES for s in local_status):
                lanes.append("local")
        reasons: list[str] = []
        if access:
            reasons.append(
                "catalog notes record HTTP 403 (gated repository): " + "; ".join(sorted(set(access)))
            )
        if entry.holds and "cloud" not in lanes and cloud_configured:
            reasons.append("cloud lane held: " + "; ".join(sorted(entry.holds)))
        if local_blocked and "local" not in lanes:
            reasons.append("local_windows blocked: " + "; ".join(sorted(set(local_blocked))))
        if not configured:
            reasons.append("no backend lane configured (manifest only)")
        status = "available" if lanes else "blocked"
        pinned = bool(entry.pins)
        if status == "blocked":
            certified, certification = False, "; ".join(reasons) or "no open lane"
        elif not pinned:
            certified = False
            certification = (
                f"available ({', '.join(lanes)}) but no campaigns/v1 manifest pins an artifact_hash"
            )
        else:
            certified = True
            n_pinned = len({c for cs in entry.pins.values() for c in cs})
            certification = (
                f"available ({', '.join(lanes)}); artifact hash pinned in {n_pinned} campaign manifest(s)"
            )
        path = BACKEND_CATALOG if entry.catalog else (sorted(entry.local_scripts) or [MANIFEST_GLOB])[0]
        sources_text = []
        if entry.catalog:
            sources_text.append(
                f"{BACKEND_CATALOG} mlip_id {', '.join(sorted(str(b['mlip_id']) for b in entry.catalog))}"
            )
        if entry.local_scripts:
            sources_text.append(
                f"MODEL_REGISTRY in {', '.join(Path(r).name for r in sorted(entry.local_scripts))}"
            )
        if entry.exclusions:
            sources_text.append(f"excluded (family) in {len(entry.exclusions)} campaign manifest(s)")
        if entry.enabled_in and entry.holds:
            sources_text.append(f"enabled in {', '.join(sorted(entry.enabled_in))}")
        if model in lane_notes:
            sources_text.append(lane_notes[model])
        facet_map: dict[str, Any] = {
            "model": model,
            "status": status,
            "lanes": lanes,
            "configured_lanes": configured,
            "pinned": "true" if pinned else "false",
            "features": features,
            "family": "mlip_backends",
        }
        backend_ids = sorted(str(b["mlip_id"]) for b in entry.catalog)
        if backend_ids:
            facet_map["backend_ids"] = backend_ids
        if local_status:
            facet_map["local_windows"] = local_status
        lineage: dict[str, Any] = {"source_ids": sorted(entry.raw_ids)}
        if pinned:
            lineage["artifact_hashes"] = sorted(entry.pins)
            lineage["pinned_in"] = sorted({c for cs in entry.pins.values() for c in cs})
        if entry.versions:
            lineage["versions"] = sorted(entry.versions)
        if entry.exclusions:
            lineage["excluded_in"] = sorted(entry.exclusions)
        resources.append(
            Resource(
                id=f"model:{NAME}:{model}",
                kind="model",
                path=path,
                facets=facet_map,
                certified=certified,
                certification=_clip(certification, 400),
                lineage=lineage,
                note=_clip("; ".join(sources_text)),
            )
        )
    return resources


def _scan_spin_capability(ctx: _Ctx, models: list[Resource]) -> None:
    spin = [r for r in models if r.certified and {"spin", "magmom"} & set(r.facet_values("features"))]
    if not spin:
        return
    names = sorted({m for r in spin for m in r.facet_values("model")})
    ctx.add(
        Resource(
            id=f"capability:{NAME}:model.spin_aware",
            kind="capability",
            path=BACKEND_CATALOG,
            facets={
                "capability": "model.spin_aware",
                "properties": list(facets.capability_properties("model.spin_aware")),
                "family": "mlip_backends",
            },
            certified=True,
            certification=f"usable model(s) whose catalog entry states spin/magmom: {', '.join(names)}",
            note=f"from {BACKEND_CATALOG} labels and notes",
        )
    )


# ---------------------------------------------------------------------------
# Gates
# ---------------------------------------------------------------------------


def _newest(ctx: _Ctx, regex: re.Pattern[str]) -> str | None:
    best: tuple[int, str] | None = None
    directory = ctx.path(GATES_DIR)
    if not directory.is_dir():
        return None
    for path in directory.iterdir():
        match = regex.match(path.name)
        if match and path.is_file():
            version = int(match.group(1))
            if best is None or version > best[0]:
                best = (version, f"{GATES_DIR}/{path.name}")
    return best[1] if best else None


def _gate_class(ctx: _Ctx, rel: str, name: str) -> tuple[str | None, str]:
    if name in facets.CLASSES:
        return name, ""
    mapped = facets.classify_material(None, None, name)
    if mapped:
        return mapped, f"recorded as {name}"
    ctx.result.unmapped.append(f"{rel}:class:{name}")
    return None, f"recorded as {name} (no facets class)"


def _gate_lineage(ctx: _Ctx, rel: str, doc: dict[str, Any]) -> dict[str, Any]:
    path = ctx.path(rel)
    lineage: dict[str, Any] = {"schema": str(doc.get("schema", ""))}
    digest = ctx.sha(rel)
    if digest:
        lineage["sha256"] = digest
    try:
        lineage["sidecar"] = sidecar_status(path)[0]
    except OSError:
        lineage["sidecar"] = "unreadable"
    return lineage


def _fmt(value: Any) -> str:
    return f"{value:.4g}" if isinstance(value, (int, float)) and not isinstance(value, bool) else str(value)


def _scan_thresholds(ctx: _Ctx) -> None:
    rel = _newest(ctx, THRESHOLDS_RE)
    if rel is None:
        return
    doc = ctx.json(rel)
    if not isinstance(doc, dict) or not isinstance(doc.get("per_class"), dict):
        ctx.result.errors.append(f"{rel}: no per_class block")
        return
    lineage = _gate_lineage(ctx, rel, doc)
    metric = doc.get("dispersion_metric")
    if isinstance(metric, dict) and metric.get("version"):
        lineage["dispersion_metric"] = str(metric["version"])
    if lineage.get("sidecar") == "mismatch":
        ctx.result.errors.append(f"{rel}: sha256 sidecar mismatch")
    for cls_name in sorted(doc["per_class"]):
        block = doc["per_class"][cls_name]
        if not isinstance(block, dict):
            continue
        cls, cls_note = _gate_class(ctx, rel, cls_name)
        class_status = str(block.get("status", ""))
        provisional = bool(PROVISIONAL_RE.search(class_status))
        for prop_name in sorted(block.get("per_property") or {}):
            entry = block["per_property"][prop_name]
            prop = facets.canonical_property(prop_name)
            if prop is None:
                ctx.result.unmapped.append(f"{rel}:{cls_name}:{prop_name}")
                continue
            if not isinstance(entry, dict) or entry.get("flag") is None or entry.get("refuse") is None:
                ctx.result.errors.append(f"{rel}: {cls_name}/{prop_name} has no flag/refuse levels")
                continue
            facet_map: dict[str, Any] = {
                "gate_type": "thresholds",
                "property": prop,
                "status": "present",
                "family": "discovery_gates",
            }
            if cls:
                facet_map["class"] = cls
            if cls_note:
                facet_map["class_recorded"] = cls_name
            note = (
                f"flag {_fmt(entry.get('flag'))}, refuse {_fmt(entry.get('refuse'))} "
                f"(p{_fmt(entry.get('flag_percentile'))}/p{_fmt(entry.get('refuse_percentile'))}, "
                f"n={entry.get('n_samples')})"
            )
            if cls_note:
                note += f"; {cls_note}"
            certified = lineage.get("sidecar") != "mismatch" and not provisional
            if lineage.get("sidecar") == "mismatch":
                certification = "registry sha256 sidecar mismatch"
            elif provisional:
                certification = f"per_class.{cls_name}.status: {class_status}"
            else:
                certification = f"recorded registry {Path(rel).name}"
            ctx.add(
                Resource(
                    id=f"gate:{NAME}:thresholds/{cls_name}/{prop}",
                    kind="gate",
                    path=rel,
                    facets=facet_map,
                    certified=certified,
                    certification=_clip(certification),
                    count=entry.get("n_samples") if isinstance(entry.get("n_samples"), int) else None,
                    lineage=lineage,
                    note=_clip(note),
                )
            )


def _license_ceilings(overrides: Any) -> dict[str, tuple[str, str]]:
    out: dict[str, tuple[str, str]] = {}
    for item in overrides if isinstance(overrides, list) else []:
        if not isinstance(item, dict):
            continue
        prop = facets.canonical_property(str(item.get("property", "")))
        ceiling = str(item.get("license_ceiling", ""))
        if prop and ceiling in LICENSE_ORDER:
            out[prop] = (ceiling, str(item.get("provenance", "")))
    return out


def _scan_licenses(ctx: _Ctx) -> None:
    rel = _newest(ctx, LICENSES_RE)
    if rel is None:
        return
    doc = ctx.json(rel)
    if not isinstance(doc, dict) or not isinstance(doc.get("by_class"), dict):
        ctx.result.errors.append(f"{rel}: no by_class block")
        return
    lineage = _gate_lineage(ctx, rel, doc)
    if lineage.get("sidecar") == "mismatch":
        ctx.result.errors.append(f"{rel}: sha256 sidecar mismatch")
    for item in doc.get("program_overrides") or []:
        if isinstance(item, dict) and facets.canonical_property(str(item.get("property", ""))) is None:
            ctx.result.unmapped.append(f"{rel}:program_overrides:{item.get('property')}")
    ceilings = _license_ceilings(doc.get("program_overrides"))
    for cls_name in sorted(doc["by_class"]):
        block = doc["by_class"][cls_name]
        if not isinstance(block, dict):
            continue
        cls, cls_note = _gate_class(ctx, rel, cls_name)
        for prop_name in sorted(block):
            entry = block[prop_name]
            prop = facets.canonical_property(prop_name)
            if prop is None:
                ctx.result.unmapped.append(f"{rel}:{cls_name}:{prop_name}")
                continue
            recorded = str(entry.get("status", "")) if isinstance(entry, dict) else ""
            if recorded not in LICENSE_ORDER:
                ctx.result.errors.append(f"{rel}: {cls_name}/{prop_name} has unknown status {recorded!r}")
                continue
            status = recorded
            override_note = ""
            if prop in ceilings:
                ceiling, provenance = ceilings[prop]
                if LICENSE_ORDER[ceiling] < LICENSE_ORDER[status]:
                    status = ceiling
                    override_note = f"program override caps {recorded} at {ceiling}"
                else:
                    override_note = f"program override ceiling {ceiling} (recorded {recorded} unchanged)"
                if provenance:
                    override_note += f" ({provenance})"
            facet_map: dict[str, Any] = {
                "gate_type": "license",
                "property": prop,
                "status": status,
                "corpus_kind": str(entry.get("corpus_kind", "")),
                "family": "discovery_gates",
            }
            if cls:
                facet_map["class"] = cls
            if cls_note:
                facet_map["class_recorded"] = cls_name
            if status != recorded:
                facet_map["status_recorded"] = recorded
            parts = [f"rho {_fmt(entry.get('rho'))}, n={entry.get('n')}, {entry.get('corpus_kind', '')}"]
            if override_note:
                parts.append(override_note)
            if cls_note:
                parts.append(cls_note)
            ctx.add(
                Resource(
                    id=f"gate:{NAME}:license/{cls_name}/{prop}",
                    kind="gate",
                    path=rel,
                    facets=facet_map,
                    certified=lineage.get("sidecar") != "mismatch",
                    certification=(
                        "registry sha256 sidecar mismatch"
                        if lineage.get("sidecar") == "mismatch"
                        else f"recorded registry {Path(rel).name}"
                    ),
                    count=entry.get("n") if isinstance(entry.get("n"), int) else None,
                    lineage=lineage,
                    note=_clip("; ".join(parts), 300),
                )
            )


# ---------------------------------------------------------------------------
# Entry point
# ---------------------------------------------------------------------------


def scan(sources: SourceSet) -> ScanResult:
    result = ScanResult()
    if sources.rhizo is None:
        result.errors.append("no Rhizo root: capabilities, models and gates not scanned")
        return result
    ctx = _Ctx(sources=sources, root=sources.rhizo, result=result)
    steps: tuple[tuple[str, Callable[[_Ctx], Any]], ...] = (
        ("statics", _scan_statics),
        ("phonon", _scan_phonon_gap),
        ("cell_runner", _scan_cell_runner),
        ("lammps", _scan_lammps),
        ("md", _scan_md),
        ("gap_functions", _scan_gap_functions),
        ("lean", _scan_lean),
        ("thresholds", _scan_thresholds),
        ("licenses", _scan_licenses),
    )
    for name, step in steps:
        try:
            step(ctx)
        except Exception as exc:  # noqa: BLE001 - one family failing must not drop the others
            result.errors.append(f"{name}: {type(exc).__name__}: {exc}")
    try:
        models = _scan_models(ctx)
        for resource in models:
            ctx.add(resource)
        _scan_spin_capability(ctx, models)
    except Exception as exc:  # noqa: BLE001
        result.errors.append(f"models: {type(exc).__name__}: {exc}")
    result.resources.sort(key=lambda r: (r.kind, r.id))
    result.unmapped = sorted(set(result.unmapped))
    result.errors = sorted(set(result.errors))
    result.scanned = sorted(set(result.scanned))
    return result
