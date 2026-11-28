"""Registry adapter: claims, manifests, panels, Lean declarations, hypotheses, evidence.

Emits resources from the Rhizo machine registry and the Lean sources:

* ``claim`` -- every ``registry/claims/*.json`` ClaimContract, joined with the
  generated ``registry/assumptions.v1.json`` (``status``, ``disposition``).
  Certified iff the recorded ``content_hash`` verifies.
* ``manifest`` -- every ``campaigns/v1/*.json`` CampaignManifest. ``registered``
  is ``true`` iff ``registry/campaigns.v1.json`` lists the same campaign with
  the same content hash. Certified iff the recorded ``content_hash`` verifies.
  The candidate panel, input document and recorded inputs are checked against
  their pinned raw-byte sha256 and reported in lineage (and as ``panel_status``).
* ``panel`` -- every ``*.lock.json`` under ``data/``. Certified iff the
  ``.sha256`` sidecar matches the bytes; ``count`` is the number of entries in
  the lock's main array when it has one.
* ``formal`` -- every named ``theorem``, ``lemma``, ``def``, ``abbrev``,
  ``structure``, ``inductive``, ``class``, ``instance``, ``opaque`` and ``axiom``
  in ``lean-spec/**/*.lean`` (``.lake`` and vendored package trees skipped),
  plus one ``formal:registry:inventory`` resource for
  ``lean-spec/theorem-count.json``. A declaration whose region contains an
  active ``sorry`` token (comments and strings stripped) is not certified. The
  inventory is certified only when a recount over the same sources reproduces
  its count, module count and source digest and it records zero sorry. A
  ``formal:registry:grade-inventory`` resource covers the hand-assigned
  ``theoremInventory`` in Registry.lean: certified only when every entry names
  a declaration that exists and none repeats; its grades are also attached to
  the matching declarations as ``epistemic_grade``.
* ``hypothesis`` -- every ``examples/literature-hypotheses/*.json``
  LiteratureHypothesis; ``count`` is ``estimated_cells``.
* ``artifact`` -- every EvidenceBundle under ``evidence/v1/``. Certified iff the
  ``bundle_id`` verifies and every ``evidence_refs`` artifact and manifest hash
  matches the raw bytes of the referenced file, so hash drift stays visible.

Content addressing follows Rhizo ``tools/generate_assumptions.py``: sha256 of
``json.dumps(sort_keys=True, separators=(",", ":"), ensure_ascii=False)`` with
the self-hash field removed (the ingester imports the same function for
manifests; RFC 8785 is only used for measurement-row hashes, which this adapter
does not read). Evidence references, panel pins and sidecars use raw-byte sha256.

Nothing here changes a status: a certified claim is one whose bytes are the
ones its hash names, not one whose statement is true.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
from collections import defaultdict
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .. import facets
from ..catalog import ScanResult
from ..lineage import content_hash, load_json, sha256_file, sidecar_status
from ..model import Resource
from ..sources import SourceSet

NAME = "registry"
SOURCE_MAX = 200

CLAIMS_DIR = "registry/claims"
ASSUMPTIONS_FILE = "registry/assumptions.v1.json"
CAMPAIGN_REGISTRY_FILE = "registry/campaigns.v1.json"
MANIFEST_DIR = "campaigns/v1"
DATA_DIR = "data"
EVIDENCE_DIR = "evidence/v1"
HYPOTHESIS_DIR = "examples/literature-hypotheses"
LEAN_DIR = "lean-spec"
LEAN_COUNT_FILE = "lean-spec/theorem-count.json"
LEAN_COUNT_TARGET = "OpenDistillationFactory"
LEAN_REGISTRY_FILE = "lean-spec/OpenDistillationFactory/UniversalCorrection/Empirical/Registry.lean"

# Directories never scanned: build output, vendored Lake packages and VCS data.
# lean-spec/scripts/generate-lean-count.mjs excludes ``.lake`` and ``packages``.
SKIP_DIRS: frozenset[str] = frozenset(
    {".lake", "packages", "lake-packages", ".git", "node_modules"}
)

# Top-level keys that hold a lock's entries, in preference order.
PANEL_ENTRY_KEYS: tuple[str, ...] = (
    "paths",
    "materials",
    "candidates",
    "entries",
    "structures",
    "rows",
)

# Dataset markers in a lock's ``reference_provenance`` -> corpus class. Each
# marker is the dataset that facets.CLASSES names in its note for that class.
PANEL_DATASET_CLASSES: tuple[tuple[str, str], ...] = (
    ("litraj nebdft2k", "li-ion-conductors"),
    ("catbench", "adsorbate-surfaces"),
    ("c2db", "2d-magnets"),
)

HYPOTHESIS_REQUIRED: tuple[str, ...] = (
    "source",
    "claim_text",
    "bindings",
    "epistemicMarker",
    "readiness",
    "confidence",
    "proposedExperiment",
    "status",
)
HYPOTHESIS_SOURCE_IDS: tuple[str, ...] = ("arxiv_id", "openalex_id", "ss_id", "doi")
HASH_RE = re.compile(r"^sha256:[0-9a-f]{64}$")


@dataclass
class _Scan:
    sources: SourceSet
    root: Path
    result: ScanResult
    ids: set[str] = field(default_factory=set)
    hashes: dict[Path, str] = field(default_factory=dict)

    def display(self, path: Path) -> str:
        return self.sources.display(path)

    def read(self, path: Path) -> Any | None:
        shown = self.display(path)
        self.result.scanned.append(shown)
        try:
            return load_json(path)
        except (OSError, ValueError) as exc:
            self.result.errors.append(f"{shown}: {type(exc).__name__}: {exc}")
            return None

    def file_hash(self, path: Path) -> str | None:
        if path not in self.hashes:
            try:
                self.hashes[path] = sha256_file(path)
            except OSError:
                return None
        return self.hashes[path]

    def inside(self, rel: str) -> Path | None:
        """The file a repo-relative reference names, or None when it escapes the root."""
        if not isinstance(rel, str) or not rel or rel.startswith("/") or "://" in rel:
            return None
        target = self.root / rel
        try:
            target.resolve().relative_to(self.root.resolve())
        except (ValueError, OSError):
            return None
        return target

    def pin_status(self, rel: Any, recorded: Any) -> str:
        """match / drift / missing / outside / unpinned for a (path, sha256) pin."""
        target = self.inside(rel) if isinstance(rel, str) else None
        if target is None:
            return "outside"
        if not target.is_file():
            return "missing"
        if not isinstance(recorded, str) or not HASH_RE.match(recorded):
            return "unpinned"
        actual = self.file_hash(target)
        return "match" if actual == recorded else "drift"

    def add(self, resource: Resource) -> None:
        if resource.id in self.ids:
            base = resource.id
            n = 2
            while f"{base}#{n}" in self.ids:
                n += 1
            self.result.errors.append(f"duplicate resource id {base}; kept as {base}#{n}")
            resource.id = f"{base}#{n}"
        self.ids.add(resource.id)
        self.result.resources.append(resource)


def scan(sources: SourceSet) -> ScanResult:
    result = ScanResult()
    if sources.rhizo is None:
        result.errors.append(
            "no Rhizo root: registry, campaign, panel, Lean and evidence resources not scanned"
        )
        return result
    state = _Scan(sources=sources, root=sources.rhizo, result=result)
    # Each family is guarded on its own so one broken family never hides the others.
    bundles: dict[str, _Bundle] = _guard(state, "evidence", lambda: _scan_bundles(state), {})
    claims: dict[str, Resource] = _guard(state, "claims", lambda: _scan_claims(state, bundles), {})
    manifests: list[Resource] = _guard(
        state, "manifests", lambda: _scan_manifests(state, claims), []
    )
    declared: set[str] = _guard(state, "formal", lambda: _scan_formal(state), set())
    panels: dict[str, Resource] = _guard(
        state, "panels", lambda: _scan_panels(state, manifests, declared), {}
    )
    _guard(state, "hypotheses", lambda: _scan_hypotheses(state, manifests, panels), None)
    _guard(state, "evidence", lambda: _emit_bundles(state, bundles, claims), None)
    result.scanned = sorted(set(result.scanned))
    result.unmapped = sorted(set(result.unmapped))
    result.errors = sorted(set(result.errors))
    return result


def _guard(state: _Scan, label: str, step: Callable[[], Any], default: Any) -> Any:
    try:
        return step()
    except Exception as exc:  # noqa: BLE001 - recorded, the other families still scan
        state.result.errors.append(f"{label}: {type(exc).__name__}: {exc}")
        return default


# ---------------------------------------------------------------------------
# Evidence bundles (kind "artifact")
# ---------------------------------------------------------------------------


@dataclass
class _Bundle:
    path: Path
    shown: str
    doc: dict[str, Any]
    verified: bool
    refs: list[dict[str, str]]
    sha256: str | None

    @property
    def bundle_id(self) -> str:
        return str(self.doc.get("bundle_id", ""))

    def drift(self) -> list[str]:
        return sorted({r["path"] for r in self.refs if r["status"] != "match"})


def _walk(base: Path, suffix: str, skip_hidden: bool = True) -> list[Path]:
    """Files under ``base`` ending in ``suffix``; skips SKIP_DIRS, symlinks and (optionally) dot-dirs."""
    out: list[Path] = []
    if not base.is_dir():
        return out
    for current, dirs, files in os.walk(base, followlinks=False):
        dirs[:] = sorted(
            d for d in dirs if d not in SKIP_DIRS and not (skip_hidden and d.startswith("."))
        )
        for name in files:
            if name.endswith(suffix):
                path = Path(current) / name
                if not path.is_symlink():
                    out.append(path)
    return sorted(out)


def _scan_bundles(state: _Scan) -> dict[str, _Bundle]:
    bundles: dict[str, _Bundle] = {}
    for path in _walk(state.root / EVIDENCE_DIR, ".json"):
        if path.name == "schema.json" or path.name.endswith(".schema.json"):
            continue
        doc = state.read(path)
        shown = state.display(path)
        if not isinstance(doc, dict) or "bundle_id" not in doc or "evidence_refs" not in doc:
            if doc is not None:
                state.result.errors.append(
                    f"{shown}: not an EvidenceBundle (no bundle_id/evidence_refs)"
                )
            continue
        verified = content_hash(doc, drop="bundle_id") == doc.get("bundle_id")
        refs: list[dict[str, str]] = []
        for ref in doc.get("evidence_refs") or []:
            if not isinstance(ref, dict):
                continue
            for path_key, hash_key in (
                ("artifact", "artifact_hash"),
                ("campaign_manifest", "campaign_manifest_hash"),
            ):
                rel = ref.get(path_key)
                if rel is None and ref.get(hash_key) is None:
                    continue
                refs.append(
                    {
                        "field": path_key,
                        "path": str(rel),
                        "recorded": str(ref.get(hash_key)),
                        "status": state.pin_status(rel, ref.get(hash_key)),
                    }
                )
        unique = {(r["path"], r["field"], r["recorded"]): r for r in refs}
        refs = [unique[k] for k in sorted(unique)]
        bundle = _Bundle(path, shown, doc, verified, refs, state.file_hash(path))
        key = bundle.bundle_id
        if key in bundles:
            state.result.errors.append(
                f"{shown}: duplicate EvidenceBundle id {key} (also {bundles[key].shown})"
            )
            key = f"{key}@{shown}"
        bundles[key] = bundle
    return bundles


def _emit_bundles(state: _Scan, bundles: dict[str, _Bundle], claims: dict[str, Resource]) -> None:
    referenced: dict[str, set[str]] = defaultdict(set)
    for claim in claims.values():
        for bid in claim.facet_values("bundles"):
            referenced[bid].add(claim.facet_values("claim_id")[0])
    for key in sorted(bundles):
        b = bundles[key]
        doc = b.doc
        scope = doc.get("scope") if isinstance(doc.get("scope"), dict) else {}
        scope_props = [str(p) for p in scope.get("properties") or [] if isinstance(p, str)]
        props = []
        for name in scope_props:
            pid = facets.canonical_property(name)
            if pid is None:
                state.result.unmapped.append(f"{b.shown}:{name}")
            else:
                props.append(pid)
        refs = [r for r in doc.get("evidence_refs") or [] if isinstance(r, dict)]
        claim_ids = sorted(referenced.get(b.bundle_id, set()))
        reasons = []
        if not b.verified:
            reasons.append("bundle_id does not verify (non-canonical content)")
        drifted = sorted({r["path"] for r in b.refs if r["status"] == "drift"})
        missing = sorted({r["path"] for r in b.refs if r["status"] in ("missing", "outside")})
        unpinned = sorted({r["path"] for r in b.refs if r["status"] == "unpinned"})
        if drifted:
            reasons.append("evidence ref hash drift: " + ", ".join(drifted))
        if missing:
            reasons.append("evidence ref file missing: " + ", ".join(missing))
        if unpinned:
            reasons.append("evidence ref without a sha256 pin: " + ", ".join(unpinned))
        certified = not reasons
        metrics = sorted(
            {
                str(m.get("metric"))
                for m in doc.get("measurements") or []
                if isinstance(m, dict) and m.get("metric")
            }
        )
        facet_map: dict[str, Any] = {
            "bundle_id": b.bundle_id,
            "epistemic_status": str(doc.get("epistemic_status", "")),
            "claim_predicate": str(doc.get("claim_predicate", "")),
            "campaigns": sorted({str(r["campaign"]) for r in refs if r.get("campaign")}),
            "claims": claim_ids,
            "orphan": "false" if claim_ids else "true",
            "scope_properties": sorted(set(scope_props)),
            "family": "evidence_bundles",
        }
        if props:
            facet_map["property"] = sorted(set(props))
        if metrics:
            facet_map["measurement_metrics"] = metrics
        supersedes = [str(s) for s in doc.get("supersedes") or [] if isinstance(s, str)]
        if supersedes:
            facet_map["supersedes"] = sorted(supersedes)
        state.add(
            Resource(
                id=f"artifact:{NAME}:{b.shown}",
                kind="artifact",
                path=b.shown,
                facets=facet_map,
                certified=certified,
                certification="; ".join(reasons)
                if reasons
                else "bundle_id and evidence ref hashes verify",
                lineage={
                    "sha256": b.sha256,
                    "bundle_id_verified": b.verified,
                    "evidence_refs": b.refs,
                },
                note=("referenced by no ClaimContract" if not claim_ids else ""),
            )
        )


# ---------------------------------------------------------------------------
# Claims
# ---------------------------------------------------------------------------


def _assumptions(state: _Scan) -> dict[str, dict[str, Any]]:
    path = state.root / ASSUMPTIONS_FILE
    if not path.is_file():
        state.result.errors.append(
            f"missing {ASSUMPTIONS_FILE}: claim status/disposition not joined"
        )
        return {}
    doc = state.read(path)
    out: dict[str, dict[str, Any]] = {}
    if isinstance(doc, dict):
        for item in doc.get("assumptions") or []:
            if isinstance(item, dict) and item.get("claim_id"):
                out[str(item["claim_id"])] = item
    return out


def _scan_claims(state: _Scan, bundles: dict[str, _Bundle]) -> dict[str, Resource]:
    assumptions = _assumptions(state)
    claims: dict[str, Resource] = {}
    claim_dir = state.root / CLAIMS_DIR
    for path in sorted(claim_dir.glob("*.json")) if claim_dir.is_dir() else []:
        doc = state.read(path)
        shown = state.display(path)
        if not isinstance(doc, dict) or not doc.get("claim_id"):
            if doc is not None:
                state.result.errors.append(f"{shown}: not a ClaimContract (no claim_id)")
            continue
        claim_id = str(doc["claim_id"])
        cls = doc.get("classification") if isinstance(doc.get("classification"), dict) else {}
        premises = [p for p in doc.get("premises") or [] if isinstance(p, dict)]
        bundle_ids: list[str] = []
        modes: list[str] = []
        for premise in premises:
            policy = (
                premise.get("support_policy")
                if isinstance(premise.get("support_policy"), dict)
                else {}
            )
            modes.append(f"{premise.get('premise_id')}:{policy.get('mode')}")
            for ref in premise.get("bundle_references") or []:
                if isinstance(ref, dict) and ref.get("bundle_id"):
                    bundle_ids.append(str(ref["bundle_id"]))
        verified = content_hash(doc, drop="content_hash") == doc.get("content_hash")
        assumption = assumptions.get(claim_id)
        if assumption is None:
            assumption_state = "absent"
        elif assumption.get("claim_content_hash") == doc.get("content_hash"):
            assumption_state = "match"
        else:
            assumption_state = "stale"
        missing_bundles = sorted({b for b in bundle_ids if b not in bundles})
        drifted_bundles = sorted({b for b in bundle_ids if b in bundles and bundles[b].drift()})
        bindings = doc.get("bindings") if isinstance(doc.get("bindings"), dict) else {}
        facet_map: dict[str, Any] = {
            "claim_id": claim_id,
            "outcome": str(cls.get("outcome", "")),
            "assurance": str(cls.get("assurance", "")),
            "intent": str(cls.get("intent", "")),
            "strength": str(cls.get("strength", "")),
            "premises": sorted({str(p.get("premise_id")) for p in premises if p.get("premise_id")}),
            "support_modes": sorted(modes),
            "bundles": sorted(set(bundle_ids)),
            "family": "claim_contracts",
        }
        for name in ("lean_theorem", "runtime_gate", "publication"):
            binding = bindings.get(name)
            if isinstance(binding, dict) and binding.get("status"):
                facet_map[name] = str(binding["status"])
        lean = (
            bindings.get("lean_theorem") if isinstance(bindings.get("lean_theorem"), dict) else {}
        )
        if lean.get("status") == "bound" and lean.get("theorem"):
            facet_map["lean_declaration"] = str(lean["theorem"])
        if assumption is not None:
            facet_map["status"] = str(assumption.get("status", ""))
            facet_map["disposition"] = str(assumption.get("disposition", ""))
        supersedes = [
            str(s.get("claim_id"))
            for s in doc.get("supersedes") or []
            if isinstance(s, dict) and s.get("claim_id")
        ]
        if supersedes:
            facet_map["supersedes"] = sorted(supersedes)
        notes = []
        if missing_bundles:
            notes.append(
                "references EvidenceBundle(s) not in evidence/v1: " + ", ".join(missing_bundles)
            )
        if drifted_bundles:
            notes.append(
                "cites bundle(s) with evidence ref hash drift: " + ", ".join(drifted_bundles)
            )
        if assumption_state != "match":
            notes.append(f"registry/assumptions.v1.json entry is {assumption_state}")
        resource = Resource(
            id=f"claim:{NAME}:{claim_id}",
            kind="claim",
            path=shown,
            facets=facet_map,
            certified=verified,
            certification="content_hash verifies" if verified else "content_hash mismatch",
            lineage={
                "sha256": state.file_hash(path),
                "content_hash": doc.get("content_hash"),
                "content_hash_verified": verified,
                "assumptions": assumption_state,
                "missing_bundles": missing_bundles,
                "drifted_bundles": drifted_bundles,
            },
            note="; ".join(notes),
        )
        if claim_id in claims:
            state.result.errors.append(f"{shown}: duplicate ClaimContract id {claim_id}")
        else:
            claims[claim_id] = resource
        state.add(resource)
    return claims


# ---------------------------------------------------------------------------
# Campaign manifests
# ---------------------------------------------------------------------------


def _campaign_registry(state: _Scan) -> dict[str, str] | None:
    path = state.root / CAMPAIGN_REGISTRY_FILE
    if not path.is_file():
        state.result.errors.append(
            f"missing {CAMPAIGN_REGISTRY_FILE}: no manifest can count as registered"
        )
        return None
    doc = state.read(path)
    out: dict[str, str] = {}
    if isinstance(doc, dict):
        for item in doc.get("campaigns") or []:
            if isinstance(item, dict) and item.get("campaign_id"):
                out[str(item["campaign_id"])] = str(item.get("content_hash", ""))
    return out


def _scan_manifests(state: _Scan, claims: dict[str, Resource]) -> list[Resource]:
    registry = _campaign_registry(state) or {}
    out: list[Resource] = []
    manifest_dir = state.root / MANIFEST_DIR
    seen: set[str] = set()
    for path in sorted(manifest_dir.glob("*.json")) if manifest_dir.is_dir() else []:
        doc = state.read(path)
        shown = state.display(path)
        if not isinstance(doc, dict) or not doc.get("campaign_id"):
            if doc is not None:
                state.result.errors.append(f"{shown}: not a CampaignManifest (no campaign_id)")
            continue
        cid = str(doc["campaign_id"])
        verified = content_hash(doc, drop="content_hash") == doc.get("content_hash")
        if cid not in registry:
            registry_state = "absent"
        elif registry[cid] == doc.get("content_hash"):
            registry_state = "match"
        else:
            registry_state = "stale"
        execution = doc.get("execution") if isinstance(doc.get("execution"), dict) else {}
        panel = (
            execution.get("candidate_panel")
            if isinstance(execution.get("candidate_panel"), dict)
            else {}
        )
        panel_rel = panel.get("path")
        panel_lineage: dict[str, Any] = {}
        if panel_rel:
            panel_status = state.pin_status(panel_rel, panel.get("sha256"))
            target = state.inside(str(panel_rel))
            sidecar = (
                sidecar_status(target)[0] if target is not None and target.is_file() else "absent"
            )
            panel_lineage = {
                "path": str(panel_rel),
                "recorded": panel.get("sha256"),
                "status": panel_status,
                "sidecar": sidecar,
            }
        else:
            panel_status = "absent"
        prereg = doc.get("preregistration") if isinstance(doc.get("preregistration"), dict) else {}
        inputs: list[dict[str, Any]] = []
        input_doc = prereg.get("input_document")
        if isinstance(input_doc, dict) and input_doc.get("path"):
            inputs.append(
                {
                    "role": "input_document",
                    "path": str(input_doc["path"]),
                    "recorded": input_doc.get("sha256"),
                    "status": state.pin_status(input_doc["path"], input_doc.get("sha256")),
                }
            )
        for item in prereg.get("recorded_inputs") or []:
            if isinstance(item, dict) and item.get("path"):
                inputs.append(
                    {
                        "role": "recorded_input",
                        "path": str(item["path"]),
                        "recorded": item.get("sha256"),
                        "status": state.pin_status(item["path"], item.get("sha256")),
                    }
                )
        inputs.sort(key=lambda r: (r["role"], r["path"]))
        models: list[str] = []
        for model in doc.get("available_models") or []:
            if not isinstance(model, dict) or not model.get("model_id"):
                continue
            mid = facets.canonical_model(str(model["model_id"]))
            if mid is None:
                state.result.unmapped.append(f"{shown}:{model['model_id']}")
            else:
                models.append(mid)
        targets = [
            t for t in doc.get("target_premises") or [] if isinstance(t, dict) and t.get("claim_id")
        ]
        target_claims = sorted({str(t["claim_id"]) for t in targets})
        missing_claims = [c for c in target_claims if c not in claims]
        acceptance = (
            doc.get("acceptance_test") if isinstance(doc.get("acceptance_test"), dict) else {}
        )
        facet_map: dict[str, Any] = {
            "campaign_id": cid,
            "registered": "true" if registry_state == "match" else "false",
            "acceptance_metric": str(acceptance.get("metric", "")),
            "acceptance_test": " ".join(
                str(acceptance.get(k))
                for k in ("metric", "operator", "threshold", "unit")
                if acceptance.get(k) is not None
            ),
            "models": sorted(set(models)),
            "target_claims": target_claims,
            "target_premises": sorted({f"{t['claim_id']}/{t.get('premise_id')}" for t in targets}),
            "panel_status": panel_status,
            "preregistration_id": str(doc.get("preregistration_id", "")),
            "lane": str(execution.get("lane", "")),
            "evidence_types": sorted(
                {
                    str(e.get("artifact_type"))
                    for e in doc.get("evidence_requirements") or []
                    if isinstance(e, dict) and e.get("artifact_type")
                }
            ),
            "kill_metrics": sorted(
                {
                    str(k.get("metric"))
                    for k in doc.get("kill_conditions") or []
                    if isinstance(k, dict) and k.get("metric")
                }
            ),
            "excluded": sorted(
                {
                    str(x.get("subject"))
                    for x in doc.get("exclusions") or []
                    if isinstance(x, dict) and x.get("subject")
                }
            ),
            "family": "campaign_manifests",
        }
        if panel_rel:
            facet_map["panel"] = str(panel_rel)
        if missing_claims:
            facet_map["missing_target_claims"] = missing_claims
        if isinstance(input_doc, dict) and input_doc.get("path"):
            facet_map["input_document"] = str(input_doc["path"])
        prop = facets.canonical_property(acceptance.get("metric"))
        if prop:
            facet_map["property"] = prop
        notes = []
        if missing_claims:
            notes.append(
                "target ClaimContract(s) absent from registry/claims: " + ", ".join(missing_claims)
            )
        if panel_status not in ("match", "absent"):
            notes.append(f"candidate panel {panel_rel} is {panel_status}")
        bad_inputs = [f"{i['path']} ({i['status']})" for i in inputs if i["status"] != "match"]
        if bad_inputs:
            notes.append("preregistration input(s) not verified: " + ", ".join(bad_inputs))
        resource = Resource(
            id=f"manifest:{NAME}:{cid}",
            kind="manifest",
            path=shown,
            facets=facet_map,
            certified=verified,
            certification=(
                "content_hash verifies (stdlib canonical JSON)"
                if verified
                else "content_hash mismatch"
            ),
            lineage={
                "sha256": state.file_hash(path),
                "content_hash": doc.get("content_hash"),
                "content_hash_verified": verified,
                "registry": registry_state,
                "candidate_panel": panel_lineage,
                "inputs": inputs,
            },
            note="; ".join(notes),
        )
        if cid in seen:
            state.result.errors.append(f"{shown}: duplicate CampaignManifest id {cid}")
        seen.add(cid)
        for claim_id in target_claims:
            if claim_id in claims:
                existing = claims[claim_id].facets.setdefault("campaigns", [])
                if cid not in existing:
                    existing.append(cid)
                    existing.sort()
        out.append(resource)
        state.add(resource)
    for cid in sorted(set(registry) - seen):
        state.result.errors.append(
            f"{CAMPAIGN_REGISTRY_FILE} lists {cid}, which has no file in {MANIFEST_DIR}"
        )
    return out


# ---------------------------------------------------------------------------
# Locked panels
# ---------------------------------------------------------------------------


def _panel_entries(doc: dict[str, Any]) -> tuple[int | None, list[dict[str, Any]]]:
    """(count, entries) for a lock's main array; (None, []) when it has none."""
    for key in PANEL_ENTRY_KEYS:
        value = doc.get(key)
        if isinstance(value, list):
            return len(value), [v for v in value if isinstance(v, dict)]
    classes = doc.get("classes")
    if isinstance(classes, list) and classes and all(isinstance(c, dict) for c in classes):
        entries = [e for c in classes for e in c.get("candidates") or [] if isinstance(e, dict)]
        if any(isinstance(c.get("candidates"), list) for c in classes):
            return len(entries), entries
    splits = doc.get("splits")
    if isinstance(splits, dict) and splits and all(isinstance(v, list) for v in splits.values()):
        return sum(len(v) for v in splits.values()), []
    lists = [
        (k, v)
        for k, v in sorted(doc.items())
        if isinstance(v, list) and v and all(isinstance(e, dict) for e in v)
    ]
    if lists:
        key, value = max(lists, key=lambda kv: (len(kv[1]), kv[0]))
        return len(value), value
    return None, []


