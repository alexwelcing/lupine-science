"""Tests for the binding, integrity, capability and chain questions.

These questions in ``data/solvability/questions.v1.json`` are the binding,
integrity and capability work that could unstick the program now, plus one
chain-level question per acceptance test that has no campaign yet (Z4-Z11).
The unit tests check that they parse, validate and use only the
canonical facet vocabulary, so a typo cannot silently turn a requirement
into an "unmet" verdict. The real-data tests run only when LUPINE_RHIZO_ROOT
names a lupine-rhizo checkout: they check that every cited source exists,
that bindings are ontology ids, and that every question assesses.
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

from tools.solvability import facets  # noqa: E402
from tools.solvability.assess import (  # noqa: E402
    QUESTIONS_SCHEMA,
    assess_question,
    load_policy,
    parse_question,
    validate_questions,
)
from tools.solvability.model import REMEDIATION_KINDS, VERDICTS  # noqa: E402

REGISTRY_DIR = ROOT / "data" / "solvability"
REGISTRY = REGISTRY_DIR / "questions.v1.json"
QUESTION_IDS = (
    "access-uma-model",
    "bind-cohesive-energy",
    "bind-halide-migration-barriers",
    "bind-metal-elastic-cij",
    "bind-schottky-pairs",
    "capability-apb-ni3al",
    "capability-finite-t-observables",
    "capability-si-gamma-phonon",
    "chain-z10-prospective-synthesis",
    "chain-z11-lattice-thermal-conductivity",
    "chain-z4-hea-sro-energy",
    "chain-z5-mof-adsorption",
    "chain-z6-perovskite-band-gaps",
    "chain-z7-fusion-multiscale-handoff",
    "chain-z8-electron-phonon",
    "chain-z9-correlated-exchange",
    "gate-covalent-intermetallic-thresholds",
    "ingest-round4-a0-rows",
    "integrate-glim-think-agenda",
    "mint-z1r5-abstention-bundle",
    "refresh-ontology-lock",
    "refs-b0-prime-unbound",
    "refs-ca-sr-stacking-fault",
    "refs-perovskite-bsite-vacancy",
    "repin-drifted-evidence-bundles",
)
RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")
LEDGER_ENV = os.environ.get("LUPINE_LEDGER_ROOT")
CHAIN_TESTS = [f"Z{i}" for i in range(4, 12)]


def _doc() -> dict[str, Any]:
    doc = json.loads(REGISTRY.read_text(encoding="utf-8"))
    return {**doc, "questions": [q for q in doc["questions"] if q["id"] in QUESTION_IDS]}


def _requirements() -> list[tuple[str, dict[str, Any]]]:
    return [(q["id"], r) for q in _doc()["questions"] for r in q["requirements"]]


def _listify(value: Any) -> list[str]:
    if value is None:
        return []
    return [str(v) for v in value] if isinstance(value, list) else [str(value)]


# ---------------------------------------------------------------------------
# Unit: structure and vocabulary
# ---------------------------------------------------------------------------


def test_questions_parse_and_validate() -> None:
    doc = _doc()
    assert doc["schema"] == QUESTIONS_SCHEMA
    questions = [parse_question(q) for q in doc["questions"]]
    assert len(questions) == len(QUESTION_IDS)
    assert validate_questions(questions, None) == []
    ids = [q.id for q in questions]
    assert ids == sorted(ids), "questions are not sorted by id"


def test_every_listed_question_is_registered_once() -> None:
    all_ids = [q["id"] for q in json.loads(REGISTRY.read_text(encoding="utf-8"))["questions"]]
    assert len(all_ids) == len(set(all_ids)), "duplicate question ids in the registry"
    assert sorted(set(QUESTION_IDS) - set(all_ids)) == []


def test_every_chain_test_without_a_campaign_has_one_chain_question() -> None:
    chain_questions = [q for q in _doc()["questions"] if q["kind"] == "chain"]
    covered = sorted(t for q in chain_questions for t in q["bindings"].get("acceptanceTests", []))
    assert covered == sorted(CHAIN_TESTS)
    for q in chain_questions:
        assert q["stage"] == "idea"
        assert "ledger:content/ontology/lupine-ontology.json" in q["sources"]
        required = {r["id"]: r for r in q["requirements"] if not r.get("optional")}
        assert {"manifest", "claim"} <= set(required), q["id"]
        test_id = q["bindings"]["acceptanceTests"][0].lower()
        other = "z1" if test_id != "z1" else "z2"
        # No campaign id exists yet, so both are placeholder patterns: the
        # manifest follows Rhizo campaign naming (discovery.round-N.zN-<slug>.vN,
        # not the ClaimContract pattern), the claim follows discovery.zN.<slug>.
        manifest, claim = required["manifest"], required["claim"]
        assert manifest["kind"] == "artifact" and manifest["path"] == "registry/campaigns.v1.json", manifest
        regex = re.compile(manifest["must_contain"])
        assert regex.search(f'"campaign_id": "discovery.round-9.{test_id}-probe.v1"'), manifest
        assert not regex.search(f'"campaign_id": "discovery.round-9.{other}-probe.v1"'), manifest
        assert not regex.search(f'"campaign_id": "discovery.round-9.{test_id}0-probe.v1"'), manifest
        assert claim["kind"] == "artifact" and claim["glob"] == "registry/claims/*.json", claim
        regex = re.compile(claim["must_contain"])
        assert regex.search(f'"claim_id": "discovery.{test_id}.probe.v1"'), claim
        assert not regex.search(f'"claim_id": "discovery.{other}.probe.v1"'), claim
        assert "Placeholder" in manifest["remediation"].get("note", ""), manifest


def test_properties_classes_models_and_methods_are_canonical() -> None:
    for qid, req in _requirements():
        where = f"{qid}/{req['id']}"
        for prop in _listify(req.get("property")):
            assert facets.canonical_property(prop) == prop, f"{where}: {prop!r} is not a canonical property id"
        for cls in _listify(req.get("class")):
            assert cls in facets.CLASSES, f"{where}: unknown class {cls!r}"
        for model in _listify(req.get("models")) + _listify(req.get("model")):
            assert facets.canonical_model(model) == model, f"{where}: {model!r} is not a canonical model id"
        for method in _listify(req.get("methods")):
            assert facets.reference_method_certified(method), f"{where}: method {method!r} never certifies"


def test_gate_and_capability_ids_are_canonical() -> None:
    for qid, req in _requirements():
        if req["kind"] == "capability":
            cap = req["capability"]
            assert cap in facets.CAPABILITIES, f"{qid}/{req['id']}: unknown capability {cap!r}"
        if req["kind"] == "gate":
            assert req["need"] in ("thresholds", "license")
            assert facets.canonical_property(req["property"]) == req["property"]
            for cls in _listify(req.get("class")):
                assert cls in facets.CLASSES, f"{qid}/{req['id']}: unknown class {cls!r}"


def test_compute_tiers_and_remediations_are_known() -> None:
    policy = json.loads((REGISTRY_DIR / "policy.v1.json").read_text(encoding="utf-8"))
    tiers = set(policy["compute_tiers"])
    for qid, req in _requirements():
        if req["kind"] == "compute":
            if req.get("hours_unknown"):
                # No source records the hours; a tier may also be unknown.
                assert not (req.get("gpu_hours") or req.get("vcpu_hours")), f"{qid}/{req['id']}"
                assert req.get("tier") is None or req["tier"] in tiers, f"{qid}/{req['id']}"
            else:
                assert req["tier"] in tiers, f"{qid}/{req['id']}: unknown tier {req['tier']!r}"
                assert float(req.get("gpu_hours", 0) or 0) + float(req.get("vcpu_hours", 0) or 0) > 0
        rem = req.get("remediation")
        if rem:
            assert rem["kind"] in REMEDIATION_KINDS, f"{qid}/{req['id']}: unknown remediation kind"


def test_artifact_patterns_compile_and_paths_are_relative() -> None:
    for qid, req in _requirements():
        if req["kind"] != "artifact":
            continue
        for key in ("must_contain", "must_not_contain"):
            if key in req:
                re.compile(req[key], re.MULTILINE)
        globs = req.get("glob")
        for target in [str(req["path"])] if "path" in req else (globs if isinstance(globs, list) else [str(globs)]):
            assert not target.startswith("/") and ".." not in Path(target).parts, f"{qid}/{req['id']}: {target}"
        assert req.get("root", "rhizo") in ("rhizo", "ledger", "lupine"), f"{qid}/{req['id']}"


def test_no_absolute_paths_or_hosts_in_text() -> None:
    text = json.dumps(_doc(), ensure_ascii=False)
    assert not re.search(r"(/home/|/Users/|[A-Z]:\\\\|/tmp/|https?://)", text)


# ---------------------------------------------------------------------------
# Real data (skipped unless LUPINE_RHIZO_ROOT is set)
# ---------------------------------------------------------------------------


@pytest.fixture(scope="module")
def real_sources():
    from tools.solvability.sources import discover

    return discover(rhizo=RHIZO_ENV, ledger=LEDGER_ENV)


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_every_cited_source_exists(real_sources) -> None:
    missing = []
    for q in _doc()["questions"]:
        for ref in q["sources"]:
            root, _, rel = ref.partition(":") if ":" in ref.split("/")[0] else ("rhizo", "", ref)
            base = real_sources.root(root)
            if base is None:
                continue  # an absent optional root is unverified, not missing
            if not (base / rel).exists():
                missing.append(f"{q['id']}: {ref}")
    assert missing == []


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_bindings_are_ontology_ids(real_sources) -> None:
    from tools.solvability.ontology import load_ontology

    ontology = load_ontology(real_sources)
    questions = [parse_question(q) for q in _doc()["questions"]]
    assert validate_questions(questions, ontology) == []


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_every_question_assesses(real_sources) -> None:
    from tools.solvability.catalog import build_catalog
    from tools.solvability.resolve import Context

    ctx = Context(
        catalog=build_catalog(real_sources),
        sources=real_sources,
        policy=load_policy(REGISTRY_DIR, real_sources.rhizo),
    )
    for raw in _doc()["questions"]:
        assessment = assess_question(parse_question(raw), ctx)
        assert assessment.verdict in VERDICTS
        details = " ".join(r.detail for r in assessment.results)
        assert "unknown property" not in details, raw["id"]
        assert "unknown requirement kind" not in details, raw["id"]
