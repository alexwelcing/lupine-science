"""Tests for the curated synonym layer, data/solvability/vocabulary.v1.json.

The vocabulary maps free-text research questions onto canonical facet ids
(properties, classes, materials, models, calculators, reference methods and
ontology concepts). These tests check three things:

* every facet value the file names exists in ``tools/solvability/facets.py``
  (or matches the ontology id patterns), so the file can never invent an id;
* every synonym and symbol is actually reachable by the extractor (no dead
  entries such as one-letter phrases or symbols containing underscores);
* extraction on realistic questions lands on the expected terms, and the
  deliberately ambiguous words (MAE, lead, force field, MPa, superconducting
  Tc) do not land on the wrong ones.

Unit tests build the vocabulary without an ontology. The real-data tests run
only when LUPINE_RHIZO_ROOT (and, for the live ontology, LUPINE_LEDGER_ROOT)
name checkouts.
"""

from __future__ import annotations

import json
import os
import re
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability import facets as F  # noqa: E402
from tools.solvability.ontology import ID_PATTERNS, Ontology  # noqa: E402
from tools.solvability.vocabulary import (  # noqa: E402
    TERM_KINDS,
    VOCABULARY_SCHEMA,
    Vocabulary,
    load_vocabulary,
    phrase_tokens,
)

RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")
LEDGER_ENV = os.environ.get("LUPINE_LEDGER_ROOT")
REGISTRY_DIR = ROOT / "data" / "solvability"
VOCAB_PATH = REGISTRY_DIR / "vocabulary.v1.json"

# Material facet values as the catalog adapters emit them for Rhizo data.
# fmt: off
MATERIALS = [
    "Ag", "Al", "Au", "Ca", "CoCrFeNi", "CoCrNi", "CoNi", "Cr", "CrBr3", "CrCl3", "CrI3", "CsPbI3", "CsSnI3",
    "Cu", "Fe", "FeNi", "KCl", "Li2S", "LiBr", "LiCl", "LiF", "LiI", "LiS", "MgO", "Mo", "NaCl", "Nb", "Ni",
    "Ni3Al", "NiAl", "Pb", "Pd", "Pt", "Si", "Sr", "Ta", "V", "W",
]
# fmt: on

KIND_PREFIX = {
    "property": "property:",
    "material_class": "class:",
    "material": "material:",
    "model": "model:",
    "capability": "capability:",
    "method": "method:",
    "concept": "concept:",
    "excluded": "excluded:",
}
ALLOWED_FACETS = {"property", "class", "material", "model", "capability", "produces", "concept", "method"}
RAW_TOKEN = re.compile(r"[A-Za-z0-9]+(?:[-.][A-Za-z0-9]+)*")
FORMULA = re.compile(r"[A-Z][A-Za-z0-9]*")


def _ontology_id(value: str) -> bool:
    return any(re.match(p, value) for p in ID_PATTERNS.values())


@pytest.fixture(scope="module")
def doc() -> dict[str, Any]:
    return json.loads(VOCAB_PATH.read_text(encoding="utf-8"))


@pytest.fixture(scope="module")
def terms(doc: dict[str, Any]) -> list[dict[str, Any]]:
    return list(doc["terms"])


@pytest.fixture(scope="module")
def vocab() -> Vocabulary:
    return load_vocabulary(REGISTRY_DIR, ontology=None, materials=MATERIALS)


def _ids(vocabulary: Vocabulary, text: str) -> tuple[set[str], list[str]]:
    matches, unrecognized = vocabulary.extract(text)
    return {m.term.id for m in matches}, unrecognized


# ---------------------------------------------------------------------------
# File shape and facet integrity
# ---------------------------------------------------------------------------