def _panel_classes(doc: dict[str, Any]) -> tuple[list[str], str]:
    found: set[str] = set()
    basis = ""
    for item in doc.get("classes") or []:
        if isinstance(item, dict) and item.get("id"):
            cls = facets.classify_material(None, item.get("structure_type"), str(item["id"]))
            if cls:
                found.add(cls)
                basis = "classes[].id"
    quotas = doc.get("class_quotas")
    if isinstance(quotas, dict):
        for name in quotas:
            cls = facets.classify_material(None, None, str(name))
            if cls:
                found.add(cls)
                basis = "class_quotas"
    if not found and isinstance(doc.get("reference_provenance"), dict):
        text = json.dumps(doc["reference_provenance"], sort_keys=True).lower()
        for marker, cls in PANEL_DATASET_CLASSES:
            if marker in text and cls in facets.CLASSES:
                found.add(cls)
                basis = f"reference_provenance mentions {marker}"
    return sorted(found), basis


def _panel_properties(state: _Scan, shown: str, doc: dict[str, Any]) -> list[str]:
    names: list[str] = []
    for value in doc.get("intended_properties") or []:
        if isinstance(value, str):
            names.append(value)
    unit = doc.get("unit_definition")
    if isinstance(unit, dict):
        for value in unit.get("observables") or []:
            if isinstance(value, str):
                names.append(value)
    out = []
    for name in names:
        pid = facets.canonical_property(name)
        if pid is None:
            state.result.unmapped.append(f"{shown}:{name}")
        else:
            out.append(pid)
    return sorted(set(out))


