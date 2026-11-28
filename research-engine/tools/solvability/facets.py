"""Canonical facet vocabulary shared by every catalog adapter and resolver.

A *facet* is one typed coordinate of a resource: the property it measures,
the material and calibration class it covers, the model that produced it,
the method behind a reference value. Adapters translate each source file's
own names into these canonical ids so that a requirement such as "C44
references for perovskites" can be checked against every data family at
once. This plays the role that column attributes and term mappings play in
an enterprise ontology: one governed name per concept, many physical names.

Unknown names are never guessed. ``canonical_property`` returns ``None`` for
a name it does not know, and adapters record such names as unmapped so the
gap stays visible.
"""

from __future__ import annotations

import re
from collections.abc import Iterable

# ---------------------------------------------------------------------------
# Properties (observables)
# ---------------------------------------------------------------------------

# id -> (label, unit, aliases). Aliases are matched case-insensitively after
# normalising separators, so "elastic_constant_C11", "C11" and "c11" agree.
PROPERTIES: dict[str, tuple[str, str, tuple[str, ...]]] = {
    "a0": ("lattice constant", "Angstrom", ("a0", "a", "lattice_constant", "lattice_constant_a")),
    "B0": (
        "bulk modulus (0 K)",
        "GPa",
        ("B0", "b0", "bulk_modulus", "bulk_modulus_0K_extrapolated"),
    ),
    # (C11 + 2 C12) / 3. Kept apart from B0: the Voigt average of a cubic
    # tensor and the EOS fit
    # differ for the same cell (Fe, CHGNet: 101.0 against 88.8 GPa).
    "B0_Cij": (
        "bulk modulus from elastic constants (Voigt)",
        "GPa",
        ("B0_Cij", "B0_from_Cij", "bulk_modulus_from_cij"),
    ),
    "B0_300K": (
        "bulk modulus (300 K)",
        "GPa",
        ("bulk_modulus_300K", "bulk_modulus_isothermal_300K", "bulk_modulus_adiabatic_300K"),
    ),
    "B0_prime": (
        "bulk modulus pressure derivative",
        "dimensionless",
        ("B0_prime", "B0p", "bulk_modulus_pressure_derivative"),
    ),
    "C11": ("elastic constant C11", "GPa", ("C11", "elastic_constant_C11")),
    "C12": ("elastic constant C12", "GPa", ("C12", "elastic_constant_C12")),
    "C44": ("elastic constant C44", "GPa", ("C44", "elastic_constant_C44")),
    "E_coh": ("cohesive energy", "eV/atom", ("E_coh", "Ecoh", "cohesive_energy")),
    "E_vac": (
        "vacancy formation energy",
        "eV",
        ("E_vac", "Evac", "vacancy_formation_energy", "vacancy_energy", "vacancy_formation"),
    ),
    "gamma_100": ("surface energy (100)", "J/m^2", ("gamma_100", "surface_energy_100")),
    "gamma_110": ("surface energy (110)", "J/m^2", ("gamma_110", "surface_energy_110")),
    "gamma_111": ("surface energy (111)", "J/m^2", ("gamma_111", "surface_energy_111")),
    "gamma_poly": (
        "surface energy (polycrystalline, experimental)",
        "J/m^2",
        ("surface_energy", "gamma_poly"),
    ),
    "gamma_0001": ("hcp basal surface energy (0001)", "J/m^2", ("gamma_0001", "surface_energy_0001")),
    "gamma_10m10": (
        "hcp prismatic surface energy (10-10)",
        "J/m^2",
        ("gamma_10m10", "gamma_10-10", "surface_energy_10m10"),
    ),
    "SFE": (
        "intrinsic stacking-fault energy",
        "mJ/m^2",
        ("SFE", "stacking_fault_energy", "intrinsic_stacking_fault_energy", "gamma_sf"),
    ),
    "H_form": ("formation enthalpy", "eV/atom", ("H_form", "formation_enthalpy")),
    "APB_111": ("antiphase-boundary energy (111)", "mJ/m^2", ("APB_111", "apb_energy_111")),
    "E_mig": (
        "migration barrier",
        "eV",
        (
            "E_mig",
            "migration_barrier",
            "barrier",
            "dH_m",
            "migration_enthalpy",
            "barrier_mae",
            "forward_barrier",
            # data/candidates/kinetics_targets.json: the measured value is the
            # charged cation-vacancy hop, the computed one a neutral-cell hop;
            # adapters carry that caveat in each resource note.
            "dH_m_cation_vacancy",
            "dft_neb_cation_vacancy",
            "cation_vacancy_migration_barrier",
        ),
    ),
    "E_schottky": (
        "Schottky pair formation energy",
        "eV",
        (
            "E_schottky",
            "E_schottky_pair",
            "schottky_formation",
            "h_S",
            "schottky_pair_energy",
            "schottky_pair",
            "schottky_formation_enthalpy",
        ),
    ),
    "E_ads": ("adsorption energy", "eV", ("E_ads", "adsorption_energy", "adsorption_energy_mae")),
    "H_ads": ("adsorption enthalpy", "kJ/mol", ("H_ads", "adsorption_enthalpy")),
    "MCA": (
        "magnetocrystalline anisotropy energy",
        "meV/cell",
        ("MCA", "MAE_xz", "MAE_yz", "magnetocrystalline_anisotropy", "mca_energy"),
    ),
    "T_c": ("magnetic critical temperature", "K", ("T_c", "Tc", "curie_temperature", "tc")),
    "T_melt": ("melting point", "K", ("T_melt", "melting_point")),
    "alpha_300K": (
        "linear thermal expansion (300 K)",
        "1/K",
        ("alpha_300K", "linear_thermal_expansion_coefficient_300K", "thermal_expansion"),
    ),
    "omega_phonon": (
        "phonon frequency",
        "THz",
        ("omega_phonon", "gamma_optical_phonon_frequency", "phonon_frequency"),
    ),
    "omega_log": ("logarithmic-average phonon frequency", "K", ("omega_log",)),
    "forces": ("atomic forces", "eV/Angstrom", ("forces", "force")),
    "energy": ("total energy", "eV/atom", ("energy", "energy_volume", "static_energy")),
    "stress": ("stress", "GPa", ("stress",)),
    "band_gap": ("band gap", "eV", ("band_gap", "gap")),
    "magnetic_moment": ("magnetic moment", "mu_B", ("magnetic_moment",)),
    "kappa_lattice": ("lattice thermal conductivity", "W/m/K", ("kappa_lattice", "kappa_l")),
    "lambda_eph": ("electron-phonon coupling", "dimensionless", ("lambda_eph",)),
    "exchange_J": (
        "magnetic exchange coupling",
        "meV",
        ("exchange_J", "exchange", "J_parallel", "J_perp", "J_perpendicular"),
    ),
    "exchange_anisotropy": ("exchange anisotropy", "dimensionless", ("exchange_anisotropy",)),
}