def test_schema_and_term_shape(doc: dict[str, Any], terms: list[dict[str, Any]]) -> None:
    assert doc["schema"] == VOCABULARY_SCHEMA
    assert set(doc) == {"schema", "terms"}
    ids = [t["id"] for t in terms]
    assert len(ids) == len(set(ids)), "duplicate term ids"
    assert ids == sorted(ids), "terms must be sorted by id for deterministic diffs"
    for t in terms:
        assert set(t) <= {"id", "kind", "label", "synonyms", "symbols", "facets", "ontology", "note"}, t["id"]
        assert t["kind"] in TERM_KINDS, t["id"]
        assert t["id"].startswith(KIND_PREFIX[t["kind"]]), t["id"]
        assert isinstance(t["label"], str) and t["label"].strip(), t["id"]
        syns = t.get("synonyms", [])
        assert all(isinstance(s, str) and s.strip() for s in syns), t["id"]
        lowered = [s.lower() for s in syns]
        assert len(lowered) == len(set(lowered)), f"{t['id']}: duplicate synonym"
        assert set(t.get("facets", {})) <= ALLOWED_FACETS, t["id"]


def test_facet_values_exist_in_facet_tables(terms: list[dict[str, Any]]) -> None:
    for t in terms:
        facets = t.get("facets", {})
        for pid in facets.get("property", []):
            assert pid in F.PROPERTIES, f"{t['id']}: unknown property {pid}"
        for cid in facets.get("class", []):
            assert cid in F.CLASSES, f"{t['id']}: unknown class {cid}"
        for mid in facets.get("model", []):
            assert mid in F.MODEL_ALIASES, f"{t['id']}: unknown model {mid}"
        for cap in facets.get("capability", []):
            assert cap in F.CAPABILITIES, f"{t['id']}: unknown capability {cap}"
        for method in facets.get("method", []):
            assert method in F.CERTIFIED_REFERENCE_METHODS, f"{t['id']}: unknown reference method {method}"
        for mat in facets.get("material", []):
            assert FORMULA.fullmatch(mat), f"{t['id']}: material {mat} is not a formula"
        for cid in facets.get("concept", []) + t.get("ontology", []):
            assert _ontology_id(cid), f"{t['id']}: {cid} is not an ontology id"
        if "produces" in facets:
            caps = facets.get("capability", [])
            assert caps, f"{t['id']}: produces without a capability"
            allowed = {p for cap in caps for p in F.capability_properties(cap)}
            assert set(facets["produces"]) <= allowed, f"{t['id']}: produces more than its capability"


def test_kind_specific_facets(terms: list[dict[str, Any]]) -> None:
    for t in terms:
        facets = t.get("facets", {})
        kind = t["kind"]
        if kind == "property":
            assert facets.get("property"), t["id"]
            pid = t["id"].split(":", 1)[1]
            if pid in F.PROPERTIES:
                assert facets["property"] == [pid], f"{t['id']} must map to itself"
        elif kind == "material_class":
            assert facets.get("class"), t["id"]
            cid = t["id"].split(":", 1)[1]
            if cid in F.CLASSES:
                assert facets["class"] == [cid], t["id"]
                assert t.get("ontology", []) == sorted(F.CLASSES[cid][1]), t["id"]
        elif kind == "material":
            formula = t["id"].split(":", 1)[1]
            assert facets.get("material") == [formula], t["id"]
            assert t.get("symbols") == [formula], t["id"]
        elif kind == "model":
            assert facets.get("model"), t["id"]
        elif kind == "capability":
            assert facets.get("capability") == [t["id"].split(":", 1)[1]], t["id"]
        elif kind == "concept":
            cid = t["id"].split(":", 1)[1]
            assert facets.get("concept") == [cid] and t.get("ontology") == [cid], t["id"]
        elif kind == "excluded":
            assert re.fullmatch(r"excluded:X[1-9]", t["id"]) and not facets, t["id"]


def test_facet_tables_are_covered(terms: list[dict[str, Any]]) -> None:
    by_id = {t["id"]: t for t in terms}
    for cap in F.CAPABILITIES:
        assert f"capability:{cap}" in by_id, f"no capability term for {cap}"
        assert by_id[f"capability:{cap}"].get("synonyms"), cap
    for cid in F.CLASSES:
        assert by_id.get(f"class:{cid}", {}).get("synonyms"), f"no class synonyms for {cid}"
    named = {
        pid
        for t in terms
        if t["kind"] == "property" and (t.get("synonyms") or t.get("symbols"))
        for pid in t["facets"]["property"]
    }
    assert set(F.PROPERTIES) <= named, sorted(set(F.PROPERTIES) - named)
    locked = by_id["model:locked-campaign-models"]["facets"]["model"]
    assert locked == sorted(F.LOCKED_CAMPAIGN_MODELS)