def _required_theorems(doc: dict[str, Any]) -> list[str]:
    binding = doc.get("theory_binding")
    out: set[str] = set()
    if isinstance(binding, dict):
        for value in binding.values():
            if isinstance(value, dict):
                for name in value.get("required_theorems") or []:
                    if isinstance(name, str):
                        out.add(name)
    return sorted(out)


def _theory_paths(doc: dict[str, Any]) -> list[str]:
    binding = doc.get("theory_binding")
    out: set[str] = set()
    if isinstance(binding, dict):
        repo = binding.get("repository")
        prefix = f"{repo}:" if repo else ""
        if isinstance(binding.get("path"), str):
            out.add(prefix + binding["path"])
        for value in binding.values():
            if isinstance(value, dict) and isinstance(value.get("path"), str):
                out.add(prefix + value["path"])
    return sorted(out)


def _scan_panels(
    state: _Scan, manifests: list[Resource], declared: set[str]
) -> dict[str, Resource]:
    pinned_by: dict[str, list[tuple[str, str]]] = defaultdict(list)
    for m in manifests:
        panel = m.lineage.get("candidate_panel") or {}
        if panel.get("path"):
            pinned_by[str(panel["path"])].append(
                (m.facet_values("campaign_id")[0], str(panel.get("status")))
            )
    panels: dict[str, Resource] = {}
    by_panel_id: dict[str, list[Resource]] = defaultdict(list)
    for path in _walk(state.root / DATA_DIR, ".lock.json"):
        doc = state.read(path)
        shown = state.display(path)
        if not isinstance(doc, dict):
            if doc is not None:
                state.result.errors.append(f"{shown}: lock is not a JSON object")
            continue
        verdict, recorded = sidecar_status(path)
        if verdict == "match":
            certified, why = True, "sha256 sidecar matches"
        elif verdict == "absent":
            certified, why = False, "no sha256 sidecar"
        elif verdict == "mismatch":
            certified, why = False, "sidecar mismatch"
        else:
            certified, why = False, "sidecar unreadable"
        count, entries = _panel_entries(doc)
        classes, class_basis = _panel_classes(doc)
        materials = sorted(
            {str(e["formula"]) for e in entries if isinstance(e.get("formula"), str)}
        )
        facet_map: dict[str, Any] = {"path": shown, "family": "locked_panels"}
        if isinstance(doc.get("panel_id"), str):
            facet_map["panel_id"] = doc["panel_id"]
        if isinstance(doc.get("schema"), str):
            facet_map["schema"] = doc["schema"]
        if isinstance(doc.get("campaign_id"), str):
            facet_map["campaign_id"] = doc["campaign_id"]
        if classes:
            facet_map["class"] = classes
        if materials:
            facet_map["material"] = materials
        props = _panel_properties(state, shown, doc)
        measurement = doc.get("measurement") if isinstance(doc.get("measurement"), dict) else {}
        metric = measurement.get("metric") or measurement.get("primary_metric")
        if isinstance(metric, str):
            facet_map["metric"] = metric
            pid = facets.canonical_property(metric)
            if pid:
                props = sorted(set(props) | {pid})
        if props:
            facet_map["property"] = props
        pins = sorted(pinned_by.get(shown, []))
        if pins:
            facet_map["manifests"] = sorted({cid for cid, _ in pins})
        required: dict[str, str] = {}
        for key in ("materialized_panel_contract", "source_pool_contract"):
            contract = doc.get(key)
            if isinstance(contract, dict) and isinstance(contract.get("required_path"), str):
                target = state.inside(contract["required_path"])
                required[contract["required_path"]] = (
                    "present" if target is not None and target.is_file() else "missing"
                )
        if required:
            facet_map["requires"] = sorted(required)
            missing = sorted(p for p, s in required.items() if s == "missing")
            if missing:
                facet_map["missing_required"] = missing
        theorems = _required_theorems(doc)
        if theorems:
            facet_map["required_theorems"] = theorems
            if declared:
                absent = [t for t in theorems if t not in declared]
                if absent:
                    facet_map["missing_theorems"] = absent
        theory = _theory_paths(doc)
        if theory:
            facet_map["theory_binding"] = theory
        notes = []
        if pins and not certified:
            notes.append(
                "pinned by "
                + ", ".join(f"{cid} ({status})" for cid, status in pins)
                + " but has no verified sidecar"
            )
        if facet_map.get("missing_required"):
            notes.append("required lock(s) missing: " + ", ".join(facet_map["missing_required"]))
        if count is None:
            notes.append("no entry array (a selection contract, not a materialized panel)")
        resource = Resource(
            id=f"panel:{NAME}:{shown}",
            kind="panel",
            path=shown,
            facets=facet_map,
            certified=certified,
            certification=why,
            count=count,
            lineage={
                "sha256": state.file_hash(path),
                "sidecar": verdict,
                "sidecar_recorded": recorded,
                "manifest_pins": [{"campaign_id": c, "status": s} for c, s in pins],
                "required_paths": dict(sorted(required.items())),
                "class_basis": class_basis,
            },
            note="; ".join(notes),
        )
        panels[shown] = resource
        if "panel_id" in facet_map:
            by_panel_id[facet_map["panel_id"]].append(resource)
        state.add(resource)
    # A lock without its own provenance (a split of a panel) inherits the
    # class of a lock that declares the same panel_id.
    for group in by_panel_id.values():
        known = sorted({c for r in group for c in r.facet_values("class")})
        if not known:
            continue
        for r in group:
            if not r.facet_values("class"):
                r.facets["class"] = known
                r.lineage["class_basis"] = "shared panel_id"
    # A manifest covers the class of the panel it pins.
    for m in manifests:
        panel_path = m.facets.get("panel")
        if (
            isinstance(panel_path, str)
            and panel_path in panels
            and panels[panel_path].facet_values("class")
        ):
            m.facets["class"] = panels[panel_path].facet_values("class")
    return panels