ELASTIC_PROPERTIES: tuple[str, ...] = ("C11", "C12", "C44")


def _norm(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "", name.lower())


_ALIAS_INDEX: dict[str, str] = {}
for _pid, (_label, _unit, _aliases) in PROPERTIES.items():
    for _alias in (_pid, *_aliases):
        key = _norm(_alias)
        existing = _ALIAS_INDEX.get(key)
        if existing is not None and existing != _pid:
            raise RuntimeError(f"property alias {_alias!r} maps to both {existing} and {_pid}")
        _ALIAS_INDEX[key] = _pid


def canonical_property(name: str | None) -> str | None:
    """Return the canonical property id for a source-specific name, or None."""
    if not name:
        return None
    return _ALIAS_INDEX.get(_norm(str(name)))


def property_label(pid: str) -> str:
    return PROPERTIES[pid][0] if pid in PROPERTIES else pid


# Unit suffixes a source field may carry after the property name.
UNIT_SUFFIXES: tuple[str, ...] = ("_mev_per_cell", "_ev_per_atom", "_mev", "_ev", "_gpa", "_angstrom", "_k")


def canonical_field(name: str | None) -> str | None:
    """Canonical property for a field name, allowing one unit suffix.

    ``reference_barrier_ev`` -> ``barrier`` -> ``E_mig``; ``tc_k`` -> ``tc``
    -> ``T_c``. The stem must itself be a declared alias; nothing is guessed.
    """
    if not name:
        return None
    pid = canonical_property(name)
    if pid is not None:
        return pid
    stem = str(name)
    if stem.lower().startswith("reference_"):
        stem = stem[len("reference_") :]
    for suffix in UNIT_SUFFIXES:
        if stem.lower().endswith(suffix) and len(stem) > len(suffix):
            stem = stem[: -len(suffix)]
            break
    if stem == name:
        return None
    return canonical_property(stem)


