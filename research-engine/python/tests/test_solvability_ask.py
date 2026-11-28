"""Tests for tools/solvability/ask.py and the extraction in tools/solvability/vocabulary.py.

A small closed vocabulary (facet-derived terms, a tiny ontology built with
``build_concepts``, a few curated terms) is matched against free text:
longest phrase first, plural folding, case-sensitive symbols such as ``W``
and ``C44``, and unrecognized words surfaced rather than ignored. The
verdicts ``answerable_now``, ``runnable``, ``blocked``, ``out_of_scope`` and
``underspecified`` are checked on a synthetic catalog, as are the related
registered questions.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.ask import OUT_OF_SCOPE, UNDERSPECIFIED, check_answerable  # noqa: E402
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.model import (  # noqa: E402
    ANSWERABLE_NOW,
    BLOCKED,
    GATED,
    RUNNABLE,
    Assessment,
    Question,
    Requirement,
    Resource,
)
from tools.solvability.ontology import Ontology, build_concepts  # noqa: E402
from tools.solvability.vocabulary import (  # noqa: E402
    Term,
    Vocabulary,
    load_vocabulary,
    phrase_tokens,
)

RAW_ONTOLOGY: dict[str, Any] = {
    "errorTypes": [{"id": "T1", "name": "Reference-method bias"}],
    "emblems": [],
    "materialClasses": [{"id": "MC6", "name": "2D magnets", "dominantErrorTypes": ["T1"], "chain": "C2"}],
    "discoveryChains": [
        {"id": "C1", "class": "Battery materials", "capability": "Barrier-accurate MLIPs", "readiness": "M"},
        {"id": "C2", "class": "Magnets", "capability": "Spin-aware MLIPs", "readiness": "M"},
    ],
    "acceptanceTests": [
        {"id": "Z1", "chain": "C1", "test": "Barrier MAE <= 40 meV"},
        {"id": "Z2", "chain": "C2", "test": "Anisotropy ordering"},
    ],
    "dataLevers": [],
    "killCriteria": [],
    "excludedClasses": [{"name": "Conventional steels, simple metals", "reason": "Fail A1"}],
}

CURATED_TERMS: list[dict[str, Any]] = [
    {
        "id": "capability:calc.elastic.cubic",
        "kind": "capability",
        "label": "cubic elastic constants",
        "synonyms": ["elastic constants"],
        "facets": {"capability": ["calc.elastic.cubic"], "produces": ["C11", "C12", "C44"]},
    },
    {
        "id": "capability:calc.phonon",
        "kind": "capability",
        "label": "phonon calculation",
        "facets": {"capability": ["calc.phonon"], "produces": ["omega_phonon"]},
    },
    {"id": "method:vacancy", "kind": "method", "label": "vacancy"},
    {
        "id": "method:vacancy-hop",
        "kind": "method",
        "label": "vacancy migration barrier",
        "facets": {"property": ["E_mig"]},
    },
    {
        "id": "method:ci-neb",
        "kind": "method",
        "label": "climbing image nudged elastic band",
        "symbols": ["CI-NEB"],
        "facets": {"method": ["CI-NEB-PBE"]},
    },
]

MATERIALS = ["Ag", "Au", "Cu", "LiF", "W"]


def tiny_ontology() -> Ontology:
    return Ontology(
        source="content/ontology/lupine-ontology.json",
        sha256="sha256:" + "0" * 64,
        verified=True,
        verification="synthetic",
        concepts=build_concepts(RAW_ONTOLOGY),
        excluded_classes=[
            {"name": e["name"], "reason": e["reason"]} for e in RAW_ONTOLOGY["excludedClasses"]
        ],
        raw=RAW_ONTOLOGY,
    )


@pytest.fixture()
def vocabulary(tmp_path: Path) -> Vocabulary:
    doc = {"schema": "lupine.solvability.vocabulary.v1", "terms": CURATED_TERMS}
    (tmp_path / "vocabulary.v1.json").write_text(json.dumps(doc), encoding="utf-8")
    return load_vocabulary(tmp_path, tiny_ontology(), MATERIALS)


def resource(kind: str, rid: str, certified: bool = True, **facets: Any) -> Resource:
    return Resource(
        id=f"{kind}:test:{rid}",
        kind=kind,
        path=f"data/{kind}/{rid}.json",
        facets=facets,
        certified=certified,
        certification="recorded" if certified else "no citation",
    )


@pytest.fixture()
def catalog() -> Catalog:
    return Catalog(
        [
            resource("reference", "c44-cu", property="C44", material="Cu", **{"class": "metals-fcc"}),
            resource("reference", "c44-ag", property="C44", material="Ag", **{"class": "metals-fcc"}),
            resource("reference", "c44-au", False, property="C44", material="Au", **{"class": "metals-fcc"}),
            resource(
                "prediction",
                "c44-cu-chgnet",
                property="C44",
                material="Cu",
                model="chgnet",
                **{"class": "metals-fcc"},
            ),
            resource(
                "capability", "elastic", capability="calc.elastic.cubic", properties=["C11", "C12", "C44"]
            ),
            resource("model", "chgnet", model="chgnet"),
            resource("model", "orb", False, model="orb-v3"),
        ]
    )


def term_ids(vocabulary: Vocabulary, text: str) -> list[str]:
    matches, _ = vocabulary.extract(text)
    return [m.term.id for m in matches]


# ---------------------------------------------------------------------------
# Extraction
# ---------------------------------------------------------------------------


def test_longest_phrase_wins(vocabulary: Vocabulary) -> None:
    matches, _ = vocabulary.extract("What is the vacancy migration barrier in LiF?")
    ids = [m.term.id for m in matches]
    assert "method:vacancy-hop" in ids
    assert "method:vacancy" not in ids
    assert "property:E_mig" not in ids
    hop = next(m for m in matches if m.term.id == "method:vacancy-hop")
    assert hop.text == "vacancy migration barrier"
    assert "material:LiF" in ids
    assert term_ids(vocabulary, "a vacancy alone") == ["method:vacancy"]


def test_plural_folding(vocabulary: Vocabulary) -> None:
    assert "property:E_mig" in term_ids(vocabulary, "Are migration barriers reproduced?")
    assert "class:perovskites" in term_ids(vocabulary, "one perovskite")
    assert "class:perovskites" in term_ids(vocabulary, "several perovskites")
    assert term_ids(vocabulary, "two vacancies") == ["method:vacancy"]
    assert phrase_tokens("vacancies perovskites boxes") == ["vacancy", "perovskite", "box"]


def test_case_sensitive_symbols(vocabulary: Vocabulary) -> None:
    assert term_ids(vocabulary, "Is the C44 of W within the gate?") == ["property:C44", "material:W"]
    lower = term_ids(vocabulary, "is the c44 of w within the gate?")
    assert "property:C44" not in lower
    assert "material:W" not in lower
    assert term_ids(vocabulary, "Does Z2 apply?") == ["concept:Z2"]
    assert term_ids(vocabulary, "does z2 apply?") == []


def test_hyphenated_symbols_and_phrases(vocabulary: Vocabulary) -> None:
    matches, _ = vocabulary.extract("Run CI-NEB with MACE-MP-small on LiF")
    by_id = {m.term.id: m for m in matches}
    assert by_id["method:ci-neb"].text == "CI-NEB"
    assert (by_id["method:ci-neb"].start, by_id["method:ci-neb"].end) == (1, 3)
    assert "model:mace-mp-small" in by_id
    assert "material:LiF" in by_id


def test_repeated_term_is_reported_once(vocabulary: Vocabulary) -> None:
    assert term_ids(vocabulary, "C44 and again C44") == ["property:C44"]


def test_unrecognized_words(vocabulary: Vocabulary) -> None:
    matches, unrecognized = vocabulary.extract("Can CHGNet predict the zorbitude of Cu at 300 K in 2D?")
    assert [m.term.id for m in matches] == ["model:chgnet", "material:Cu"]
    assert unrecognized == ["zorbitude"]


def test_unrecognized_are_sorted_and_unique(vocabulary: Vocabulary) -> None:
    _, unrecognized = vocabulary.extract("quux frobnicate quux bloop")
    assert unrecognized == ["bloop", "frobnicate", "quux"]


def test_vocabulary_merges_duplicate_ids() -> None:
    vocab = Vocabulary(
        [
            Term(
                id="property:X",
                kind="property",
                label="xenon flux",
                synonyms=["xf"],
                facets={"property": ["a0"]},
            ),
            Term(
                id="property:X",
                kind="property",
                label="ignored",
                synonyms=["xenon stream"],
                symbols=["XF"],
                facets={"property": ["B0"]},
            ),
        ]
    )
    term = vocab.get("property:X")
    assert term is not None
    assert term.label == "xenon flux"
    assert term.synonyms == ["xenon stream", "xf"]
    assert term.symbols == ["XF"]
    assert term.facets == {"property": ["B0", "a0"]}


def test_search_prefers_label_matches(vocabulary: Vocabulary) -> None:
    found = [t.id for t in vocabulary.search("phonon calculation")]
    assert found[0] == "capability:calc.phonon"
    assert vocabulary.search("") == []


# ---------------------------------------------------------------------------
# Verdicts
# ---------------------------------------------------------------------------


def test_answerable_now(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for Cu?", vocabulary, catalog)
    assert out["verdict"] == ANSWERABLE_NOW
    assert out["coverage"] == 1.0
    assert [(e["term"], e["status"]) for e in out["entities"]] == [
        ("model:chgnet", "covered"),
        ("property:C44", "covered"),
        ("material:Cu", "covered"),
    ]
    assert out["blockers"] == []
    assert out["uncovered"] == []
    joint = out["joint"]["C44"]
    assert joint["reference"]["materials"] == ["Cu"]
    assert joint["prediction"]["models"] == ["chgnet"]
    assert joint["calculator"] == ["calc.elastic.cubic"]
    assert out["advisory"].startswith("A planning aid")


def test_runnable(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for Ag?", vocabulary, catalog)
    assert out["verdict"] == RUNNABLE
    assert out["blockers"] == [
        "COMPUTE: C44 | predictions for Ag must be computed (calculator and references exist)"
    ]


def test_blocked_on_uncertified_reference(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for Au?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    assert "UNCERTIFIED: C44 | no certified reference values for Au" in out["blockers"]
    assert out["uncovered"] == ["material:Au"]
    assert out["coverage"] == pytest.approx(0.6667)


def test_blocked_without_references_or_calculator(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict the band gap of Cu?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    assert out["blockers"] == [
        "INCOMPLETE: band_gap | no certified reference values for Cu",
        "INCOMPLETE: band_gap | no predictions for Cu and no calculator that can produce them",
    ]
    assert out["uncovered"] == ["property:band_gap"]


def test_blocked_on_unusable_model(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can ORB predict C44 for Cu?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    # The blocker carries the model's own certification text, not a generic claim
    # that the model is absent from every catalog.
    assert "INCOMPLETE: orb-v3 | model not usable (orb-v3: no citation)" in out["blockers"]
    statuses = {e["term"]: e["status"] for e in out["entities"]}
    assert statuses["model:orb-v3"] == "uncertified"


def test_blocked_on_missing_capability(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Do we have a phonon calculation for Cu?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    assert "INCOMPLETE: calc.phonon | no evidence-grade calculator or lane" in out["blockers"]
    assert "omega_phonon" in out["joint"]


def test_capability_term_names_the_properties_it_produces(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Are cubic elastic constants available for Cu?", vocabulary, catalog)
    assert sorted(out["joint"]) == ["C11", "C12", "C44"]
    assert out["verdict"] == BLOCKED


def test_uncovered_non_property_term_blocks(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for W?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    assert "INCOMPLETE: material:W | nothing in the catalog binds this term" in out["blockers"]


def test_out_of_scope(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for simple metals?", vocabulary, catalog)
    assert out["verdict"] == OUT_OF_SCOPE
    assert out["excluded"] == [{"text": "simple metals", "term": "excluded:X1", "reason": "Fail A1"}]
    assert all(e["term"] != "excluded:X1" for e in out["entities"])


def test_underspecified(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("What about perovskites?", vocabulary, catalog)
    assert out["verdict"] == UNDERSPECIFIED
    assert out["caveats"][0].startswith("Name an observable")
    empty = check_answerable("Hello there?", vocabulary, catalog)
    assert empty["verdict"] == UNDERSPECIFIED
    assert empty["coverage"] == 0.0
    assert empty["entities"] == []


def test_concept_terms_count_as_covered(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Does the Z2 test hold for C44 of Cu?", vocabulary, catalog)
    statuses = {e["term"]: e["status"] for e in out["entities"]}
    assert statuses["concept:Z2"] == "covered"


def test_unrecognized_words_become_a_caveat(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict the zorbitude of Cu?", vocabulary, catalog)
    assert out["unrecognized"] == ["zorbitude"]
    assert any("zorbitude" in c for c in out["caveats"])


def test_output_is_deterministic(vocabulary: Vocabulary, catalog: Catalog) -> None:
    text = "Can CHGNet or ORB predict C44 and the band gap for Cu, Ag and Au perovskites?"
    first = json.dumps(check_answerable(text, vocabulary, catalog), sort_keys=True)
    second = json.dumps(check_answerable(text, vocabulary, catalog), sort_keys=True)
    assert first == second


# ---------------------------------------------------------------------------
# Related registered questions
# ---------------------------------------------------------------------------


def registered(
    qid: str,
    verdict: str,
    spec: dict[str, Any],
    *,
    chains: list[str] | None = None,
    terms: list[str] | None = None,
) -> Assessment:
    q = Question(
        id=qid,
        title=f"Title {qid}",
        question=f"{qid}?",
        kind="campaign",
        stage="idea",
        requirements=[Requirement("r", "reference", spec)],
        bindings={"chains": chains} if chains else {},
        terms=terms or [],
    )
    return Assessment(q, [], verdict, 0.5, [], [], {"steps": 0, "effort": "none"})


def test_related_questions(vocabulary: Vocabulary, catalog: Catalog) -> None:
    assessments = [
        registered("c44-only", BLOCKED, {"property": "C44"}),
        registered("c44-cu", GATED, {"property": "elastic_constant_C44", "materials": ["Cu"]}),
        registered("barriers", BLOCKED, {"property": "E_mig", "materials": ["LiF"]}),
        registered("z2-chain", BLOCKED, {"property": "MCA"}, chains=["C2"], terms=["model:chgnet"]),
    ]
    out = check_answerable("Can CHGNet predict C44 for Cu?", vocabulary, catalog, assessments)
    assert out["related_questions"] == [
        {
            "id": "c44-cu",
            "title": "Title c44-cu",
            "verdict": GATED,
            "coverage": 0.5,
            "overlap": ["material:Cu", "property:C44"],
        },
        {
            "id": "c44-only",
            "title": "Title c44-only",
            "verdict": BLOCKED,
            "coverage": 0.5,
            "overlap": ["property:C44"],
        },
        {
            "id": "z2-chain",
            "title": "Title z2-chain",
            "verdict": BLOCKED,
            "coverage": 0.5,
            "overlap": ["model:chgnet"],
        },
    ]
    concept = check_answerable("Is C2 ready?", vocabulary, catalog, assessments)
    assert [r["id"] for r in concept["related_questions"]] == ["z2-chain"]


def test_related_questions_capped_at_eight(vocabulary: Vocabulary, catalog: Catalog) -> None:
    assessments = [registered(f"q{i:02d}", BLOCKED, {"property": "C44"}) for i in range(12)]
    out = check_answerable("C44 for Cu?", vocabulary, catalog, assessments)
    assert [r["id"] for r in out["related_questions"]] == [f"q{i:02d}" for i in range(8)]


# ---------------------------------------------------------------------------
# Unknown formulas, method terms, unit symbols, tie-breaks
# ---------------------------------------------------------------------------


def test_unknown_formula_blocks_instead_of_widening(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("Can CHGNet predict C44 for MoS2?", vocabulary, catalog)
    assert out["verdict"] == BLOCKED
    assert "INCOMPLETE: MoS2 | material not in the vocabulary or catalog" in out["blockers"]
    assert "MoS2" in out["unrecognized"]


def test_ordinary_capitalised_words_are_not_formulas(vocabulary: Vocabulary, catalog: Catalog) -> None:
    out = check_answerable("In DFT with SOC, is C44 for Cu reproduced by CHGNet?", vocabulary, catalog)
    assert not any("material not in the vocabulary" in b for b in out["blockers"])


def test_method_terms_filter_references(vocabulary: Vocabulary) -> None:
    catalog = Catalog(
        [
            resource("reference", "mig-exp", property="E_mig", material="LiF", method="experiment"),
            resource("reference", "mig-neb", property="E_mig", material="LiF", method="CI-NEB-PBE"),
            resource("prediction", "mig-chg", property="E_mig", material="LiF", model="chgnet"),
        ]
    )
    out = check_answerable("Is the CI-NEB migration barrier of LiF reproduced?", vocabulary, catalog)
    statuses = {e["term"]: e["status"] for e in out["entities"]}
    assert statuses["method:ci-neb"] == "covered"
    assert out["joint"]["E_mig"]["reference"]["resources"] == 1
    assert out["verdict"] == ANSWERABLE_NOW


def test_one_letter_symbol_inside_a_unit_is_not_a_material(vocabulary: Vocabulary) -> None:
    assert "material:W" not in term_ids(vocabulary, "C44 in GPa and conductivity in W/m/K")
    assert "material:W" in term_ids(vocabulary, "C44 of W")


def test_property_symbol_beats_ontology_id_on_the_same_span(tmp_path: Path) -> None:
    raw = dict(RAW_ONTOLOGY)
    raw["discoveryChains"] = [*RAW_ONTOLOGY["discoveryChains"], {"id": "C11", "class": "Fusion", "readiness": "L"}]
    ontology = Ontology(
        source="content/ontology/lupine-ontology.json",
        sha256="sha256:" + "0" * 64,
        verified=True,
        verification="synthetic",
        concepts=build_concepts(raw),
        excluded_classes=[],
        raw=raw,
    )
    doc = {"schema": "lupine.solvability.vocabulary.v1", "terms": CURATED_TERMS}
    (tmp_path / "vocabulary.v1.json").write_text(json.dumps(doc), encoding="utf-8")
    vocab = load_vocabulary(tmp_path, ontology, MATERIALS)
    ids = term_ids(vocab, "Can CHGNet predict C11 for Cu?")
    assert "property:C11" in ids
    assert "concept:C11" not in ids