# ---------------------------------------------------------------------------
# Literature hypotheses
# ---------------------------------------------------------------------------


def _string_list(doc: dict[str, Any], key: str) -> list[str]:
    return sorted({str(v) for v in doc.get(key) or [] if isinstance(v, str)})


def _scan_hypotheses(state: _Scan, manifests: list[Resource], panels: dict[str, Resource]) -> None:
    used_by: dict[str, set[str]] = defaultdict(set)
    for m in manifests:
        for item in m.lineage.get("inputs") or []:
            used_by[str(item.get("path"))].add(m.facet_values("campaign_id")[0])
    hyp_dir = state.root / HYPOTHESIS_DIR
    for path in sorted(hyp_dir.glob("*.json")) if hyp_dir.is_dir() else []:
        doc = state.read(path)
        shown = state.display(path)
        if not isinstance(doc, dict):
            if doc is not None:
                state.result.errors.append(f"{shown}: hypothesis is not a JSON object")
            continue
        hid = path.name[: -len(".json")]
        bindings = doc.get("bindings") if isinstance(doc.get("bindings"), dict) else {}
        experiment = (
            doc.get("proposedExperiment") if isinstance(doc.get("proposedExperiment"), dict) else {}
        )
        source = doc.get("source") if isinstance(doc.get("source"), dict) else {}
        readiness = str(doc.get("readiness", ""))
        grade = re.match(r"^(H|M|L)\b", readiness)
        reasons = []
        missing_fields = [k for k in HYPOTHESIS_REQUIRED if k not in doc]
        if missing_fields:
            reasons.append("missing field(s): " + ", ".join(missing_fields))
        if not any(source.get(k) for k in HYPOTHESIS_SOURCE_IDS):
            reasons.append("no source identifier")
        panel_rel = experiment.get("panel_ref")
        panel_lineage: dict[str, Any] = {}
        if isinstance(panel_rel, str) and panel_rel:
            target = state.inside(panel_rel)
            if target is None or not target.is_file():
                reasons.append(f"panel_ref missing: {panel_rel}")
                panel_lineage = {"path": panel_rel, "status": "missing"}
            else:
                verdict = sidecar_status(target)[0]
                panel_lineage = {"path": panel_rel, "status": "present", "sidecar": verdict}
                if verdict != "match":
                    reasons.append(f"panel_ref sidecar {verdict}: {panel_rel}")
        cells = experiment.get("estimated_cells")
        gpu_hours = experiment.get("estimated_gpu_hours")
        citation = (
            source.get("doi")
            or source.get("url")
            or source.get("arxiv_id")
            or source.get("openalex_id")
        )

        facet_map: dict[str, Any] = {
            "id": hid,
            "chains": _string_list(bindings, "chains"),
            "acceptance_tests": _string_list(bindings, "acceptanceTests"),
            "material_classes": _string_list(bindings, "materialClasses"),
            "error_types": _string_list(bindings, "errorTypes"),
            "predicate": str(experiment.get("predicate", "")),
            "metric": str(experiment.get("metric", "")),
            "readiness": grade.group(1) if grade else readiness,
            "status": str(doc.get("status", "")),
            "epistemic_marker": str(doc.get("epistemicMarker", "")),
            "confidence": str(doc.get("confidence", "")),
            "family": "literature_hypotheses",
        }
        if citation:
            facet_map["source"] = str(citation)[:SOURCE_MAX]
        if isinstance(panel_rel, str) and panel_rel:
            facet_map["panel"] = panel_rel
            if panel_rel in panels and panels[panel_rel].facet_values("class"):
                facet_map["class"] = panels[panel_rel].facet_values("class")
        if used_by.get(shown):
            facet_map["manifests"] = sorted(used_by[shown])
        prop = facets.canonical_property(experiment.get("metric"))
        if prop:
            facet_map["property"] = prop
        state.add(
            Resource(
                id=f"hypothesis:{NAME}:{hid}",
                kind="hypothesis",
                path=shown,
                facets=facet_map,
                certified=not reasons,
                certification="; ".join(reasons)
                if reasons
                else "well-formed; panel_ref pinned by a matching sidecar",
                count=int(cells)
                if isinstance(cells, int) and not isinstance(cells, bool)
                else None,
                lineage={
                    "sha256": state.file_hash(path),
                    "panel": panel_lineage,
                    "estimated_gpu_hours": gpu_hours,
                },
                note=f"estimated_gpu_hours={gpu_hours}" if gpu_hours is not None else "",
            )
        )