# ---------------------------------------------------------------------------
# Calibration / corpus classes and their ontology material classes
# ---------------------------------------------------------------------------

# Corpus class id -> (label, ontology materialClass ids, note). Corpus class
# ids are the ones Rhizo already uses in data/discovery_gates and
# data/y_matrix_runs/class_corpus; the ontology ids come from the source
# ontology (MC1-MC9). Elemental fcc metals sit in the ontology's excluded
# class ("simple metals"): they are benchmark ground, not a discovery chain.
CLASSES: dict[str, tuple[str, tuple[str, ...], str]] = {
    "metals-fcc": ("elemental fcc metals", (), "ontology excludedClasses: simple metals"),
    "metals-bcc": ("elemental bcc metals", ("MC7",), "refractory bcc metals (W, Mo, Ta, V) feed MC7"),
    "metals-hcp": ("elemental hcp metals", (), "no calculator for hcp surfaces or non-cubic Cij"),
    "covalent": ("covalent semiconductors (diamond)", ("MC9",), "Si"),
    "intermetallics": ("ordered intermetallics (B2, L12)", (), "NiAl, Ni3Al"),
    "ionics-rocksalt": ("rocksalt ionics", ("MC4",), "alkali halides and MgO"),
    "perovskites": ("perovskites", ("MC9",), "halide and fluoride perovskites"),
    "hea": ("high-entropy and multi-principal alloys", ("MC3",), "CoCrNi and relatives"),
    "li-ion-conductors": ("Li-ion conductor migration paths", ("MC4",), "LiTraj nebDFT2k"),
    "adsorbate-surfaces": ("adsorbate-surface pairs", ("MC5",), "CatBench"),
    "2d-magnets": ("2D magnets", ("MC6", "MC8"), "C2DB Tiwari panel"),
    "li-s": ("lithium-sulfur phases", ("MC4",), "Li2S, LiS"),
    "superconductors": ("superconductors", ("MC1",), "no data in Rhizo"),
    "correlated-oxides": ("correlated oxides", ("MC2",), "no data in Rhizo"),
    "porous-frameworks": ("porous frameworks", ("MC8",), "no data in Rhizo"),
    "fusion-materials": ("fusion and nuclear materials", ("MC7",), "irradiation data absent"),
}

_FCC_METALS = {"Ag", "Al", "Au", "Ca", "Cu", "Ni", "Pd", "Pt", "Sr", "Pb", "Ir", "Rh"}
_BCC_METALS = {"Cr", "Fe", "Mo", "Nb", "Ta", "V", "W", "Li", "Na", "K"}
_HCP_METALS = {"Mg", "Ti", "Zr", "Zn", "Co", "Hf", "Be", "Cd", "Re", "Ru", "Os"}

_STRUCTURE_CLASS = {
    "fcc": "metals-fcc",
    "bcc": "metals-bcc",
    "hcp": "metals-hcp",
    "diamond": "covalent",
    "rocksalt": "ionics-rocksalt",
    "perovskite": "perovskites",
    "cubic-perovskite": "perovskites",
    "b2": "intermetallics",
    "l12": "intermetallics",
}


def class_structures(corpus_class: str | None) -> frozenset[str]:
    """Structure types that belong to a corpus class (empty when the class has none)."""
    return frozenset(s for s, c in _STRUCTURE_CLASS.items() if c == corpus_class)