def test_every_synonym_and_symbol_is_reachable(terms: list[dict[str, Any]]) -> None:
    for t in terms:
        for syn in t.get("synonyms", []):
            toks = phrase_tokens(syn)
            assert toks, f"{t['id']}: synonym {syn!r} has no tokens"
            assert not (len(toks) == 1 and len(toks[0]) < 3), (
                f"{t['id']}: synonym {syn!r} is dropped as a short single token; use a symbol"
            )
        for sym in t.get("symbols", []):
            assert RAW_TOKEN.fullmatch(sym), f"{t['id']}: symbol {sym!r} can never match a raw token"


def test_phrase_collisions_are_only_the_intended_ones(vocab: Vocabulary) -> None:
    phrases: dict[tuple[str, ...], set[str]] = defaultdict(set)
    for term in vocab.terms.values():
        for syn in {term.label, *term.synonyms}:
            toks = tuple(phrase_tokens(syn))
            if toks and not (len(toks) == 1 and len(toks[0]) < 3):
                phrases[toks].add(term.id)
    collisions = {" ".join(k): sorted(v) for k, v in phrases.items() if len(v) > 1}
    # A base label shared by several property ids ("bulk modulus", "surface
    # energy") is not generated as a synonym, so the curated terms own those
    # phrases outright and no phrase names two terms.
    assert collisions == {}
    assert _ids(vocab, "bulk modulus")[0] == {"property:B0"}
    assert _ids(vocab, "surface energies")[0] == {"property:gamma"}


def test_merges_into_generated_terms(vocab: Vocabulary) -> None:
    c44 = vocab.get("property:C44")
    assert c44 is not None and c44.label == "elastic constant C44" and "C44" in c44.symbols
    perov = vocab.get("class:perovskites")
    assert perov is not None and "halide perovskites" in perov.synonyms
    assert perov.facets == {"class": ["perovskites"]}
    chg = vocab.get("model:chgnet")
    assert chg is not None and chg.facets == {"model": ["chgnet"]}
    tungsten = vocab.get("material:W")
    assert tungsten is not None and "tungsten" in tungsten.synonyms and tungsten.symbols == ["W"]


# ---------------------------------------------------------------------------
# Extraction on realistic questions
# ---------------------------------------------------------------------------