# ---------------------------------------------------------------------------
# Lean declarations
# ---------------------------------------------------------------------------


def strip_lean_trivia(source: str) -> tuple[str, bool]:
    """Blank out comments and string literals, keeping offsets and newlines.

    A Python port of ``stripLeanTrivia`` in lean-spec/scripts/generate-lean-count.mjs
    (nested ``/- -/`` blocks, ``--`` lines, strings and ``s!`` interpolated
    strings). Returns (code, ok); ok is False for an unterminated comment or string.
    """
    out: list[str] = []
    block = 0
    in_string = in_interp = in_interp_string = False
    depth = 0
    i = 0
    n = len(source)
    while i < n:
        ch = source[i]
        nxt = source[i + 1] if i + 1 < n else ""
        blank = "\n" if ch == "\n" else " "
        if block > 0:
            if ch == "/" and nxt == "-":
                block += 1
                out.append("  ")
                i += 2
                continue
            if ch == "-" and nxt == "/":
                block -= 1
                out.append("  ")
                i += 2
                continue
            out.append(blank)
        elif in_interp:
            if depth == 0:
                if ch == "\\":
                    out.append("  ")
                    i += 2
                    continue
                if ch == '"':
                    in_interp = False
                    out.append(" ")
                elif ch == "{":
                    depth = 1
                    out.append(" ")
                else:
                    out.append(blank)
            elif in_interp_string:
                if ch == "\\":
                    out.append("  ")
                    i += 2
                    continue
                if ch == '"':
                    in_interp_string = False
                    out.append(" ")
                else:
                    out.append(blank)
            elif ch == "-" and nxt == "-":
                end = source.find("\n", i)
                if end == -1:
                    out.append(" " * (n - i))
                    break
                out.append(" " * (end - i))
                i = end
                continue
            elif ch == "/" and nxt == "-":
                block = 1
                out.append("  ")
                i += 2
                continue
            elif ch == '"':
                in_interp_string = True
                out.append(" ")
            elif ch == "{":
                depth += 1
                out.append(" ")
            elif ch == "}":
                depth -= 1
                out.append(" ")
            else:
                out.append(ch)
        elif in_string:
            if ch == "\\":
                out.append("  ")
                i += 2
                continue
            if ch == '"':
                in_string = False
                out.append(" ")
            else:
                out.append(blank)
        elif ch == "-" and nxt == "-":
            end = source.find("\n", i)
            if end == -1:
                out.append(" " * (n - i))
                break
            out.append(" " * (end - i))
            i = end
            continue
        elif ch == "/" and nxt == "-":
            block = 1
            out.append("  ")
            i += 2
            continue
        elif ch == '"':
            if i >= 2 and source[i - 2 : i] == "s!":
                in_interp = True
            else:
                in_string = True
            out.append(" ")
        else:
            out.append(ch)
        i += 1
    ok = not (block or in_string or in_interp or in_interp_string)
    return "".join(out), ok


