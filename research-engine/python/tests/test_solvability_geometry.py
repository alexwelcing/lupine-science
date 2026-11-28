"""Tests for the error-geometry / elastic / forces / formal questions.

These entries of ``data/solvability/questions.v1.json`` are the hyper-ribbon,
elastic-correction, force-refusal and Lean questions. Unit tests check that
they parse and validate, follows the
authoring rules (titles, question form, ledger statuses, repo-relative
paths) and that its requirement shapes resolve as intended against a
synthetic tree: a fail-closed record flips only when its blocking sentence
is gone, and a requirement on the separate ``lupine`` repository is
``unverified`` until that root is supplied. The real-data test runs only when
LUPINE_RHIZO_ROOT names a lupine-rhizo checkout.
"""

from __future__ import annotations

import hashlib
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

from tools.solvability.assess import (  # noqa: E402
    QUESTIONS_SCHEMA,
    assess_question,
    parse_question,
    validate_questions,
)
from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.model import MET, UNCERTIFIED, UNMET, UNVERIFIED, VERDICTS, Question  # noqa: E402
from tools.solvability.resolve import Context, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

REGISTRY = ROOT / "data" / "solvability" / "questions.v1.json"
QUESTION_IDS = (
    "anchor-interval-brackets-ranking",
    "au-escape-specificity-mechanism",
    "born-screened-mlip-transfer-recount",
    "corpus-consistency-20-study",
    "cross-mlip-ensemble-gain",
    "cross-mlip-v7-timestamped-rerun",
    "deeper-early-exit-speedup",
    "elastic-blind-correction-16metal",
    "envfield-generalization",
    "fe-magnetic-failure-mode",
    "hyper-ribbon-independent-observables",
    "joint-cij-a0-ribbon-source-contract",
    "layerwise-distance-force-refusal",
    "live-ledger-352-recovery",
    "meam-bounded-pr",
    "pl-r2-h3-allelectron-anchor",
    "projected-ribbon-replay-v4.1",
    "rocksalt-ionic-anchor-statics",
    "roster-dedup-qet-tensornet",
    "weak-form-lipschitz-reach",
    "ymatrix-class-resolved-operators",
)
RHIZO_ENV = os.environ.get("LUPINE_RHIZO_ROOT")
LEDGER_ENV = os.environ.get("LUPINE_LEDGER_ROOT")
LEDGER_STATUSES = ("Supported", "Open", "Failed", "Abstained", "Refuted by us", "Self-corrected", "Withdrawn")
MINIMAL_POLICY: dict[str, Any] = {"autonomy_limit_usd": 0, "compute_tiers": {}}


def _doc() -> dict[str, Any]:
    doc = json.loads(REGISTRY.read_text(encoding="utf-8"))
    return {**doc, "questions": [q for q in doc["questions"] if q["id"] in QUESTION_IDS]}


def _questions() -> list[Question]:
    return [parse_question(q) for q in _doc()["questions"]]


def _question(qid: str) -> Question:
    for q in _questions():
        if q.id == qid:
            return q
    raise AssertionError(f"question {qid} not in the registry")


def _strings(value: Any) -> list[str]:
    if isinstance(value, str):
        return [value]
    if isinstance(value, dict):
        return [s for v in value.values() for s in _strings(v)]
    if isinstance(value, list):
        return [s for v in value for s in _strings(v)]
    return []


def _ctx(rhizo: Path, extras: dict[str, Path] | None = None) -> Context:
    sources = SourceSet(rhizo=rhizo, extras=extras or {})
    return Context(catalog=Catalog([]), sources=sources, policy=MINIMAL_POLICY)


# ---------------------------------------------------------------------------
# Question shape and authoring rules
# ---------------------------------------------------------------------------


def test_questions_parse_and_validate() -> None:
    doc = _doc()
    assert doc["schema"] == QUESTIONS_SCHEMA
    questions = _questions()
    assert len(questions) == 21
    assert validate_questions(questions, None) == []


def test_ids_are_sorted_and_unique() -> None:
    ids = [q["id"] for q in _doc()["questions"]]
    assert ids == sorted(ids)
    assert len(ids) == len(set(ids))


def test_titles_questions_and_ledger_statuses() -> None:
    for q in _doc()["questions"]:
        assert len(q["title"]) < 80, q["id"]
        assert q["question"].endswith("?"), q["id"]
        assert q["sources"], q["id"]
        status = q.get("ledger_status")
        if status is not None:
            assert status.startswith(LEDGER_STATUSES), q["id"]


def test_requirement_ids_unique_and_why_present() -> None:
    for q in _questions():
        ids = [r.id for r in q.requirements]
        assert len(ids) == len(set(ids)), q.id
        assert all(r.why for r in q.requirements), q.id


def test_no_absolute_paths_or_urls() -> None:
    bad = re.compile(r"(^|[\s'\"(])(/home/|/tmp/|/root/|/Users/|[A-Za-z]:\\)|https?://")
    for text in _strings(_doc()):
        assert not bad.search(text), text[:120]


