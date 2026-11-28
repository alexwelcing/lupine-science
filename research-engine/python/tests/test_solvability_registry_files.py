"""Tests for the committed solvability registry files and their JSON Schemas.

Checks that data/solvability/{questions,vocabulary,policy}.v1.json validate
against schemas/solvability-*.v1.schema.json, that the schemas are valid
Draft 2020-12 documents whose enums match the engine's constants (so the
schema and the code cannot drift apart), and that every id the registry
names (compute tiers, capabilities, properties, models, classes, facet
values) exists in the policy or the facet tables. Real-data checks run only
when LUPINE_RHIZO_ROOT is set.
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from jsonschema import Draft202012Validator  # noqa: E402

from tools.solvability import assess, facets, model, resolve, vocabulary  # noqa: E402

REGISTRY = ROOT / "data" / "solvability"
SCHEMAS = ROOT / "schemas"
SCHEMA_ID_BASE = "https://github.com/alexwelcing/lupine-rhizo/blob/main/schemas/"
RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")
LEDGER_ENV = os.environ.get("LUPINE_LEDGER_ROOT")

PAIRS = {
    "questions.v1.json": "solvability-questions.v1.schema.json",
    "vocabulary.v1.json": "solvability-vocabulary.v1.schema.json",
    "policy.v1.json": "solvability-policy.v1.schema.json",
}
ALL_SCHEMAS = sorted([*PAIRS.values(), "solvability-report.v1.schema.json"])


def load(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def schema(name: str) -> dict[str, Any]:
    return load(SCHEMAS / name)


def errors(schema_name: str, doc: Any) -> list[str]:
    validator = Draft202012Validator(schema(schema_name))
    return sorted(f"{list(e.absolute_path)}: {e.message}" for e in validator.iter_errors(doc))


def questions() -> list[dict[str, Any]]:
    return load(REGISTRY / "questions.v1.json")["questions"]


def requirements(kind: str | None = None) -> list[tuple[str, dict[str, Any]]]:
    return [
        (q["id"], r)
        for q in questions()
        for r in q.get("requirements", [])
        if kind is None or r.get("kind") == kind
    ]


def as_list(value: Any) -> list[str]:
    if value is None:
        return []
    return [str(v) for v in value] if isinstance(value, list) else [str(value)]


# ---------------------------------------------------------------------------
# The schemas themselves
# ---------------------------------------------------------------------------


@pytest.mark.parametrize("name", ALL_SCHEMAS)
def test_schema_is_valid_draft_2020_12(name: str) -> None:
    doc = schema(name)
    Draft202012Validator.check_schema(doc)
    assert doc["$schema"] == "https://json-schema.org/draft/2020-12/schema"
    assert doc["$id"] == SCHEMA_ID_BASE + name
    assert doc["additionalProperties"] is False
    assert doc["title"]
    assert doc["description"]


def test_schema_files_have_no_local_paths() -> None:
    for name in ALL_SCHEMAS:
        text = (SCHEMAS / name).read_text(encoding="utf-8")
        assert "/home/" not in text
        assert "/Users/" not in text
        assert "C:\\\\" not in text


def _enum(doc: dict[str, Any], *pointer: str) -> list[str]:
    node: Any = doc
    for key in pointer:
        node = node[key]
    return list(node["enum"])


def test_questions_schema_enums_match_the_engine() -> None:
    doc = schema("solvability-questions.v1.schema.json")
    defs = doc["$defs"]
    assert _enum(defs, "question", "properties", "kind") == list(assess.QUESTION_KINDS)
    assert _enum(defs, "question", "properties", "stage") == list(assess.STAGES)
    assert set(_enum(defs, "question", "properties", "value")) == set(assess.VALUE_RANK)
    assert _enum(defs, "effort") == list(model.EFFORT_RANK)
    assert _enum(defs, "remediationKind") == list(model.REMEDIATION_KINDS)
    assert _enum(defs, "requirement", "properties", "kind") == list(model.REQUIREMENT_KINDS)
    assert set(defs["bindings"]["properties"]) == set(assess.BINDING_KEYS)
    assert set(defs["requirement"]["properties"]) == set(assess.REQUIREMENT_META)
    assert defs["identifier"]["pattern"] == assess.ID_RE.pattern
    assert doc["properties"]["schema"]["const"] == assess.QUESTIONS_SCHEMA
    gate = next(
        c for c in defs["requirement"]["allOf"] if c["if"]["properties"]["kind"].get("const") == "gate"
    )
    assert set(gate["then"]["properties"]["min_license"]["enum"]) == set(resolve.LICENSE_ORDER)


def test_report_schema_enums_match_the_engine() -> None:
    doc = schema("solvability-report.v1.schema.json")
    defs = doc["$defs"]
    assert _enum(defs, "verdict") == list(model.VERDICTS)
    assert _enum(defs, "requirementStatus") == list(model.REQUIREMENT_STATUSES)
    assert _enum(defs, "openStatus") == [s for s in model.REQUIREMENT_STATUSES if s != model.MET]
    assert _enum(defs, "effort") == list(model.EFFORT_RANK)
    assert _enum(defs, "remediationKind") == list(model.REMEDIATION_KINDS)
    assert _enum(defs, "resourceKind") == list(model.RESOURCE_KINDS)
    assert _enum(defs, "requirementKind") == list(model.REQUIREMENT_KINDS)
    assert _enum(defs, "assessment", "properties", "kind") == list(assess.QUESTION_KINDS)
    assert _enum(defs, "assessment", "properties", "stage") == list(assess.STAGES)
    assert set(_enum(defs, "assessment", "properties", "value")) == set(assess.VALUE_RANK)
    assert set(defs["bindings"]["properties"]) == set(assess.BINDING_KEYS)
    assert doc["properties"]["schema"]["const"] == "lupine.solvability.report.v1"


def test_vocabulary_and_policy_schema_consts() -> None:
    vocab = schema("solvability-vocabulary.v1.schema.json")
    assert vocab["properties"]["schema"]["const"] == vocabulary.VOCABULARY_SCHEMA
    assert _enum(vocab["$defs"], "term", "properties", "kind") == list(vocabulary.TERM_KINDS)
    policy = schema("solvability-policy.v1.schema.json")
    assert policy["properties"]["schema"]["const"] == assess.POLICY_SCHEMA
    assert set(policy["properties"]["effort_scale"]["required"]) == set(model.EFFORT_RANK)
    assert set(policy["properties"]["value_scale"]["required"]) == set(assess.VALUE_RANK)


def test_questions_schema_rejects_typical_mistakes() -> None:
    base = {
        "id": "ok-q",
        "title": "t",
        "question": "q?",
        "kind": "campaign",
        "stage": "idea",
        "requirements": [{"id": "r", "kind": "artifact", "path": "data/x.json", "why": "w"}],
    }
    good = {"schema": assess.QUESTIONS_SCHEMA, "questions": [base]}
    assert errors("solvability-questions.v1.schema.json", good) == []
    mutations = [
        {"id": "Bad_ID"},
        {"kind": "essay"},
        {"question": "no question mark"},
        {"bindings": {"chain": ["C1"]}},
        {"bindings": {"chains": ["C12"]}},
        {"sources": ["/abs/path.md"]},
        {"sources": ["../outside.md"]},
        {"requirements": []},
        {"requirements": [{"id": "r", "kind": "artifact", "why": "w"}]},
        {"requirements": [{"id": "r", "kind": "artifact", "path": "a", "glob": "b", "why": "w"}]},
        {"requirements": [{"id": "r", "kind": "artifact", "path": "/etc/passwd", "why": "w"}]},
        {"requirements": [{"id": "r", "kind": "reference", "materials": ["Cu"], "why": "w"}]},
        {
            "requirements": [
                {"id": "r", "kind": "reference", "property": "C44", "materials": "Cu", "why": "w"}
            ]
        },
        {"requirements": [{"id": "r", "kind": "model", "why": "w"}]},
        {"requirements": [{"id": "r", "kind": "compute", "tier": "cloud_gpu", "gpu_hours": -1, "why": "w"}]},
        {
            "requirements": [
                {
                    "id": "r",
                    "kind": "gate",
                    "class": "hea",
                    "property": "a0",
                    "min_license": "great",
                    "why": "w",
                }
            ]
        },
        {"requirements": [{"id": "r", "kind": "telepathy", "why": "w"}]},
        {
            "requirements": [
                {
                    "id": "r",
                    "kind": "approval",
                    "decision": "d",
                    "why": "w",
                    "remediation": {"action": "a", "kind": "prayer", "effort": "S"},
                }
            ]
        },
        {
            "requirements": [
                {
                    "id": "r",
                    "kind": "approval",
                    "decision": "d",
                    "why": "w",
                    "remediation": {"action": "a", "kind": "approval", "effort": "huge"},
                }
            ]
        },
        {"surprise": True},
    ]
    for mutation in mutations:
        doc = {"schema": assess.QUESTIONS_SCHEMA, "questions": [{**base, **mutation}]}
        assert errors("solvability-questions.v1.schema.json", doc), mutation


# ---------------------------------------------------------------------------
# Committed registry files
# ---------------------------------------------------------------------------


@pytest.mark.parametrize("data_name", sorted(PAIRS))
def test_registry_file_validates(data_name: str) -> None:
    assert errors(PAIRS[data_name], load(REGISTRY / data_name)) == []


def test_registry_files_have_no_local_paths() -> None:
    for name in PAIRS:
        text = (REGISTRY / name).read_text(encoding="utf-8")
        assert not re.search(r"(/home/|/Users/|/tmp/|(?<![A-Za-z])[A-Za-z]:\\\\)", text), name


def test_question_ids_and_requirement_ids_are_unique() -> None:
    ids = [q["id"] for q in questions()]
    assert len(ids) == len(set(ids))
    for q in questions():
        rids = [r["id"] for r in q["requirements"]]
        assert len(rids) == len(set(rids)), q["id"]


def test_registry_parses_and_validates_without_ontology() -> None:
    parsed, _doc = assess.load_questions(REGISTRY)
    assert assess.validate_questions(parsed, None) == []


def test_compute_tiers_exist_in_policy() -> None:
    tiers = load(REGISTRY / "policy.v1.json")["compute_tiers"]
    missing = sorted({(qid, r.get("tier")) for qid, r in requirements("compute")
                      if r.get("tier") not in tiers and not (r.get("tier") is None and r.get("hours_unknown"))})
    assert missing == []


def test_capability_ids_exist() -> None:
    missing = sorted(
        {
            (qid, r["capability"])
            for qid, r in requirements("capability")
            if r["capability"] not in facets.CAPABILITIES
        }
    )
    assert missing == []


def test_property_names_are_canonical() -> None:
    unknown = sorted(
        {
            (qid, p)
            for qid, r in requirements()
            if r["kind"] in ("reference", "prediction", "bound", "gate")
            for p in as_list(r.get("property"))
            if facets.canonical_property(p) is None
        }
    )
    assert unknown == []


def test_model_names_are_canonical() -> None:
    unknown = sorted(
        {
            (qid, m)
            for qid, r in requirements()
            if r["kind"] in ("prediction", "bound", "model")
            for m in as_list(r.get("models")) + as_list(r.get("model"))
            if facets.canonical_model(m) is None
        }
    )
    assert unknown == []


def test_class_ids_exist() -> None:
    unknown = sorted(
        {
            (qid, c)
            for qid, r in requirements()
            if r["kind"] in ("reference", "prediction", "bound", "gate")
            for c in as_list(r.get("class"))
            if c not in facets.CLASSES
        }
    )
    assert unknown == []


def test_question_terms_exist_in_the_static_vocabulary() -> None:
    known = {t.id for t in vocabulary.property_terms() + vocabulary.model_terms() + vocabulary.class_terms()}
    known |= {t["id"] for t in load(REGISTRY / "vocabulary.v1.json")["terms"]}
    unknown = sorted(
        {
            (q["id"], t)
            for q in questions()
            for t in q.get("terms", [])
            if not t.startswith(("material:", "concept:")) and t not in known
        }
    )
    assert unknown == []


def test_vocabulary_term_ids_are_unique() -> None:
    ids = [t["id"] for t in load(REGISTRY / "vocabulary.v1.json")["terms"]]
    assert len(ids) == len(set(ids))


def test_vocabulary_facet_values_are_canonical() -> None:
    allowed = {
        "property": set(facets.PROPERTIES),
        "produces": set(facets.PROPERTIES),
        "class": set(facets.CLASSES),
        "model": set(facets.MODEL_ALIASES),
        "capability": set(facets.CAPABILITIES),
    }
    bad = sorted(
        (t["id"], facet, value)
        for t in load(REGISTRY / "vocabulary.v1.json")["terms"]
        for facet, values in t.get("facets", {}).items()
        if facet in allowed
        for value in values
        if value not in allowed[facet]
    )
    assert bad == []


def test_vocabulary_loads_without_ontology() -> None:
    vocab = vocabulary.load_vocabulary(REGISTRY, None, ["Cu"])
    assert vocab.get("property:C44") is not None
    assert vocab.get("material:Cu") is not None


def test_policy_tiers_are_well_formed_after_resolution(tmp_path: Path) -> None:
    raw = load(REGISTRY / "policy.v1.json")
    refs: list[tuple[str, str]] = []

    def collect(node: Any) -> None:
        if isinstance(node, dict):
            if "from" in node and "pointer" in node:
                refs.append((str(node["from"]), str(node["pointer"])))
                return
            for value in node.values():
                collect(value)

    collect(raw)
    # Synthesize the referenced Rhizo files so the resolution itself is exercised offline.
    docs: dict[str, dict[str, Any]] = {}
    for rel, pointer in refs:
        node = docs.setdefault(rel, {})
        parts = pointer.strip("/").split("/")
        for part in parts[:-1]:
            node = node.setdefault(part, {})
        node[parts[-1]] = 1.5
    for rel, doc in docs.items():
        path = tmp_path / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(doc), encoding="utf-8")
    policy = assess.load_policy(REGISTRY, tmp_path)
    assert isinstance(policy["autonomy_limit_usd"], (int, float))
    for name, tier in policy["compute_tiers"].items():
        for key in ("usd_per_vcpu_hour", "usd_per_gpu_hour"):
            assert isinstance(tier[key], (int, float)), (name, key)
        assert tier["available"] in (True, False, None), name


# ---------------------------------------------------------------------------
# Real data
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_policy_resolves_against_rhizo() -> None:
    policy = assess.load_policy(REGISTRY, Path(RHIZO_ENV or ""))
    assert policy["autonomy_limit_usd"] > 0
    for tier in policy["compute_tiers"].values():
        assert tier["usd_per_vcpu_hour"] >= 0
        assert tier["usd_per_gpu_hour"] >= 0


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_registry_is_sound_against_the_real_ontology_and_sources() -> None:
    from tools.solvability.ontology import load_ontology
    from tools.solvability.sources import discover

    sources = discover(RHIZO_ENV, LEDGER_ENV)
    ontology = load_ontology(sources)

    def source_exists(ref: str) -> bool:
        root, _, rel = ref.partition(":") if ":" in ref.split("/")[0] else ("rhizo", "", ref)
        base = sources.root(root)
        return True if base is None else (base / rel).exists()

    parsed, _doc = assess.load_questions(REGISTRY)
    assert assess.validate_questions(parsed, ontology, source_exists) == []