# The count script's declaration rule (theorem/lemma only), for the inventory recount.
COUNT_DECL_RE = re.compile(
    r"^[ \t]*(?:@\[[^\n]*\][ \t]*)*(?:(?:private|protected|noncomputable|unsafe)[ \t]+)*(?:theorem|lemma)\b",
    re.MULTILINE | re.ASCII,
)
COUNT_SORRY_RE = re.compile(r"\bsorry\b", re.ASCII)
# check_no_sorry.sh: a sorry token not preceded or followed by an identifier character.
SORRY_RE = re.compile(r"(?<![A-Za-z0-9_'])sorry(?![A-Za-z0-9_'])")
# The ``admit`` tactic is a synonym for sorry. A constructor of that name
# (``| admit`` in an inductive, ``.admit`` / ``X.admit`` in terms) is not.
ADMIT_RE = re.compile(r"(?<![.A-Za-z0-9_'])admit(?![A-Za-z0-9_'])")


def _admits(code: str) -> int:
    count = 0
    for m in ADMIT_RE.finditer(code):
        line_start = code.rfind("\n", 0, m.start()) + 1
        if code[line_start : m.start()].rstrip().endswith("|"):
            continue
        count += 1
    return count

_MODIFIERS = r"(?:(?:private|protected|noncomputable|unsafe|partial|nonrec|scoped|local)[ \t]+)*"
DECL_RE = re.compile(
    r"^[ \t]*(?:@\[[^\n]*?\][ \t]*)*"
    + _MODIFIERS
    + r"(?P<kind>theorem|lemma|def|abbrev|structure|inductive|class[ \t]+inductive|class|instance|opaque|axiom)\b"
    r"(?P<rest>[^\n]*)",
    re.MULTILINE,
)
SCOPE_RE = re.compile(
    r"^[ \t]*(?:(?P<open>namespace|section|noncomputable[ \t]+section|mutual)|(?P<end>end))\b[ \t]*(?P<name>[^\s]*)",
    re.MULTILINE,
)
EXAMPLE_RE = re.compile(r"^[ \t]*(?:@\[[^\n]*?\][ \t]*)*" + _MODIFIERS + r"example\b", re.MULTILINE)
NAME_RE = re.compile(r"[^\s:(){}\[\]⦃⦄,]+")
INSTANCE_PRIORITY_RE = re.compile(r"^\s*\(\s*priority\s*:=[^)]*\)")
INVENTORY_ENTRY_RE = re.compile(
    r'moduleName\s*:=\s*"(?P<module>[^"]+)"\s*,\s*declarationName\s*:=\s*"(?P<decl>[^"]+)"'
    r"[^{}]*?epistemicGrade\s*:=\s*\.(?P<grade>[A-Za-z_][A-Za-z0-9_]*)"
    r"[^{}]*?contractId\s*:=\s*(?P<contract>none|some\s*\"[^\"]*\"|\"[^\"]*\")"
)