def test_placeholder_patterns_are_declared() -> None:
    """Every glob requirement that no source names must say so in its remediation note."""
    for q in _questions():
        for r in q.requirements:
            rem = r.remediation
            if r.kind == "artifact" and "glob" in r.spec and rem is not None and rem.kind != "data_sourcing":
                assert "Placeholder pattern" in rem.note, f"{q.id}/{r.id}"


# ---------------------------------------------------------------------------
# Requirement semantics on a synthetic tree
# ---------------------------------------------------------------------------


def test_recovered_snapshot_needs_a_matching_sidecar(tmp_path: Path) -> None:
    """The omission record is a dated decision and is never re-read; the
    recovered snapshot itself, hash-bound by its sidecar, is the precondition."""
    q = _question("live-ledger-352-recovery")
    assert not any("omission" in r.id for r in q.requirements)
    req = next(r for r in q.requirements if r.id == "snapshot")
    assert resolve(req, _ctx(tmp_path)).status == UNMET
    snap = tmp_path / "data" / "candidates" / "tms2027" / "live_ledger_352_rows.json"
    snap.parent.mkdir(parents=True)
    snap.write_text("[]\n", encoding="utf-8")
    assert resolve(req, _ctx(tmp_path)).status == UNCERTIFIED
    digest = hashlib.sha256(snap.read_bytes()).hexdigest()
    snap.with_name(snap.name + ".sha256").write_text(f"{digest}  {snap.name}\n", encoding="utf-8")
    assert resolve(req, _ctx(tmp_path)).status == MET


def test_lupine_root_is_unverified_until_supplied(tmp_path: Path) -> None:
    req = next(r for r in _question("pl-r2-h3-allelectron-anchor").requirements if r.id == "anchor-spec")
    assert resolve(req, _ctx(tmp_path)).status == UNVERIFIED
    lupine = tmp_path / "lupine"
    spec = lupine / "replication" / "error-geometry" / "prereg_r2b_dft_anchor_spec.md"
    spec.parent.mkdir(parents=True)
    spec.write_text("# spec\n", encoding="utf-8")
    assert resolve(req, _ctx(tmp_path, {"lupine": lupine})).status == MET


def test_empty_tree_never_yields_answerable(tmp_path: Path) -> None:
    """With no files and no catalog, no question in this set can be answerable now."""
    ctx = _ctx(tmp_path)
    for q in _questions():
        verdict = assess_question(q, ctx).verdict
        assert verdict in VERDICTS
        assert verdict != "answerable_now", q.id


def test_blind_correction_needs_a_rhizo_prereg_then_lupine_inputs(tmp_path: Path) -> None:
    """The 16-metal no-target correction needs a Rhizo preregistration (the
    Y-matrix process note reserves thresholds for our own correction
    operator); every other input lives in the lupine repository."""
    q = _question("elastic-blind-correction-16metal")
    required = [r for r in q.requirements if not r.optional]
    rhizo = [r for r in required if r.spec.get("root", "rhizo") == "rhizo"]
    assert [r.id for r in rhizo] == ["no-target-prereg"]
    assert all(r.spec.get("root") == "lupine" for r in required if r not in rhizo)
    assert assess_question(q, _ctx(tmp_path)).verdict == "blocked"
    plan = tmp_path / "docs" / "plans" / "y-matrix-no-target-preregistration.md"
    plan.parent.mkdir(parents=True)
    plan.write_text("# No-target estimator preregistration\n", encoding="utf-8")
    assert assess_question(q, _ctx(tmp_path)).verdict == "unverified"


# ---------------------------------------------------------------------------
# Real data
# ---------------------------------------------------------------------------


@pytest.mark.skipif(not RHIZO_ENV, reason="LUPINE_RHIZO_ROOT not set")
def test_real_sources_exist_and_assessments_are_well_formed() -> None:
    from tools.solvability.engine import Engine
    from tools.solvability.sources import discover

    sources = discover(RHIZO_ENV, LEDGER_ENV, [], None)

    def exists(ref: str) -> bool:
        root, _, rel = ref.partition(":") if ":" in ref.split("/")[0] else ("rhizo", "", ref)
        base = sources.root(root)
        return True if base is None else (base / rel).exists()

    questions = _questions()
    engine = Engine(sources)
    assert validate_questions(questions, engine.ontology, exists) == []
    ctx = Context(catalog=engine.catalog, sources=sources, policy=engine.policy)
    tag = re.compile(r"^(INCOMPLETE|UNCERTIFIED|APPROVAL|UNVERIFIED): [a-z0-9.-]+ \| .+")
    for q in questions:
        assessment = assess_question(q, ctx, engine.ontology)
        assert assessment.verdict in VERDICTS, q.id
        assert all(tag.match(b) for b in assessment.blockers), q.id
        assert 0.0 <= assessment.coverage <= 1.0