def classify_material(
    material: str | None, structure: str | None = None, hint: str | None = None
) -> str | None:
    """Map a material (and optional structure / source hint) to a corpus class.

    ``hint`` wins when it is already a known class id or a known campaign
    group name. Elemental metals are classified by element; compounds by
    structure. Returns None rather than guessing.
    """
    if hint:
        h = hint.strip().lower()
        if h in CLASSES:
            return h
        aliases = {
            "hea-fcc": "hea",
            "halide-perovskite": "perovskites",
            "perovskite-oos": "perovskites",
            "ionics-rocksalt-oos": "ionics-rocksalt",
            "covalent-intermetallic": None,  # mixed bucket: decide by structure below
            "metals": None,
        }
        if h in aliases and aliases[h] is not None:
            return aliases[h]
    s = (structure or "").strip().lower()
    if material in _FCC_METALS and s in ("", "fcc"):
        return "metals-fcc"
    if material in _BCC_METALS and s in ("", "bcc"):
        return "metals-bcc"
    if material in _HCP_METALS and s in ("", "hcp"):
        return "metals-hcp"
    if s in _STRUCTURE_CLASS:
        return _STRUCTURE_CLASS[s]
    if material and re.fullmatch(r"(Cs|K|Rb|Na)(Pb|Sn|Ge|Ca|Mg)(F|Cl|Br|I)3", material):
        return "perovskites"
    if material and re.fullmatch(r"(Li|Na|K|Rb|Cs)(F|Cl|Br|I)|MgO", material):
        return "ionics-rocksalt"
    return None


def ontology_classes_for(corpus_class: str | None) -> tuple[str, ...]:
    if corpus_class and corpus_class in CLASSES:
        return CLASSES[corpus_class][1]
    return ()


# ---------------------------------------------------------------------------
# Models and reference methods
# ---------------------------------------------------------------------------

MODEL_ALIASES: dict[str, tuple[str, ...]] = {
    "chgnet": ("chgnet", "chgnet-0.4.2", "chgnet_0_4_2"),
    "mace-mp-small": ("mace-mp-small", "mace_mp_small", "mace-mp-0-small"),
    "mace-mp-medium": ("mace-mp-medium", "mace_mp_medium", "mace-mp-0-medium", "mace-mp-0"),
    "mace-mpa-0-medium": ("mace-mpa-0-medium", "mace_mpa_0_medium", "mace-mpa-0", "medium-mpa-0"),
    "m3gnet": ("m3gnet",),
    "orb-v3": ("orb-v3", "orb_v3", "orb"),
    "sevennet": ("sevennet", "7net-0", "sevennet-0", "7net"),
    "uma-s-1p1": ("uma-s-1p1", "uma", "uma-s-1.1"),
    "tensornet-matpes-pbe": ("tensornet", "tensornet-pes-matpes-pbe-2025.2", "tensornet-matpes"),
    "m3gnet-matpes-pbe": ("m3gnet-pes-matpes-pbe-2025.2", "m3gnet-matpes"),
    "chgnet-matpes-pbe": ("chgnet-pes-matpes-pbe-2025.2.10", "chgnet-matpes"),
    "qet-matpes-pbe": ("qet", "qet-pes-matpes-pbe-2025.2", "qet-matpes"),
    "tensornet-matpes-r2scan": ("tensornet-pes-matpes-r2scan-2025.2",),
    "m3gnet-matpes-r2scan": ("m3gnet-pes-matpes-r2scan-2025.2",),
    "chgnet-matpes-r2scan": ("chgnet-pes-matpes-r2scan-2025.2.10",),
    "qet-matpes-r2scan": ("qet-pes-matpes-r2scan-2025.2",),
    # Classical potentials, by LAMMPS pair_style. hybrid/overlay and kim are
    # left unmapped: the style alone does not name the potential.
    "eam": ("eam", "eam/alloy", "eam/fs", "eam/cd", "eam/he"),
    "meam": ("meam", "meam/spline"),
    "adp": ("adp",),
    "tersoff": ("tersoff", "tersoff/zbl"),
    "bop": ("bop",),
    "snap": ("snap",),
}

LOCKED_CAMPAIGN_MODELS: tuple[str, ...] = (
    "chgnet",
    "mace-mp-small",
    "mace-mp-medium",
    "mace-mpa-0-medium",
)

_MODEL_INDEX: dict[str, str] = {}
for _mid, _maliases in MODEL_ALIASES.items():
    for _a in (_mid, *_maliases):
        _existing = _MODEL_INDEX.get(_norm(_a))
        if _existing is not None and _existing != _mid:
            raise RuntimeError(f"model alias {_a!r} maps to both {_existing} and {_mid}")
        _MODEL_INDEX[_norm(_a)] = _mid