@dataclass
class Declaration:
    kind: str
    name: str
    fqn: str
    line: int
    sorry: bool


def parse_declarations(code: str) -> tuple[list[Declaration], int]:
    """Named declarations in trivia-stripped Lean code, with namespace-qualified names.

    Returns (declarations, sorry tokens outside any declaration region). A
    declaration's region runs to the next declaration, ``example`` or scope
    command. Anonymous instances are skipped.
    """
    events: list[tuple[int, str, re.Match[str]]] = []
    for m in DECL_RE.finditer(code):
        events.append((m.start(), "decl", m))
    for m in SCOPE_RE.finditer(code):
        events.append((m.start(), "scope", m))
    for m in EXAMPLE_RE.finditer(code):
        events.append((m.start(), "example", m))
    events.sort(key=lambda e: (e[0], e[1]))
    stack: list[tuple[str, str]] = []  # (kind, component); namespaces contribute components
    decls: list[Declaration] = []
    starts = [e[0] for e in events]
    stray_sorry = 0
    if events:
        stray_sorry += len(SORRY_RE.findall(code[: events[0][0]]))
    for index, (pos, kind, m) in enumerate(events):
        end = starts[index + 1] if index + 1 < len(events) else len(code)
        region = code[pos:end]
        if kind == "scope":
            name = m.group("name") or ""
            if m.group("open"):
                opener = re.sub(r"\s+", " ", m.group("open"))
                if opener == "namespace":
                    for part in [p for p in name.split(".") if p]:
                        stack.append(("ns", part))
                elif opener == "mutual":
                    stack.append(("mutual", ""))
                else:
                    parts = [p for p in name.split(".") if p] or [""]
                    for part in parts:
                        stack.append(("sec", part))
            else:
                pops = len([p for p in name.split(".") if p]) or 1
                for _ in range(min(pops, len(stack))):
                    stack.pop()
            stray_sorry += len(SORRY_RE.findall(region))
            continue
        if kind == "example":
            stray_sorry += len(SORRY_RE.findall(region))
            continue
        decl_kind = re.sub(r"\s+", " ", m.group("kind"))
        rest = m.group("rest")
        if decl_kind == "instance":
            rest = INSTANCE_PRIORITY_RE.sub("", rest)
            stripped = rest.lstrip()
            if not stripped or stripped[0] in ":([{⦃":
                continue
        token = NAME_RE.match(rest.lstrip())
        if token is None:
            continue
        name = token.group(0).rstrip(".")
        if not name or name in ("where", ":="):
            continue
        if name.startswith("_root_."):
            name = fqn = name[len("_root_.") :]
        else:
            prefix = ".".join(part for k, part in stack if k == "ns")
            fqn = f"{prefix}.{name}" if prefix else name
        line = code.count("\n", 0, pos) + 1
        decls.append(Declaration(decl_kind, name, fqn, line, bool(SORRY_RE.search(region))))
    if not events:
        stray_sorry = len(SORRY_RE.findall(code))
    return decls, stray_sorry


def _lean_files(base: Path) -> list[Path]:
    # Mirrors generate-lean-count.mjs: only .lake and packages trees are excluded.
    return _walk(base, ".lean", skip_hidden=False)


def _lean_module(rel_to_spec: str) -> str:
    return rel_to_spec[: -len(".lean")].replace("/", ".")


@dataclass
class _GradeInventory:
    grades: dict[tuple[str, str], tuple[str, str | None]] = field(default_factory=dict)
    entries: int = 0
    duplicates: list[str] = field(default_factory=list)
    readable: bool = False


def _inventory_grades(state: _Scan) -> _GradeInventory:
    """EpistemicGrade labels from Registry.lean ``theoremInventory``, keyed by (module, declaration)."""
    inventory = _GradeInventory()
    path = state.root / LEAN_REGISTRY_FILE
    if not path.is_file():
        return inventory
    try:
        raw = path.read_bytes().decode("utf-8", errors="replace")
    except OSError as exc:
        state.result.errors.append(f"{LEAN_REGISTRY_FILE}: {exc}")
        return inventory
    # Strings are blanked by the stripper (offsets are kept), so the list is
    # located in the stripped code and its entries are read from the raw text.
    code, ok = strip_lean_trivia(raw)
    head = re.search(r"def\s+theoremInventory\s*:\s*List\s+TheoremInventoryEntry\s*:=\s*\[", code)
    if not ok or head is None:
        state.result.errors.append(f"{LEAN_REGISTRY_FILE}: cannot locate theoremInventory")
        return inventory
    depth = 1
    i = head.end()
    while i < len(code) and depth > 0:
        if code[i] == "[":
            depth += 1
        elif code[i] == "]":
            depth -= 1
        i += 1
    seen: set[tuple[str, str]] = set()
    for m in INVENTORY_ENTRY_RE.finditer(raw[head.end() : i]):
        key = (m.group("module"), m.group("decl"))
        inventory.entries += 1
        if key in seen:
            inventory.duplicates.append(f"{key[0]}.{key[1]}")
        seen.add(key)
        contract = m.group("contract")
        cid = None if contract == "none" else re.sub(r'^(some\s*)?"|"$', "", contract)
        inventory.grades[key] = (m.group("grade"), cid)
    inventory.readable = True
    inventory.duplicates.sort()
    return inventory


