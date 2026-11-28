"""Tests for tools/solvability/resolve.py.

Every requirement kind is resolved against a Catalog built directly from
Resource objects and a SourceSet whose roots live under tmp_path. The tests
pin the fail-closed rules: uncertified resources never satisfy a
requirement, a root that was not supplied gives ``unverified`` (never
``unmet``), and owner decisions or spend above the autonomy limit give
``needs_approval``.
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
from typing import Any

import pytest

pytestmark = pytest.mark.unit

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))

from tools.solvability.catalog import Catalog  # noqa: E402
from tools.solvability.lineage import content_hash  # noqa: E402
from tools.solvability.model import (  # noqa: E402
    MET,
    NEEDS_APPROVAL,
    UNCERTIFIED,
    UNMET,
    UNVERIFIED,
    Remediation,
    Requirement,
    RequirementResult,
    Resource,
)
from tools.solvability.resolve import RESOLVERS, Context, compute_cost, resolve  # noqa: E402
from tools.solvability.sources import SourceSet  # noqa: E402

POLICY: dict[str, Any] = {
    "autonomy_limit_usd": 10.0,
    "compute_tiers": {
        "none": {"available": True, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "files on disk"},
        "local_cpu": {
            "available": True,
            "usd_per_vcpu_hour": 0,
            "usd_per_gpu_hour": 0,
            "max_memory_gb": 15,
            "basis": "dev box",
        },
        "cloud_gpu": {
            "available": True,
            "usd_per_vcpu_hour": 0.05,
            "usd_per_gpu_hour": 0.8,
            "max_memory_gb": 24,
            "basis": "synthetic GPU tier",
        },
        "large_memory": {
            "available": None,
            "usd_per_vcpu_hour": 0.05,
            "usd_per_gpu_hour": 0,
            "basis": "not checkable",
        },
        "hpc": {"available": False, "usd_per_vcpu_hour": 0, "usd_per_gpu_hour": 0, "basis": "never built"},
    },
}


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------


def write(root: Path, rel: str, text: str) -> Path:
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def write_json(root: Path, rel: str, doc: Any) -> Path:
    return write(root, rel, json.dumps(doc, indent=2, sort_keys=True) + "\n")


def pin(path: Path, rel: str, *, prefix: str = "", tamper: bool = False) -> Path:
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if tamper:
        digest = "0" * 64
    sidecar = path.with_name(path.name + ".sha256")
    sidecar.write_text(f"{prefix}{digest}  {rel}\n", encoding="utf-8")
    return sidecar


@pytest.fixture()
def roots(tmp_path: Path) -> SourceSet:
    rhizo = tmp_path / "rhizo"
    rhizo.mkdir()
    extra = tmp_path / "lupine"
    extra.mkdir()
    return SourceSet(rhizo=rhizo, ledger=None, extras={"lupine": extra}, registry_dir=tmp_path / "registry")


def ctx_for(
    sources: SourceSet, resources: list[Resource] | None = None, policy: dict[str, Any] | None = None
) -> Context:
    return Context(catalog=Catalog(resources or []), sources=sources, policy=policy or POLICY)


def req(kind: str, rid: str = "r", remediation: Remediation | None = None, **spec: Any) -> Requirement:
    return Requirement(id=rid, kind=kind, spec=spec, why="test", remediation=remediation)


def ref(
    material: str,
    prop: str = "C44",
    *,
    certified: bool = True,
    cls: str = "metals-fcc",
    method: str = "experiment",
    certification: str = "",
) -> Resource:
    return Resource(
        id=f"reference:test:{prop}/{material}/{method}",
        kind="reference",
        path=f"data/references/{prop}.json",
        facets={"property": prop, "material": material, "class": cls, "method": method},
        certified=certified,
        certification=certification or ("cited" if certified else "no citation"),
    )


def pred(
    material: str,
    model: str,
    prop: str = "C44",
    *,
    kind: str = "prediction",
    certified: bool = True,
    cls: str = "metals-fcc",
) -> Resource:
    return Resource(
        id=f"{kind}:test:{prop}/{material}/{model}",
        kind=kind,
        path=f"data/{kind}/{model}.json",
        facets={"property": prop, "material": material, "class": cls, "model": model},
        certified=certified,
        certification="recorded" if certified else "mock backend",
    )


# ---------------------------------------------------------------------------
# Dispatch
# ---------------------------------------------------------------------------


def test_every_requirement_kind_has_a_resolver() -> None:
    from tools.solvability.model import REQUIREMENT_KINDS

    assert set(RESOLVERS) == set(REQUIREMENT_KINDS)


def test_unknown_kind_is_unmet(roots: SourceSet) -> None:
    result = resolve(req("telepathy"), ctx_for(roots))
    assert result.status == UNMET
    assert "unknown requirement kind 'telepathy'" in result.detail


def test_author_remediation_overrides_default_and_is_dropped_when_met(roots: SourceSet) -> None:
    custom = Remediation(action="Ask the archivist.", kind="provenance_recovery", effort="XL")
    missing = resolve(req("artifact", path="nope.json", remediation=custom), ctx_for(roots))
    assert missing.status == UNMET
    assert missing.remediation is custom
    write(roots.rhizo, "yes.json", "{}")
    present = resolve(req("artifact", path="yes.json", remediation=custom), ctx_for(roots))
    assert present.status == MET
    assert present.remediation is None
    assert "remediation" not in present.to_dict()


# ---------------------------------------------------------------------------
# artifact
# ---------------------------------------------------------------------------


def test_artifact_present(roots: SourceSet) -> None:
    write(roots.rhizo, "data/candidates/panel.json", "[]")
    result = resolve(req("artifact", path="data/candidates/panel.json"), ctx_for(roots))
    assert result.status == MET
    assert result.detail == "data/candidates/panel.json present"
    assert result.evidence == ["data/candidates/panel.json"]


def test_artifact_missing(roots: SourceSet) -> None:
    result = resolve(req("artifact", path="data/candidates/missing.json"), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail == "missing data/candidates/missing.json"
    assert result.remediation is not None
    assert result.remediation.kind == "authoring"


def test_artifact_missing_in_extra_root_is_prefixed(roots: SourceSet) -> None:
    result = resolve(req("artifact", path="paper2/x.md", root="lupine"), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail == "missing lupine:paper2/x.md"


def test_artifact_in_extra_root_display_path(roots: SourceSet) -> None:
    write(roots.extras["lupine"], "paper2/x.md", "hello\n")
    result = resolve(req("artifact", path="paper2/x.md", root="lupine"), ctx_for(roots))
    assert result.status == MET
    assert result.evidence == ["lupine:paper2/x.md"]


def test_artifact_unverified_root(roots: SourceSet) -> None:
    result = resolve(req("artifact", path="any.json", root="gcs"), ctx_for(roots))
    assert result.status == UNVERIFIED
    assert "needs the 'gcs' root" in result.detail
    assert result.remediation is not None
    assert result.remediation.kind == "provenance_recovery"


def test_artifact_without_rhizo_root_is_unverified(tmp_path: Path) -> None:
    sources = SourceSet(rhizo=None, registry_dir=tmp_path)
    result = resolve(req("artifact", path="any.json"), ctx_for(sources))
    assert result.status == UNVERIFIED
    assert "'rhizo'" in result.detail


def test_artifact_directory_lists_its_files(roots: SourceSet) -> None:
    write(roots.rhizo, "lean-spec/A.lean", "theorem a : True := trivial\n")
    write(roots.rhizo, "lean-spec/sub/B.lean", "theorem b : True := trivial\n")
    result = resolve(req("artifact", path="lean-spec"), ctx_for(roots))
    assert result.status == MET
    assert result.evidence == ["lean-spec/A.lean", "lean-spec/sub/B.lean"]


def test_artifact_glob_min_matches(roots: SourceSet) -> None:
    write(roots.rhizo, "data/runs/a.json", "{}")
    write(roots.rhizo, "data/runs/b.json", "{}")
    write(roots.rhizo, "data/runs/c.txt", "")
    ok = resolve(req("artifact", glob="data/runs/*.json", min_matches=2), ctx_for(roots))
    assert ok.status == MET
    assert ok.detail == "data/runs/*.json present"
    assert ok.evidence == ["data/runs/a.json", "data/runs/b.json"]
    short = resolve(req("artifact", glob="data/runs/*.json", min_matches=3), ctx_for(roots))
    assert short.status == UNMET
    assert short.detail == "2 file(s) match data/runs/*.json; needs at least 3"
    none = resolve(req("artifact", glob="data/none/*.json"), ctx_for(roots))
    assert none.status == UNMET
    assert none.detail.startswith("0 file(s) match")


def test_artifact_sidecar_match(roots: SourceSet) -> None:
    rel = "data/candidates/z2.lock.json"
    path = write_json(roots.rhizo, rel, {"panel": ["CrI3"]})
    pin(path, rel)
    result = resolve(req("artifact", path=rel, sidecar=True), ctx_for(roots))
    assert result.status == MET
    assert result.detail == f"{rel} present; sha256 sidecar matches"


def test_artifact_sidecar_with_sha256_prefix_matches(roots: SourceSet) -> None:
    rel = "data/candidates/z3.lock.json"
    path = write_json(roots.rhizo, rel, {"panel": ["Fe"]})
    pin(path, rel, prefix="sha256:")
    assert resolve(req("artifact", path=rel, sidecar=True), ctx_for(roots)).status == MET


def test_artifact_sidecar_mismatch_is_uncertified(roots: SourceSet) -> None:
    rel = "data/candidates/z1.lock.json"
    path = write_json(roots.rhizo, rel, {"paths": [1, 2]})
    pin(path, rel, tamper=True)
    result = resolve(req("artifact", path=rel, sidecar=True), ctx_for(roots))
    assert result.status == UNCERTIFIED
    assert f"{rel} (mismatch)" in result.detail
    assert result.remediation is not None
    assert result.remediation.kind == "certification"


def test_artifact_sidecar_absent_is_uncertified(roots: SourceSet) -> None:
    rel = "data/candidates/unpinned.json"
    write_json(roots.rhizo, rel, {})
    result = resolve(req("artifact", path=rel, sidecar=True), ctx_for(roots))
    assert result.status == UNCERTIFIED
    assert f"{rel} (absent)" in result.detail


def test_artifact_sidecar_empty_is_unreadable(roots: SourceSet) -> None:
    rel = "data/candidates/empty-pin.json"
    path = write_json(roots.rhizo, rel, {})
    path.with_name(path.name + ".sha256").write_text("\n", encoding="utf-8")
    result = resolve(req("artifact", path=rel, sidecar=True), ctx_for(roots))
    assert result.status == UNCERTIFIED
    assert "(unreadable)" in result.detail


def test_artifact_count_at_pointer(roots: SourceSet) -> None:
    rel = "data/candidates/z1.json"
    write_json(roots.rhizo, rel, {"paths": [{"id": i} for i in range(30)]})
    ok = resolve(req("artifact", path=rel, count={"pointer": "/paths", "min": 30}), ctx_for(roots))
    assert ok.status == MET
    short = resolve(req("artifact", path=rel, count={"pointer": "/paths", "min": 31}), ctx_for(roots))
    assert short.status == UNMET
    assert short.detail == f"{rel} has 30 item(s) at /paths; needs at least 31"
    assert short.remediation is not None
    assert short.remediation.kind == "data_sourcing"


def test_artifact_count_whole_document_and_jsonl(roots: SourceSet) -> None:
    write_json(roots.rhizo, "data/list.json", [1, 2, 3])
    write(roots.rhizo, "data/rows.jsonl", '{"a": 1}\n\n{"a": 2}\n')
    assert resolve(req("artifact", path="data/list.json", count={"min": 3}), ctx_for(roots)).status == MET
    rows = resolve(req("artifact", path="data/rows.jsonl", count={"min": 3}), ctx_for(roots))
    assert rows.status == UNMET
    assert "has 2 item(s)" in rows.detail


def test_artifact_count_bad_pointer_is_unmet(roots: SourceSet) -> None:
    rel = "data/candidates/z1.json"
    write_json(roots.rhizo, rel, {"paths": []})
    result = resolve(req("artifact", path=rel, count={"pointer": "/rows", "min": 1}), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail.startswith(f"cannot count /rows in {rel}")


def test_artifact_count_invalid_json_is_unmet(roots: SourceSet) -> None:
    write(roots.rhizo, "data/broken.json", "{not json")
    result = resolve(req("artifact", path="data/broken.json", count={"min": 1}), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail.startswith("cannot count")


def test_artifact_must_contain(roots: SourceSet) -> None:
    rel = "data/candidates/deferred.json"
    write(roots.rhizo, rel, '{"status": "waiting"}\n')
    hit = resolve(req("artifact", path=rel, must_contain='"status": "waiting"'), ctx_for(roots))
    assert hit.status == MET
    miss = resolve(req("artifact", path=rel, must_contain='"status": "done"'), ctx_for(roots))
    assert miss.status == UNMET
    assert miss.detail == f'{rel} does not contain /"status": "done"/'


def test_artifact_must_not_contain(roots: SourceSet) -> None:
    rel = "docs/plan.md"
    write(roots.rhizo, rel, "# Plan\n\nTODO: owner sign-off\n")
    still = resolve(req("artifact", path=rel, must_not_contain="^TODO"), ctx_for(roots))
    assert still.status == UNMET
    assert still.detail == f"{rel} still contains /^TODO/"
    clean = resolve(req("artifact", path=rel, must_not_contain="^DONE"), ctx_for(roots))
    assert clean.status == MET


def test_artifact_must_contain_over_glob_needs_one_hit(roots: SourceSet) -> None:
    write(roots.rhizo, "docs/a.md", "nothing\n")
    write(roots.rhizo, "docs/b.md", "theorem landed\n")
    result = resolve(req("artifact", glob="docs/*.md", must_contain="landed"), ctx_for(roots))
    assert result.status == MET


def test_artifact_count_on_empty_match_is_unmet_not_a_crash(roots: SourceSet) -> None:
    (roots.rhizo / "data" / "empty").mkdir(parents=True)
    result = resolve(
        req("artifact", glob="data/empty/*.json", min_matches=0, count={"min": 1}), ctx_for(roots)
    )
    assert result.status == UNMET


def test_artifact_sidecar_on_pinned_directory_is_met(roots: SourceSet) -> None:
    for name in ("a.json", "b.json"):
        rel = f"data/locked/{name}"
        pin(write_json(roots.rhizo, rel, {"name": name}), rel)
    result = resolve(req("artifact", path="data/locked", sidecar=True), ctx_for(roots))
    assert result.status == MET


# ---------------------------------------------------------------------------
# reference / prediction / bound
# ---------------------------------------------------------------------------


def test_reference_met_for_named_materials(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu"), ref("Ag")])
    result = resolve(req("reference", property="C44", materials=["Cu", "Ag"]), ctx)
    assert result.status == MET
    assert result.detail == "C44: 2 material(s) covered"
    assert result.evidence == ["data/references/C44.json"]


def test_reference_property_alias_is_canonicalised(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu")])
    result = resolve(req("reference", property="elastic_constant_C44", materials=["Cu"]), ctx)
    assert result.status == MET


def test_reference_unknown_property_is_unmet(roots: SourceSet) -> None:
    result = resolve(req("reference", property="zorbitude", materials=["Cu"]), ctx_for(roots, [ref("Cu")]))
    assert result.status == UNMET
    assert result.detail == "unknown property 'zorbitude' (not in the facet vocabulary)"


def test_reference_uncertified_does_not_satisfy(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu"), ref("Ag", certified=False, certification="no citation")])
    result = resolve(req("reference", property="C44", materials=["Cu", "Ag"]), ctx)
    assert result.status == UNCERTIFIED
    assert "2 material(s) of Cu, Ag found but not certified (no citation)" in result.detail
    # Ag is present but uncertified: it is reported as such, not as missing.
    assert result.detail.endswith("; uncertified only: Ag")
    assert result.remediation is not None
    assert result.remediation.kind == "certification"


def test_reference_unmet_names_missing_materials(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu")])
    result = resolve(req("reference", property="C44", materials=["Cu", "Ag", "Au"]), ctx)
    assert result.status == UNMET
    assert result.detail == "C44: 1 certified material(s) of Cu, Ag, Au; needs 3; missing Ag, Au"
    assert result.remediation is not None
    assert result.remediation.kind == "data_sourcing"


def test_reference_min_materials_override(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu")])
    result = resolve(req("reference", property="C44", materials=["Cu", "Ag"], min_materials=1), ctx)
    assert result.status == MET


def test_reference_class_scope(roots: SourceSet) -> None:
    resources = [ref("CsPbBr3", cls="perovskites"), ref("CsPbCl3", cls="perovskites"), ref("Cu")]
    ctx = ctx_for(roots, resources)
    ok = resolve(req("reference", property="C44", **{"class": "perovskites"}, min_materials=2), ctx)
    assert ok.status == MET
    short = resolve(req("reference", property="C44", **{"class": "perovskites"}, min_materials=3), ctx)
    assert short.status == UNMET
    assert short.detail == "C44: 2 certified material(s) in perovskites; needs 3"


def test_reference_methods_filter(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [ref("Cu", method="other")])
    result = resolve(req("reference", property="C44", materials=["Cu"], methods=["experiment"]), ctx)
    assert result.status == UNMET


def test_reference_multiple_properties_fold(roots: SourceSet) -> None:
    resources = [ref("Cu", "C11"), ref("Cu", "C44", certified=False)]
    ctx = ctx_for(roots, resources)
    mixed = resolve(req("reference", property=["C11", "C44"], materials=["Cu"]), ctx)
    assert mixed.status == UNCERTIFIED
    assert mixed.detail.startswith("C11: 1 material(s) covered; C44:")
    missing = resolve(req("reference", property=["C11", "C12"], materials=["Cu"]), ctx)
    assert missing.status == UNMET


def test_prediction_min_models(roots: SourceSet) -> None:
    resources = [pred("Cu", "chgnet"), pred("Cu", "mace-mp-small"), pred("Ag", "chgnet")]
    ctx = ctx_for(roots, resources)
    both = resolve(
        req("prediction", property="C44", materials=["Cu"], models=["CHGNet", "mace_mp_small"]), ctx
    )
    assert both.status == MET
    short = resolve(
        req("prediction", property="C44", materials=["Cu", "Ag"], models=["chgnet", "mace-mp-small"]), ctx
    )
    assert short.status == UNMET
    assert short.detail == "C44: 1 certified material(s) of Cu, Ag with >= 2 model(s); needs 2; missing Ag"
    assert short.remediation is not None
    assert short.remediation.kind == "compute"
    relaxed = resolve(
        req(
            "prediction",
            property="C44",
            materials=["Cu", "Ag"],
            models=["chgnet", "mace-mp-small"],
            min_models=1,
        ),
        ctx,
    )
    assert relaxed.status == MET


def test_prediction_min_materials_with_class(roots: SourceSet) -> None:
    resources = [pred("Cu", "chgnet"), pred("Ag", "chgnet"), pred("Au", "chgnet", certified=False)]
    ctx = ctx_for(roots, resources)
    two = resolve(
        req("prediction", property="C44", **{"class": "metals-fcc"}, models=["chgnet"], min_materials=2), ctx
    )
    assert two.status == MET
    three = resolve(
        req("prediction", property="C44", **{"class": "metals-fcc"}, models=["chgnet"], min_materials=3), ctx
    )
    assert three.status == UNCERTIFIED


def test_prediction_from_other_model_does_not_count(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [pred("Cu", "orb-v3")])
    result = resolve(req("prediction", property="C44", materials=["Cu"], models=["chgnet"]), ctx)
    assert result.status == UNMET


def test_bound_met_uncertified_unmet(roots: SourceSet) -> None:
    resources = [
        pred("Cu", "chgnet", kind="bound"),
        pred("Ag", "chgnet", kind="bound", certified=False),
    ]
    ctx = ctx_for(roots, resources)
    assert resolve(req("bound", property="C44", materials=["Cu"], models=["chgnet"]), ctx).status == MET
    unc = resolve(req("bound", property="C44", materials=["Ag"], models=["chgnet"]), ctx)
    assert unc.status == UNCERTIFIED
    unmet = resolve(req("bound", property="C44", materials=["Au"], models=["chgnet"]), ctx)
    assert unmet.status == UNMET
    assert unmet.remediation is not None
    assert unmet.remediation.kind == "ingestion"


# ---------------------------------------------------------------------------
# capability
# ---------------------------------------------------------------------------


def capability(
    cap: str,
    *,
    certified: bool = True,
    structures: list[str] | None = None,
    note: str = "",
    certification: str = "",
) -> Resource:
    facets: dict[str, Any] = {"capability": cap, "properties": ["C11", "C12", "C44"]}
    if structures is not None:
        facets["structures"] = structures
    return Resource(
        id=f"capability:test:{cap}",
        kind="capability",
        path="python/lupine_distill/statics/elastic.py",
        facets=facets,
        certified=certified,
        certification=certification or ("tested" if certified else "mock fallback only"),
        note=note,
    )


def test_capability_met_with_note(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [capability("calc.elastic.cubic", note="cubic only")])
    result = resolve(req("capability", capability="calc.elastic.cubic"), ctx)
    assert result.status == MET
    assert result.detail == "calc.elastic.cubic available (cubic only)"
    assert result.evidence == ["python/lupine_distill/statics/elastic.py"]


def test_capability_structure_filter(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [capability("calc.elastic.cubic", structures=["fcc", "bcc"])])
    fcc = resolve(req("capability", capability="calc.elastic.cubic", structure="fcc"), ctx)
    assert fcc.status == MET
    assert fcc.detail == "calc.elastic.cubic for fcc available"
    hcp = resolve(req("capability", capability="calc.elastic.cubic", structure="hcp"), ctx)
    assert hcp.status == UNMET
    assert hcp.detail == "no calculator or compute lane provides calc.elastic.cubic for hcp"


def test_capability_without_structures_facet_covers_any_structure(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [capability("calc.eos")])
    assert resolve(req("capability", capability="calc.eos", structure="rocksalt"), ctx).status == MET


def test_capability_uncertified(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [capability("calc.phonon", certified=False, certification="mock backend only")])
    result = resolve(req("capability", capability="calc.phonon"), ctx)
    assert result.status == UNCERTIFIED
    assert result.detail == "calc.phonon exists but is not usable as evidence (mock backend only)"
    assert result.remediation is not None
    assert result.remediation.kind == "authoring"


def test_capability_absent(roots: SourceSet) -> None:
    result = resolve(req("capability", capability="calc.band_gap"), ctx_for(roots))
    assert result.status == UNMET
    assert result.remediation is not None
    assert (result.remediation.kind, result.remediation.effort) == ("authoring", "L")


# ---------------------------------------------------------------------------
# model
# ---------------------------------------------------------------------------


def model(
    mid: str, *, certified: bool = True, certification: str = "", features: list[str] | None = None
) -> Resource:
    return Resource(
        id=f"model:test:{mid}",
        kind="model",
        path="python/lupine_distill/backends/catalog.py",
        facets={"model": mid, "features": features or []},
        certified=certified,
        certification=certification or ("pinned" if certified else "blocked"),
    )


def test_model_available_with_alias(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [model("chgnet"), model("mace-mp-small")])
    result = resolve(req("model", models=["CHGNet-0.4.2", "mace_mp_small"]), ctx)
    assert result.status == MET
    assert result.detail == "available: chgnet, mace-mp-small"
    single = resolve(req("model", model="chgnet"), ctx)
    assert single.status == MET


def test_model_missing(roots: SourceSet) -> None:
    result = resolve(req("model", models=["chgnet", "orb-v3"]), ctx_for(roots, [model("chgnet")]))
    assert result.status == UNMET
    assert result.detail == "model(s) not in any backend catalog: orb-v3"
    assert result.remediation is not None
    assert result.remediation.kind == "authoring"


def test_model_blocked_is_unmet_with_access_remediation(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [model("uma-s-1p1", certified=False, certification="HTTP 403 gated repository")])
    result = resolve(req("model", model="uma"), ctx)
    assert result.status == UNMET
    assert result.detail == "model(s) not usable: uma-s-1p1 (HTTP 403 gated repository)"
    assert result.remediation is not None
    assert result.remediation.kind == "access"


def test_model_feature(roots: SourceSet) -> None:
    ctx = ctx_for(
        roots,
        [
            model("chgnet", features=["magmom"]),
            model("sevennet", features=["dispersion"], certified=False),
        ],
    )
    ok = resolve(req("model", feature="magmom"), ctx)
    assert ok.status == MET
    assert ok.detail == "model(s) with magmom: chgnet"
    blocked = resolve(req("model", feature="dispersion"), ctx)
    assert blocked.status == UNMET
    assert blocked.detail == "no available model declares dispersion"
    assert blocked.remediation is not None
    assert (blocked.remediation.kind, blocked.remediation.effort) == ("access", "L")
    assert resolve(req("model", feature="soc"), ctx).status == UNMET


def test_model_requirement_naming_nothing_is_not_met(roots: SourceSet) -> None:
    result = resolve(req("model"), ctx_for(roots, [model("chgnet")]))
    assert result.status != MET


# ---------------------------------------------------------------------------
# gate
# ---------------------------------------------------------------------------


def gate(
    gate_type: str, cls: str, prop: str, *, status: str | None = None, certified: bool = True
) -> Resource:
    facets: dict[str, Any] = {"gate_type": gate_type, "class": cls, "property": prop}
    if status is not None:
        facets["status"] = status
    return Resource(
        id=f"gate:test:{gate_type}/{cls}/{prop}",
        kind="gate",
        path="data/discovery_gates/thresholds.v3.json",
        facets=facets,
        certified=certified,
        certification="recorded" if certified else "per_class.perovskites.status: provisional/in-sample",
    )


def test_gate_thresholds_present_and_absent(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [gate("thresholds", "metals-fcc", "C44")])
    ok = resolve(
        req("gate", need="thresholds", **{"class": "metals-fcc"}, property="elastic_constant_C44"), ctx
    )
    assert ok.status == MET
    assert ok.detail == "thresholds present for metals-fcc/C44"
    absent = resolve(req("gate", **{"class": "perovskites"}, property="C44"), ctx)
    assert absent.status == UNMET
    assert absent.detail == "no thresholds for perovskites/C44"
    assert absent.remediation is not None
    assert absent.remediation.kind == "compute"


@pytest.mark.parametrize(
    ("have", "need", "expected"),
    [
        ("licensed", "licensed", MET),
        ("licensed", "descriptive", MET),
        ("descriptive", "descriptive", MET),
        ("descriptive", "licensed", UNMET),
        ("anti-correlated", "descriptive", UNMET),
        ("anti-correlated", "anti-correlated", MET),
    ],
)
def test_gate_license_levels(roots: SourceSet, have: str, need: str, expected: str) -> None:
    ctx = ctx_for(roots, [gate("license", "metals-bcc", "a0", status=have)])
    result = resolve(
        req("gate", need="license", **{"class": "metals-bcc"}, property="a0", min_license=need), ctx
    )
    assert result.status == expected
    if expected == UNMET:
        assert result.detail == f"gate license for metals-bcc/a0 is {have}; needs {need}"
        assert result.remediation is not None
        assert result.remediation.kind == "data_sourcing"


def test_gate_license_default_level_and_absent(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [gate("license", "metals-bcc", "a0", status="descriptive")])
    default = resolve(req("gate", need="license", **{"class": "metals-bcc"}, property="a0"), ctx)
    assert default.status == UNMET
    assert default.detail.endswith("needs licensed")
    absent = resolve(req("gate", need="license", **{"class": "hea"}, property="a0"), ctx)
    assert absent.status == UNMET
    assert "is absent" in absent.detail


def test_gate_uncertified_thresholds_do_not_satisfy(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [gate("thresholds", "perovskites", "C44", certified=False)])
    result = resolve(req("gate", **{"class": "perovskites"}, property="C44"), ctx)
    assert result.status == UNCERTIFIED


def test_gate_uncertified_license_does_not_satisfy(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [gate("license", "metals-bcc", "a0", status="licensed", certified=False)])
    result = resolve(req("gate", need="license", **{"class": "metals-bcc"}, property="a0"), ctx)
    assert result.status != MET


def test_gate_unknown_min_license_is_unmet_not_a_crash(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [gate("license", "metals-bcc", "a0", status="licensed")])
    result = resolve(
        req("gate", need="license", **{"class": "metals-bcc"}, property="a0", min_license="excellent"), ctx
    )
    assert result.status == UNMET


# ---------------------------------------------------------------------------
# claim / manifest / formal
# ---------------------------------------------------------------------------


def claim(cid: str, outcome: str, *, certified: bool = True) -> Resource:
    return Resource(
        id=f"claim:test:{cid}",
        kind="claim",
        path=f"registry/claims/{cid}.json",
        facets={"claim_id": cid, "outcome": outcome},
        certified=certified,
        certification="content_hash verifies" if certified else "content_hash mismatch",
    )


def test_claim_present_absent_and_outcome(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [claim("z1-barriers", "failed")])
    present = resolve(req("claim", claim_id="z1-barriers"), ctx)
    assert present.status == MET
    assert present.detail == "z1-barriers present (outcome failed)"
    assert present.evidence == ["registry/claims/z1-barriers.json"]
    allowed = resolve(req("claim", claim_id="z1-barriers", outcome_in=["failed", "abstained"]), ctx)
    assert allowed.status == MET
    wrong = resolve(req("claim", claim_id="z1-barriers", outcome_in="supported"), ctx)
    assert wrong.status == UNMET
    assert wrong.detail == "z1-barriers outcome is failed; needs one of supported"
    absent = resolve(req("claim", claim_id="z9-nothing"), ctx)
    assert absent.status == UNMET
    assert absent.detail == "ClaimContract z9-nothing does not exist"
    assert absent.remediation is not None
    assert absent.remediation.kind == "authoring"


def test_claim_with_hash_mismatch_is_uncertified(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [claim("z2-soc", "abstained", certified=False)])
    result = resolve(req("claim", claim_id="z2-soc"), ctx)
    assert result.status == UNCERTIFIED


def manifest(cid: str, *, registered: str = "true", certified: bool = True) -> Resource:
    return Resource(
        id=f"manifest:test:{cid}",
        kind="manifest",
        path=f"campaigns/v1/{cid}.campaign-manifest.v1.json",
        facets={"campaign_id": cid, "registered": registered},
        certified=certified,
        certification="content_hash verifies" if certified else "content_hash mismatch",
    )


def test_manifest_states(roots: SourceSet) -> None:
    ctx = ctx_for(
        roots,
        [manifest("z1"), manifest("z2", registered="false"), manifest("z3", certified=False)],
    )
    ok = resolve(req("manifest", campaign_id="z1", registered=True), ctx)
    assert ok.status == MET
    assert ok.detail == "z1 frozen and content hash verifies"
    unregistered = resolve(req("manifest", campaign_id="z2", registered=True), ctx)
    assert unregistered.status == UNMET
    assert unregistered.detail == "z2 exists but is not in registry/campaigns.v1.json"
    assert resolve(req("manifest", campaign_id="z2"), ctx).status == MET
    unverified_hash = resolve(req("manifest", campaign_id="z3"), ctx)
    assert unverified_hash.status == UNCERTIFIED
    assert unverified_hash.detail == "z3 present but not verified (content_hash mismatch)"
    assert unverified_hash.remediation is not None
    assert unverified_hash.remediation.kind == "certification"
    missing = resolve(req("manifest", campaign_id="z9"), ctx)
    assert missing.status == UNMET
    assert missing.detail == "no CampaignManifest z9 in campaigns/v1"


def formal(name: str, *, certified: bool = True) -> Resource:
    return Resource(
        id=f"formal:test:{name}",
        kind="formal",
        path="lean-spec/Spec/Basic.lean",
        facets={"declaration": [name, f"Spec.{name}"]},
        certified=certified,
        certification="no active sorry token" if certified else "contains sorry",
    )


def test_formal_found_and_missing(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [formal("barrier_floor"), formal("sign_balance")])
    ok = resolve(req("formal", declarations=["barrier_floor", "Spec.sign_balance"]), ctx)
    assert ok.status == MET
    assert ok.detail == "Lean declaration(s) present: barrier_floor, Spec.sign_balance"
    single = resolve(req("formal", declaration="barrier_floor"), ctx)
    assert single.status == MET
    missing = resolve(req("formal", declarations=["barrier_floor", "nope"]), ctx)
    assert missing.status == UNMET
    assert missing.detail == "Lean declaration(s) not found in lean-spec: nope"
    assert missing.remediation is not None
    assert missing.remediation.kind == "formal"


def test_formal_declaration_with_sorry_does_not_satisfy(roots: SourceSet) -> None:
    ctx = ctx_for(roots, [formal("open_conjecture", certified=False)])
    result = resolve(req("formal", declaration="open_conjecture"), ctx)
    assert result.status == UNCERTIFIED


# ---------------------------------------------------------------------------
# approval / compute
# ---------------------------------------------------------------------------


def test_approval_without_record_needs_approval(roots: SourceSet) -> None:
    result = resolve(req("approval", decision="Owner authorizes Z2", cost_usd=146.5), ctx_for(roots))
    assert result.status == NEEDS_APPROVAL
    assert result.detail == "awaiting: Owner authorizes Z2"
    assert result.cost_usd == 146.5
    assert result.remediation is not None
    assert result.remediation.kind == "approval"
    assert result.remediation.cost_usd == 146.5
    assert result.to_dict()["cost_usd"] == 146.5


def test_approval_default_decision_text(roots: SourceSet) -> None:
    result = resolve(req("approval"), ctx_for(roots))
    assert result.status == NEEDS_APPROVAL
    assert result.detail == "awaiting: owner decision"


def test_approval_with_record(roots: SourceSet) -> None:
    rel = "data/candidates/z1-sparse-dft-deferred.json"
    record = {"path": rel, "must_not_contain": '"status": "waiting"'}
    write(roots.rhizo, rel, '{"status": "waiting"}\n')
    waiting = resolve(req("approval", decision="Owner approves the union run", record=record), ctx_for(roots))
    assert waiting.status == NEEDS_APPROVAL
    write(roots.rhizo, rel, '{"status": "approved"}\n')
    recorded = resolve(
        req("approval", decision="Owner approves the union run", record=record), ctx_for(roots)
    )
    assert recorded.status == MET
    assert recorded.detail == "recorded: Owner approves the union run"
    assert recorded.evidence == [rel]


def test_approval_record_missing_file_still_needs_approval(roots: SourceSet) -> None:
    result = resolve(req("approval", decision="d", record={"path": "docs/decisions/none.md"}), ctx_for(roots))
    assert result.status == NEEDS_APPROVAL


def test_compute_cost_function() -> None:
    usd, hours = compute_cost({"tier": "cloud_gpu", "gpu_hours": 5, "vcpu_hours": 10}, POLICY)
    assert usd == pytest.approx(5 * 0.8 + 10 * 0.05)
    assert hours == 15
    assert compute_cost({"tier": "none"}, POLICY) == (0.0, 0.0)


def test_compute_met_inside_budget(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="cloud_gpu", gpu_hours=5), ctx_for(roots))
    assert result.status == MET
    assert result.detail == "cloud_gpu: ~5 h, ~$4.00"
    assert result.cost_usd == pytest.approx(4.0)
    assert result.remediation is None


def test_compute_exactly_at_limit_is_met(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="cloud_gpu", gpu_hours=12.5), ctx_for(roots))
    assert result.cost_usd == pytest.approx(10.0)
    assert result.status == MET


def test_compute_above_limit_needs_approval(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="cloud_gpu", gpu_hours=20), ctx_for(roots))
    assert result.status == NEEDS_APPROVAL
    assert result.detail == "cloud_gpu: ~20 h, ~$16.00; above the $10.00 autonomy limit"
    assert result.remediation is not None
    assert result.remediation.kind == "approval"
    assert result.remediation.cost_usd == pytest.approx(16.0)
    assert result.remediation.compute_hours == pytest.approx(20.0)


def test_compute_unverified_tier(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="large_memory", vcpu_hours=100, memory_gb=64), ctx_for(roots))
    assert result.status == UNVERIFIED
    assert (
        "availability of large_memory cannot be checked from the repository (not checkable)" in result.detail
    )
    assert result.remediation is not None
    assert (result.remediation.kind, result.remediation.effort) == ("hardware", "S")


def test_compute_unavailable_tier(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="hpc", vcpu_hours=1000), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail == "hpc: ~1000 h, ~$0.00; tier not available (never built)"
    assert result.remediation is not None
    assert (result.remediation.kind, result.remediation.effort) == ("hardware", "L")


def test_compute_memory_above_tier(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="cloud_gpu", gpu_hours=1, memory_gb=64), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail.endswith("needs 64 GB RAM, tier provides 24 GB")
    assert result.remediation is not None
    assert (result.remediation.kind, result.remediation.effort) == ("hardware", "M")
    fits = resolve(req("compute", tier="cloud_gpu", gpu_hours=1, memory_gb=24), ctx_for(roots))
    assert fits.status == MET


def test_compute_unknown_tier(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="quantum"), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail == "unknown compute tier 'quantum'"


def test_compute_free_tier_has_zero_cost(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="local_cpu", vcpu_hours=3), ctx_for(roots))
    assert result.status == MET
    assert result.cost_usd == 0.0


# ---------------------------------------------------------------------------
# RequirementResult serialisation
# ---------------------------------------------------------------------------


def test_result_to_dict_truncates_and_sorts_evidence() -> None:
    requirement = Requirement(id="r", kind="artifact", spec={}, why="w", optional=True)
    result = RequirementResult(
        requirement=requirement,
        status=UNMET,
        detail="d",
        evidence=[f"f{i:02d}" for i in range(15, 0, -1)] + ["f01"],
        remediation=Remediation(action="a", kind="authoring", effort="S", cost_usd=1.234),
        cost_usd=2.345,
    )
    out = result.to_dict()
    assert out["evidence"] == [f"f{i:02d}" for i in range(1, 13)]
    assert out["evidence_truncated"] == 3
    assert out["optional"] is True
    assert out["why"] == "w"
    assert out["remediation"] == {"action": "a", "kind": "authoring", "effort": "S", "cost_usd": 1.23}
    assert out["cost_usd"] == 2.35


# ---------------------------------------------------------------------------
# Vacuous and malformed requirements (core_change_requests)
# ---------------------------------------------------------------------------


def test_artifact_sidecar_on_empty_directory_is_not_met(roots: SourceSet) -> None:
    (roots.rhizo / "data" / "locked-empty").mkdir(parents=True)
    result = resolve(req("artifact", path="data/locked-empty", sidecar=True), ctx_for(roots))
    assert result.status != MET


def test_data_requirement_naming_no_property_is_not_met(roots: SourceSet) -> None:
    result = resolve(req("reference", materials=["Cu"]), ctx_for(roots, [ref("Cu")]))
    assert result.status != MET


def test_formal_requirement_naming_nothing_is_not_met(roots: SourceSet) -> None:
    result = resolve(req("formal"), ctx_for(roots, [formal("barrier_floor")]))
    assert result.status != MET


@pytest.mark.parametrize("kind", ["capability", "claim", "manifest", "compute", "artifact"])
def test_malformed_requirement_is_unmet_not_a_crash(roots: SourceSet, kind: str) -> None:
    result = resolve(req(kind), ctx_for(roots))
    assert result.status == UNMET


# ---------------------------------------------------------------------------
# hash pins, model features, manifest flags, unrecorded compute hours
# ---------------------------------------------------------------------------


def _bundle(bid: str, artifact: str, digest: str, supersedes: list[str] | None = None) -> dict[str, Any]:
    """A content-addressed bundle (bundle_id = sha256 of the rest), as Rhizo mints them."""
    doc: dict[str, Any] = {
        "label": bid,
        "supersedes": supersedes or [],
        "evidence_refs": [{"artifact": artifact, "artifact_hash": digest}],
    }
    doc["bundle_id"] = content_hash(doc)
    return doc


BUNDLE_PINS = [{"each": "/evidence_refs", "hash_pointer": "/artifact_hash", "path_pointer": "/artifact"}]


def test_pins_match_current_bytes(roots: SourceSet) -> None:
    data = write(roots.rhizo, "data/a.json", '{"x": 1}\n')
    digest = "sha256:" + hashlib.sha256(data.read_bytes()).hexdigest()
    write_json(roots.rhizo, "evidence/b1.json", _bundle("b1", "data/a.json", digest))
    result = resolve(req("artifact", glob="evidence/*.json", pins=BUNDLE_PINS), ctx_for(roots))
    assert result.status == MET


def test_pins_report_drift_as_uncertified(roots: SourceSet) -> None:
    write(roots.rhizo, "data/a.json", '{"x": 2}\n')
    write_json(roots.rhizo, "evidence/b1.json", _bundle("b1", "data/a.json", "sha256:" + "0" * 64))
    result = resolve(req("artifact", glob="evidence/*.json", pins=BUNDLE_PINS), ctx_for(roots))
    assert result.status == UNCERTIFIED
    assert "1 hash pin(s) do not match" in result.detail
    assert "evidence/b1.json -> data/a.json (records 00000000" in result.detail
    assert result.remediation is not None and result.remediation.kind == "certification"


def test_pins_skip_superseded_records(roots: SourceSet) -> None:
    data = write(roots.rhizo, "data/a.json", '{"x": 3}\n')
    digest = "sha256:" + hashlib.sha256(data.read_bytes()).hexdigest()
    old = _bundle("b1", "data/a.json", "sha256:" + "0" * 64)
    write_json(roots.rhizo, "evidence/b1.json", old)
    write_json(roots.rhizo, "evidence/b2.json", _bundle("b2", "data/a.json", digest, supersedes=[old["bundle_id"]]))
    spec = {"glob": "evidence/*.json", "pins": BUNDLE_PINS}
    assert resolve(req("artifact", **spec), ctx_for(roots)).status == UNCERTIFIED
    skip = {"id_pointer": "/bundle_id", "supersedes_pointer": "/supersedes"}
    assert resolve(req("artifact", skip_superseded=skip, **spec), ctx_for(roots)).status == MET


def test_pins_ignore_a_successor_whose_own_id_does_not_verify(roots: SourceSet) -> None:
    data = write(roots.rhizo, "data/a.json", '{"x": 3}\n')
    digest = "sha256:" + hashlib.sha256(data.read_bytes()).hexdigest()
    old = _bundle("b1", "data/a.json", "sha256:" + "0" * 64)
    forged = _bundle("b2", "data/a.json", digest, supersedes=[old["bundle_id"]])
    forged["bundle_id"] = "sha256:" + "f" * 64  # hand-written, not content-addressed
    write_json(roots.rhizo, "evidence/b1.json", old)
    write_json(roots.rhizo, "evidence/b2.json", forged)
    skip = {"id_pointer": "/bundle_id", "supersedes_pointer": "/supersedes"}
    result = resolve(req("artifact", glob="evidence/*.json", pins=BUNDLE_PINS, skip_superseded=skip), ctx_for(roots))
    assert result.status == UNMET and "does not verify" in result.detail


def test_pins_on_an_empty_directory_are_unmet(roots: SourceSet) -> None:
    (roots.rhizo / "empty").mkdir(parents=True)
    pins = [{"hash_pointer": "/h", "path": "data/a.txt"}]
    result = resolve(req("artifact", path="empty", pins=pins), ctx_for(roots))
    assert result.status == UNMET and "holds no file to verify" in result.detail


def test_pins_that_escape_the_root_are_unmet(roots: SourceSet, tmp_path: Path) -> None:
    outside = tmp_path / "outside.txt"
    outside.write_text("x", encoding="utf-8")
    digest = "sha256:" + hashlib.sha256(b"x").hexdigest()
    for rel in (str(outside), "../outside.txt"):
        write_json(roots.rhizo, "evidence/b1.json", _bundle("b1", rel, digest))
        result = resolve(req("artifact", glob="evidence/*.json", pins=BUNDLE_PINS), ctx_for(roots))
        assert result.status == UNMET and "escapes the rhizo root" in result.detail, rel
        assert str(tmp_path) not in result.detail


def test_pins_into_a_missing_root_are_unverified(roots: SourceSet) -> None:
    write_json(roots.rhizo, "snapshots/lock.json", {"source": {"sha256": "sha256:" + "1" * 64}})
    pins = [{"hash_pointer": "/source/sha256", "path": "content/o.json", "path_root": "ledger"}]
    result = resolve(req("artifact", path="snapshots/lock.json", pins=pins), ctx_for(roots))
    assert result.status == UNVERIFIED


def test_pins_with_a_missing_pointer_are_unmet(roots: SourceSet) -> None:
    write_json(roots.rhizo, "evidence/b1.json", {"bundle_id": "b1"})
    result = resolve(req("artifact", glob="evidence/*.json", pins=BUNDLE_PINS), ctx_for(roots))
    assert result.status == UNMET
    assert result.detail.startswith("hash pin unreadable")


def test_model_unknown_feature_is_unmet(roots: SourceSet) -> None:
    result = resolve(req("model", feature="spinn"), ctx_for(roots, [model("chgnet", features=["spin"])]))
    assert result.status == UNMET
    assert result.detail.startswith("unknown model feature 'spinn'")


def test_manifest_panel_and_targets(roots: SourceSet) -> None:
    good = manifest("r5")
    good.facets["panel_status"] = "match"
    drifted = manifest("r6")
    drifted.facets["panel_status"] = "mismatch"
    targetless = manifest("r7")
    targetless.facets["missing_target_claims"] = ["discovery.r7.claim.v1"]
    ctx = ctx_for(roots, [good, drifted, targetless])
    assert resolve(req("manifest", campaign_id="r5", panel_verified=True, targets_exist=True), ctx).status == MET
    assert resolve(req("manifest", campaign_id="r6", panel_verified=True), ctx).status == UNCERTIFIED
    missing = resolve(req("manifest", campaign_id="r7", targets_exist=True), ctx)
    assert missing.status == UNMET
    assert "discovery.r7.claim.v1" in missing.detail


def test_compute_hours_unknown_is_unverified_not_free(roots: SourceSet) -> None:
    result = resolve(req("compute", tier="cloud_gpu", hours_unknown=True), ctx_for(roots))
    assert result.status == UNVERIFIED
    assert "hours not recorded" in result.detail
    recorded = resolve(req("compute", tier="cloud_gpu", gpu_hours=1, hours_unknown=True), ctx_for(roots))
    assert recorded.status == MET