# Model physics features a requirement may ask for. The capabilities adapter
# reads exactly these from catalog labels and notes; any other name is a
# typo and resolves unmet.
MODEL_FEATURES: tuple[str, ...] = ("dispersion", "magmom", "soc", "spin")


def canonical_model(name: str | None) -> str | None:
    if not name:
        return None
    return _MODEL_INDEX.get(_norm(str(name)))


# Reference methods accepted as certified ground truth. "other" and derived
# kinds are recorded but never certify a requirement (Rhizo rule: kind
# "other" must be excluded from success criteria).
#
# "Heisenberg-fit-published" is the Tiwari et al. (Phys. Rev. Research 3,
# 043024) nearest-neighbour Green / Monte Carlo / RNSW estimate that the Z2
# lock registers as its T_c target. It is model-derived, not measured: a
# requirement that needs measured T_c must filter on method "experiment".
# The all-electron, spin-polarized ("DFT-PBE-spin") and non-spin-polarized
# ("DFT-PBE-NM") ids are listed so requirements can ask for them. They are
# never inferred from citation text: a row carries one only when its source
# records that method id, and plain "DFT-PBE" says nothing about spin.
CERTIFIED_REFERENCE_METHODS: frozenset[str] = frozenset(
    {"experiment", "exp", "DFT-PBE", "DFT-GGA-PW91", "DFT-PBE-SOC", "DFT-OptB88vdW", "VASP-PBE",
     "VASP-PBE+D2", "CI-NEB-PBE", "corpus-verified", "Heisenberg-fit-published", "DFT-PBE-AE",
     "DFT-r2SCAN-AE", "DFT-PBE-spin", "DFT-PBE-NM"}
)

# Campaign-target ``kind`` values recorded under another method id, and the
# kinds that never certify (with the reason shown instead of a generic one).
REFERENCE_KIND_METHODS: dict[str, str] = {"exp": "experiment"}
REFERENCE_KIND_REASONS: dict[str, str] = {
    "other": "kind 'other' (derived or secondary; excluded from success criteria)",
    "exp-derived": "kind 'exp-derived' (derived from a measurement, not measured directly)",
    "DFT-PBE-derived": "kind 'DFT-PBE-derived' (derived from a DFT result, not computed directly)",
}
# Exact theory strings recorded in locked panels -> accepted method id. A
# string not listed stays as written and does not certify.
REFERENCE_THEORY_METHODS: dict[str, str] = {
    "DFT(PBE) climbing-image NEB": "CI-NEB-PBE",
    "VASP 5.4.4 DFT(PBE) with D2 reparameterized for metals": "VASP-PBE+D2",
    "PBE non-selfconsistent spin-orbit force theorem with magnetic field aligned x, y, and z": "DFT-PBE-SOC",
}


def canonical_reference_method(kind_or_theory: str | None) -> str | None:
    """Method id for a recorded reference kind or theory string (as written if unknown)."""
    if not kind_or_theory:
        return None
    text = str(kind_or_theory).strip()
    return REFERENCE_KIND_METHODS.get(text) or REFERENCE_THEORY_METHODS.get(text) or text or None


def reference_method_certified(method: str | None) -> bool:
    return bool(method) and method in CERTIFIED_REFERENCE_METHODS


def unique_sorted(values: Iterable[str | None]) -> list[str]:
    return sorted({v for v in values if v})


# ---------------------------------------------------------------------------
# Capabilities (calculators and compute lanes)
# ---------------------------------------------------------------------------