QUESTIONS: list[tuple[str, set[str], set[str]]] = [
    (
        "Can CHGNet predict C44 for halide perovskites?",
        {"model:chgnet", "property:C44", "class:perovskites"},
        set(),
    ),
    ("phonon dispersion of tungsten", {"capability:calc.phonon", "material:W"}, set()),
    (
        "Li migration barriers in solid electrolytes within 40 meV",
        {"property:E_mig", "class:li-ion-conductors"},
        set(),
    ),
    (
        "Can MACE-MP-0 reproduce experimental surface energies of fcc metals?",
        {"model:mace-mp-medium", "property:gamma_poly", "class:metals-fcc"},
        {"property:gamma"},
    ),
    (
        "Curie temperature of CrI3 with spin-orbit coupling",
        {"property:T_c", "material:CrI3", "capability:dft.gpaw.soc"},
        set(),
    ),
    (
        "stacking fault energy (SFE) of nickel with SevenNet",
        {"property:SFE", "material:Ni", "model:sevennet"},
        set(),
    ),
    (
        "vacancy formation energy in refractory bcc metals using MACE",
        {"property:E_vac", "class:metals-bcc", "model:mace"},
        set(),
    ),
    (
        "Elastic constants (Cij) of magnesium oxide from foundation models",
        {"property:elastic-constants", "material:MgO", "model:locked-campaign-models"},
        set(),
    ),
    (
        "adsorption energies on catalyst surfaces with UMA",
        {"property:E_ads", "class:adsorbate-surfaces", "model:uma-s-1p1"},
        set(),
    ),
    ("NEB barriers for LiF with MPA-0", {"property:E_mig", "material:LiF", "model:mace-mpa-0-medium"}, set()),
    (
        "surface energy of the (110) facet of gold",
        {"property:gamma", "property:gamma_110", "material:Au"},
        set(),
    ),
    (
        "superconducting Tc of cuprates",
        {"capability:calc.electron_phonon", "class:superconductors"},
        {"property:T_c"},
    ),
    (
        "magnetic anisotropy energy of 2D magnets from the GPAW force theorem",
        {"property:MCA", "class:2d-magnets", "capability:dft.gpaw.soc"},
        {"property:forces"},
    ),
    (
        "melting point and thermal expansion of iron",
        {"property:T_melt", "property:alpha_300K", "material:Fe"},
        set(),
    ),
    (
        "Does the bulk modulus of sodium chloride from classical potentials match experiment?",
        {"property:B0", "material:NaCl", "model:classical", "method:experiment"},
        {"property:B0_300K"},
    ),
    ("Schottky defects in rock salt halides", {"property:E_schottky", "class:ionics-rocksalt"}, set()),
    (
        "non-cubic elastic constants C33 and C13 of hcp metals",
        {"capability:calc.elastic.noncubic", "class:metals-hcp"},
        {"property:elastic-constants"},
    ),
    ("Can CHGNet predict C11 for Cu?", {"model:chgnet", "property:C11", "material:Cu"}, set()),
    ("shear modulus of tungsten", {"property:cubic-elastic-derived", "material:W"}, set()),
    ("barrier error in battery materials", {"concept:E4", "concept:MC4"}, set()),
    (
        "Do universal MLIPs show PES softening in the elastic tensor of high-entropy alloys?",
        {"model:locked-campaign-models", "concept:E5", "property:elastic-constants", "class:hea"},
        set(),
    ),
    (
        "van der Waals magnets such as chromium triiodide",
        {"class:2d-magnets", "material:CrI3"},
        {"concept:E6"},
    ),
    (
        "Born stability of LiS with the MatPES ensemble",
        {"method:born", "material:LiS", "model:matpes"},
        set(),
    ),
    (
        "Is the CI-NEB-PBE barrier for LiBr reproduced by r2SCAN?",
        {"method:ci-neb", "material:LiBr", "method:r2scan"},
        set(),
    ),
    ("Can the engine predict stacking faults in steels?", {"property:SFE", "excluded:X1"}, set()),
    (
        "nudged elastic band barriers in LiCl",
        {"capability:calc.migration.neb", "property:E_mig", "material:LiCl"},
        {"property:elastic-constants"},
    ),
]


@pytest.mark.parametrize(("text", "expected", "forbidden"), QUESTIONS, ids=[q[0][:48] for q in QUESTIONS])
def test_extraction(vocab: Vocabulary, text: str, expected: set[str], forbidden: set[str]) -> None:
    found, _unrecognized = _ids(vocab, text)
    assert expected <= found, f"missing {sorted(expected - found)}; got {sorted(found)}"
    assert not (forbidden & found), f"unexpected {sorted(forbidden & found)}"


def test_group_terms_expand_to_facets(vocab: Vocabulary) -> None:
    matches, _ = vocab.extract("elastic constants of Cu from MACE")
    by_id = {m.term.id: m.term for m in matches}
    assert by_id["property:elastic-constants"].facets["property"] == ["C11", "C12", "C44"]
    assert by_id["model:mace"].facets["model"] == ["mace-mp-medium", "mace-mp-small", "mace-mpa-0-medium"]
    phonon = vocab.get("capability:calc.phonon")
    assert phonon is not None and phonon.facets["produces"] == ["omega_phonon"]
    e4 = vocab.get("concept:E4")
    assert e4 is not None and e4.facets["property"] == ["E_mig"]