def _scan_formal(state: _Scan) -> set[str]:
    spec = state.root / LEAN_DIR
    declared: set[str] = set()
    if not spec.is_dir():
        state.result.errors.append(f"missing {LEAN_DIR}: no formal resources")
        return declared
    inventory = _inventory_grades(state)
    grades = inventory.grades
    matched_inventory: set[tuple[str, str]] = set()
    for path in _lean_files(spec):
        shown = state.display(path)
        state.result.scanned.append(shown)
        try:
            source = path.read_bytes().decode("utf-8", errors="replace")
        except OSError as exc:
            state.result.errors.append(f"{shown}: {exc}")
            continue
        code, ok = strip_lean_trivia(source)
        if not ok:
            state.result.errors.append(
                f"{shown}: unterminated Lean comment or string; declarations not read"
            )
            continue
        rel = path.relative_to(spec).as_posix()
        module = _lean_module(rel)
        decls, stray = parse_declarations(code)
        # A theorem may use a sorry'd or admitted lemma from the same file;
        # without a dependency analysis, every declaration there is held.
        file_sorry = stray or any(d.sorry for d in decls) or _admits(code)
        digest = state.file_hash(path)
        for d in decls:
            names = sorted({d.name, d.fqn})
            declared.update(names)
            facet_map: dict[str, Any] = {
                "declaration": names,
                "decl_kind": d.kind,
                "module": shown,
                "lean_module": module,
                "library": module.split(".")[0],
                "family": "lean_spec",
            }
            short = d.name.split(".")[-1]
            grade = grades.get((module, d.name)) or grades.get((module, short))
            if grade is not None:
                matched_inventory.add(
                    (module, d.name) if (module, d.name) in grades else (module, short)
                )
                facet_map["epistemic_grade"] = grade[0]
                if grade[1]:
                    facet_map["contract_id"] = grade[1]
            if d.sorry:
                certified, why = False, "contains sorry"
            elif d.kind == "axiom":
                certified, why = False, "axiom: unproven by definition"
            elif file_sorry:
                certified, why = False, "file contains sorry or admit"
            else:
                certified, why = True, "no active sorry or admit token in the file (same-file check; cross-file use needs a lake build)"
            state.add(
                Resource(
                    id=f"formal:{NAME}:{module}:{d.fqn}",
                    kind="formal",
                    path=shown,
                    facets=facet_map,
                    certified=certified,
                    certification=why,
                    lineage={"sha256": digest, "line": d.line},
                )
            )
    unresolved = sorted(f"{module}.{decl}" for module, decl in set(grades) - matched_inventory)
    for name in unresolved:
        state.result.unmapped.append(f"unresolved:{LEAN_REGISTRY_FILE}:{name}")
    if inventory.readable:
        _emit_grade_inventory(state, inventory, unresolved)
    _scan_inventory(state, spec)
    return declared


def _emit_grade_inventory(state: _Scan, inventory: _GradeInventory, unresolved: list[str]) -> None:
    """One resource for the hand-maintained grade registry: every entry must name a real declaration."""
    path = state.root / LEAN_REGISTRY_FILE
    by_grade: dict[str, int] = defaultdict(int)
    for grade, _contract in inventory.grades.values():
        by_grade[grade] += 1
    reasons = []
    if unresolved:
        reasons.append(
            f"{len(unresolved)} theoremInventory entr{'y' if len(unresolved) == 1 else 'ies'} name no declaration"
        )
    if inventory.duplicates:
        reasons.append("duplicate entries: " + ", ".join(inventory.duplicates))
    state.add(
        Resource(
            id=f"formal:{NAME}:grade-inventory",
            kind="formal",
            path=state.display(path),
            facets={"inventory": "theoremInventory", "family": "lean_spec"},
            certified=not reasons,
            certification="; ".join(reasons)
            if reasons
            else "every entry names a declaration in lean-spec",
            count=inventory.entries,
            lineage={
                "sha256": state.file_hash(path),
                "entries": inventory.entries,
                "unique": len(inventory.grades),
                "by_grade": dict(sorted(by_grade.items())),
                "unresolved": unresolved,
                "duplicates": inventory.duplicates,
            },
            note="EpistemicGrade labels assigned by hand; a grade is a label, not a proof of physics",
        )
    )


def _scan_inventory(state: _Scan, spec: Path) -> None:
    path = state.root / LEAN_COUNT_FILE
    if not path.is_file():
        state.result.errors.append(f"missing {LEAN_COUNT_FILE}: no formal inventory")
        return
    doc = state.read(path)
    if not isinstance(doc, dict):
        return
    target = spec / LEAN_COUNT_TARGET
    files = (
        [spec / f"{LEAN_COUNT_TARGET}.lean"]
        if (spec / f"{LEAN_COUNT_TARGET}.lean").is_file()
        else []
    )
    files += _lean_files(target)
    files = sorted(set(files), key=lambda p: p.relative_to(spec).as_posix())
    digest = hashlib.sha256()
    count = 0
    sorry = 0
    parse_ok = True
    for f in files:
        raw = f.read_bytes()
        rel = f.relative_to(spec).as_posix()
        digest.update(rel.encode("utf-8") + b"\0" + raw + b"\0")
        code, ok = strip_lean_trivia(raw.decode("utf-8", errors="replace"))
        parse_ok = parse_ok and ok
        count += len(COUNT_DECL_RE.findall(code))
        sorry += len(COUNT_SORRY_RE.findall(code))
    source_sha = digest.hexdigest()
    reasons = []
    if doc.get("zero_sorry") is not True:
        reasons.append("theorem-count.json does not record zero_sorry")
    if sorry:
        reasons.append(f"{sorry} active sorry token(s) in {LEAN_COUNT_TARGET}")
    if not parse_ok:
        reasons.append("unterminated Lean comment or string in the counted sources")
    if doc.get("count") != count:
        reasons.append(
            f"stale: recount gives {count} theorem/lemma declarations, file records {doc.get('count')}"
        )
    if doc.get("modules") != len(files):
        reasons.append(
            f"stale: recount gives {len(files)} modules, file records {doc.get('modules')}"
        )
    if doc.get("source_sha256") != source_sha:
        reasons.append("stale: source_sha256 does not match the current Lean sources")
    recorded = doc.get("count")
    state.add(
        Resource(
            id=f"formal:{NAME}:inventory",
            kind="formal",
            path=state.display(path),
            facets={
                "inventory": "theorem-count",
                "zero_sorry": str(doc.get("zero_sorry")).lower(),
                "counted_at": str(doc.get("counted_at", "")),
                "family": "lean_spec",
            },
            certified=not reasons,
            certification="; ".join(reasons)
            if reasons
            else "recount reproduces count, modules and source_sha256",
            count=int(recorded)
            if isinstance(recorded, int) and not isinstance(recorded, bool)
            else None,
            lineage={
                "sha256": state.file_hash(path),
                "recorded": {
                    "count": doc.get("count"),
                    "modules": doc.get("modules"),
                    "source_sha256": doc.get("source_sha256"),
                },
                "recount": {
                    "count": count,
                    "modules": len(files),
                    "source_sha256": source_sha,
                    "sorry": sorry,
                },
            },
            note="theorem/lemma declarations in lean-spec/OpenDistillationFactory (vendored packages excluded)",
        )
    )