# id -> (label, properties it produces, note). The capabilities adapter emits
# one resource per id it can prove from code (and marks absent ones by simply
# not emitting them); question requirements and vocabulary terms refer to
# these ids. Ids marked "known gap" are listed so the vocabulary can name
# them; no adapter emits them unless the code appears.
CAPABILITIES: dict[str, tuple[str, tuple[str, ...], str]] = {
    "calc.lattice": ("lattice relaxation", ("a0", "E_coh"), "lupine_distill.statics compute_lattice"),
    "calc.eos": ("equation of state fit", ("B0", "B0_prime"), "BM3 fit"),
    "calc.elastic.cubic": ("cubic elastic constants", ("C11", "C12", "C44"), "finite differences, cubic only"),
    "calc.vacancy": ("elemental vacancy formation", ("E_vac",), "neutral"),
    "calc.vacancy.referenced": ("compound vacancy (metal-rich limit)", ("E_vac",), "neutral, no charge corrections"),
    "calc.schottky": ("Schottky pair formation", ("E_schottky",), "rocksalt and b2"),
    "calc.formation_enthalpy": ("formation enthalpy", ("H_form",), ""),
    "calc.surface": ("surface energies", ("gamma_100", "gamma_110", "gamma_111"), "fcc/bcc elements"),
    "calc.sfe": ("intrinsic stacking-fault energy", ("SFE",), "fcc elements"),
    "calc.migration.neb": ("CI-NEB vacancy-hop barrier", ("E_mig",), "rocksalt cation and fcc hops"),
    "calc.alloy.rss": ("random solid-solution supercells", (), "structure generation for HEAs"),
    "calc.adsorption.single_point": ("single-point adsorption energy", ("E_ads",), "no relaxation"),
    "calc.md": ("molecular dynamics (ASE relax/NVE/Langevin)", (), "trajectories; no finite-T observable extractor"),
    "lane.cloud.mlip_cells": (
        "cloud MLIP cell runner",
        ("energy", "forces", "stress", "C11", "C12", "C44", "E_ads", "E_mig"),
        "gcp/mlip-cell-runner row ids",
    ),
    "dft.gpaw": ("GPAW DFT single points (PBE)", ("E_mig",), "sparse-DFT anchors; the row scores barriers only"),
    "dft.gpaw.soc": ("GPAW spin-polarized + SOC force theorem", ("MCA", "T_c", "exchange_J"), "Z2 runner"),
    "lammps.classical": ("LAMMPS classical potentials", ("a0", "E_coh", "C11", "C12", "C44", "B0", "E_vac"), "NIST-IPR recipes"),
    "lean.build": ("Lean 4 build of lean-spec", (), "formal statements over recorded values"),
    # Known gaps (no adapter emits these unless the code exists):
    "calc.phonon": ("phonon frequencies and DOS", ("omega_phonon",), "known gap: archived only"),
    "calc.elastic.noncubic": ("non-cubic elastic tensors", ("C11", "C12", "C44"), "known gap"),
    "calc.surface.hcp": ("hcp surface energies", ("gamma_0001", "gamma_10m10"), "known gap"),
    "calc.defect.charged": ("charged defects with corrections", ("E_vac",), "known gap"),
    "calc.finite_t": ("finite-temperature observables", ("T_melt", "alpha_300K", "B0_300K"), "known gap"),
    "calc.thermal_conductivity": ("lattice thermal conductivity", ("kappa_lattice",), "known gap"),
    "calc.band_gap": ("band gaps (DFT or beyond)", ("band_gap",), "known gap"),
    "calc.electron_phonon": ("electron-phonon coupling", ("lambda_eph",), "known gap"),
    "model.spin_aware": ("spin-aware MLIP", ("magnetic_moment",), "known gap: no locked model"),
    "dft.allelectron": (
        "all-electron DFT elastic tensors (FHI-aims or WIEN2k)",
        ("C11", "C12", "C44"),
        "known gap: runner uncommitted",
    ),
    "train.finetune": ("MLIP fine-tuning lane", ("E_mig", "energy", "forces"), "known gap: no training lane"),
    "calc.delta.embedding_gpr": (
        "embedding-space GPR residual (active delta)",
        ("E_ads",),
        "known gap",
    ),
    "calc.apb": ("L12 (111) antiphase-boundary energy", ("APB_111",), "known gap"),
    "calc.alloy.sro": ("short-range-ordered alloy configurations", (), "known gap"),
    "calc.cascade": ("primary-knock-on cascade MD", (), "known gap"),
    "calc.okmc_rate_theory": ("object kinetic Monte Carlo and mean-field rate theory", (), "known gap"),
}


def capability_properties(cap: str) -> tuple[str, ...]:
    return CAPABILITIES[cap][1] if cap in CAPABILITIES else ()