@pytest.mark.parametrize(
    ("text", "forbidden", "left_unrecognized"),
    [
        ("Is the barrier MAE of ORB within 40 meV?", {"property:MCA"}, "mae"),
        ("Does this lead to larger errors?", {"material:Pb"}, "lead"),
        ("Are MLIP force fields good enough?", {"property:forces"}, "fields"),
        ("residual stress of 50 MPa in the slab", {"model:mace-mpa-0-medium"}, ""),
        ("a machine learning potential for silicon", {"concept:L2"}, ""),
        ("relative dispersion across the four locked models", set(), ""),
        ("scan the panel for outliers", {"method:r2scan"}, "scan"),
    ],
)
def test_ambiguous_words_do_not_overreach(
    vocab: Vocabulary, text: str, forbidden: set[str], left_unrecognized: str
) -> None:
    found, unrecognized = _ids(vocab, text)
    assert not (forbidden & found), f"unexpected {sorted(forbidden & found)}"
    if left_unrecognized:
        assert left_unrecognized in unrecognized


def test_forces_symbol_matches_the_word_not_force_field(vocab: Vocabulary) -> None:
    assert "property:forces" in _ids(vocab, "forces on MPtrj structures")[0]
    assert "property:forces" in _ids(vocab, "Forces from SevenNet")[0]
    assert "property:forces" not in _ids(vocab, "force field accuracy")[0]


# ---------------------------------------------------------------------------
# Real data (skipped unless LUPINE_RHIZO_ROOT / LUPINE_LEDGER_ROOT are set)
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_materials_exist_in_rhizo_catalog(terms: list[dict[str, Any]]) -> None:
    from tools.solvability.catalog import build_catalog
    from tools.solvability.sources import SourceSet

    catalog = build_catalog(SourceSet(rhizo=Path(str(RHIZO_ENV))))
    known = set(catalog.facet_values("reference", "material"))
    known |= set(catalog.facet_values("prediction", "material"))
    named = {m for t in terms for m in t.get("facets", {}).get("material", [])}
    assert named <= known, f"materials not in the Rhizo catalog: {sorted(named - known)}"
    assert set(MATERIALS) <= known, sorted(set(MATERIALS) - known)


def _live_ontology() -> Ontology:
    from tools.solvability.ontology import load_ontology
    from tools.solvability.sources import SourceSet

    return load_ontology(
        SourceSet(rhizo=Path(str(RHIZO_ENV)), ledger=Path(str(LEDGER_ENV)) if LEDGER_ENV else None)
    )


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_concept_and_excluded_ids_match_the_ontology(terms: list[dict[str, Any]]) -> None:
    ontology = _live_ontology()
    for t in terms:
        for cid in t.get("ontology", []) + t.get("facets", {}).get("concept", []):
            assert ontology.valid(cid), f"{t['id']}: {cid} not in the ontology"
        if t["kind"] == "concept":
            concept = ontology.get(t["id"].split(":", 1)[1])
            assert concept is not None, t["id"]
            assert t["label"].startswith(f"{concept.id} "), t["id"]
            if LEDGER_ENV:  # the Rhizo fallback snapshot words some names differently
                name = re.sub(r"\s*\([^)]*\)", "", concept.name).strip()
                assert t["label"] == f"{concept.id} {name}", t["id"]
        if t["kind"] == "excluded":
            index = int(t["id"].removeprefix("excluded:X")) - 1
            assert ontology.excluded_classes[index]["name"] == t["label"], t["id"]


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
@pytest.mark.parametrize(
    ("text", "expected", "forbidden"),
    [q for q in QUESTIONS if "C11" not in q[0]],
    ids=[q[0][:48] for q in QUESTIONS if "C11" not in q[0]],
)
def test_extraction_with_live_ontology(text: str, expected: set[str], forbidden: set[str]) -> None:
    vocabulary = load_vocabulary(REGISTRY_DIR, _live_ontology(), MATERIALS)
    found, _ = _ids(vocabulary, text)
    assert expected <= found, f"missing {sorted(expected - found)}; got {sorted(found)}"
    assert not (forbidden & found), f"unexpected {sorted(forbidden & found)}"


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_c11_resolves_to_the_elastic_constant_with_live_ontology() -> None:
    vocabulary = load_vocabulary(REGISTRY_DIR, _live_ontology(), MATERIALS)
    found, _ = _ids(vocabulary, "Can CHGNet predict C11 for Cu?")
    assert "property:C11" in found
