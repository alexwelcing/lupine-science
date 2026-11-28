"""Resolve one typed requirement against the catalog and the input roots.

Every resolver returns a :class:`RequirementResult` with one of five
statuses (see :mod:`tools.solvability.model`). The rules are fail-closed:

* a resource that exists but is not certified (no citation, no sidecar, a
  hash that no longer matches, a mock-only calculator) yields
  ``uncertified`` and does not satisfy the requirement;
* a requirement that points into a root this run was not given yields
  ``unverified``, never ``unmet``;
* an owner decision or a spend above the autonomy limit yields
  ``needs_approval``, never ``met``.
"""

from __future__ import annotations

import fnmatch
import re
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from . import facets as F
from .catalog import Catalog
from .lineage import count_items, sidecar_status
from .model import (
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
from .sources import SourceSet

LICENSE_ORDER = {"anti-correlated": 0, "descriptive": 1, "licensed": 2}


@dataclass
class Context:
    catalog: Catalog
    sources: SourceSet
    policy: dict[str, Any]


def _listify(value: Any) -> list[str]:
    if value is None:
        return []
    if isinstance(value, (list, tuple)):
        return [str(v) for v in value]
    return [str(value)]


def _result(
    req: Requirement,
    status: str,
    detail: str,
    evidence: list[str] | None = None,
    default: Remediation | None = None,
    cost_usd: float | None = None,
) -> RequirementResult:
    remediation = req.remediation or default
    return RequirementResult(
        requirement=req,
        status=status,
        detail=detail,
        evidence=evidence or [],
        remediation=remediation if status != MET else None,
        cost_usd=cost_usd,
    )


def _unverified_root(req: Requirement, root: str) -> RequirementResult:
    return _result(
        req,
        UNVERIFIED,
        f"needs the '{root}' root, which this run was not given",
        default=Remediation(
            action=f"Check out the '{root}' source and pass --extra-root {root}=<path> to verify.",
            kind="provenance_recovery",
            effort="S",
        ),
    )


# ---------------------------------------------------------------------------
# artifact
# ---------------------------------------------------------------------------


def resolve_artifact(req: Requirement, ctx: Context) -> RequirementResult:
    spec = req.spec
    root_name = str(spec.get("root", "rhizo"))
    base = ctx.sources.root(root_name)
    if base is None:
        return _unverified_root(req, root_name)
    paths: list[Path]
    shown: str
    if "glob" in spec:
        pattern = str(spec["glob"])
        paths = sorted(p for p in base.glob(pattern) if p.is_file())
        shown = pattern
        minimum = int(spec.get("min_matches", 1))
        if len(paths) < minimum:
            return _result(
                req,
                UNMET,
                f"{len(paths)} file(s) match {pattern}; needs at least {minimum}",
                default=Remediation(f"Create the files matching {pattern}.", "authoring", "M"),
            )
    else:
        rel = str(spec["path"])
        shown = rel
        target = base / rel
        if not target.exists():
            return _result(
                req,
                UNMET,
                f"missing {_prefix(root_name)}{rel}",
                default=Remediation(f"Create or recover {_prefix(root_name)}{rel}.", "authoring", "M"),
            )
        paths = [target] if target.is_file() else sorted(p for p in target.rglob("*") if p.is_file())
    evidence = [ctx.sources.display(p) for p in paths[:12]]

    for pattern_key, must in (("must_contain", True), ("must_not_contain", False)):
        if pattern_key in spec:
            regex = re.compile(str(spec[pattern_key]), re.MULTILINE)
            hits = [p for p in paths if p.is_file() and regex.search(_read_text(p))]
            if must and not hits:
                return _result(
                    req,
                    UNMET,
                    f"{shown} does not contain /{spec[pattern_key]}/",
                    evidence,
                    Remediation(f"Bring {shown} to the required state.", "authoring", "S"),
                )
            if not must and hits:
                return _result(
                    req,
                    UNMET,
                    f"{shown} still contains /{spec[pattern_key]}/",
                    evidence,
                    Remediation(f"Resolve the open item recorded in {shown}.", "authoring", "S"),
                )

    if "count" in spec:
        count_spec = spec["count"]
        target = paths[0]
        try:
            n = count_items(target, count_spec.get("pointer"))
        except (KeyError, ValueError, IndexError, OSError) as exc:
            return _result(
                req,
                UNMET,
                f"cannot count {count_spec.get('pointer', '')} in {shown}: {exc}",
                evidence,
                Remediation(f"Fix the structure of {shown}.", "authoring", "S"),
            )
        minimum = int(count_spec.get("min", 1))
        if n < minimum:
            return _result(
                req,
                UNMET,
                f"{shown} has {n} item(s) at {count_spec.get('pointer', '/')}; needs at least {minimum}",
                evidence,
                Remediation(f"Extend {shown} to at least {minimum} items.", "data_sourcing", "M"),
            )

    if spec.get("sidecar"):
        verdicts = {}
        for p in paths:
            verdicts[p] = sidecar_status(p)[0]
        bad = {ctx.sources.display(p): v for p, v in verdicts.items() if v != "match"}
        if bad:
            sample = ", ".join(f"{k} ({v})" for k, v in sorted(bad.items())[:3])
            return _result(
                req,
                UNCERTIFIED,
                f"sha256 sidecar not verified: {sample}",
                evidence,
                Remediation(
                    f"Review {shown} and pin it with a .sha256 sidecar (or re-mint it if the bytes drifted).",
                    "certification",
                    "S",
                ),
            )
        return _result(req, MET, f"{shown} present; sha256 sidecar matches", evidence)
    return _result(req, MET, f"{shown} present", evidence)


def _prefix(root: str) -> str:
    return "" if root == "rhizo" else f"{root}:"


def _read_text(path: Path) -> str:
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


# ---------------------------------------------------------------------------
# reference / prediction / bound
# ---------------------------------------------------------------------------


def _coverage_for_property(
    ctx: Context, kind: str, prop: str, spec: dict[str, Any]
) -> tuple[str, str, list[str]]:
    materials = _listify(spec.get("materials"))
    classes = _listify(spec.get("class"))
    models = [F.canonical_model(m) or m for m in _listify(spec.get("models"))]
    methods = _listify(spec.get("methods"))
    min_models = int(spec.get("min_models", len(models) if models else 1))
    min_materials = int(spec.get("min_materials", len(materials) if materials else 1))

    hits = ctx.catalog.query(
        kind,
        property=prop,
        material=materials or None,
        **{"class": classes or None},
        method=methods or None,
    )
    if models and kind in ("prediction", "bound"):
        hits = [r for r in hits if r.matches("model", models)]

    def covered(certified_only: bool) -> dict[str, set[str]]:
        per_material: dict[str, set[str]] = defaultdict(set)
        for r in hits:
            if certified_only and not r.certified:
                continue
            for m in r.facet_values("material") or ["*"]:
                if materials and m not in materials and m != "*":
                    continue
                per_material[m].update(r.facet_values("model") or ["reference"])
        return per_material

    def satisfied(per_material: dict[str, set[str]]) -> list[str]:
        need = min_models if kind in ("prediction", "bound") else 1
        return sorted(m for m, ms in per_material.items() if len(ms) >= need)

    good = satisfied(covered(True))
    loose = satisfied(covered(False))
    evidence = sorted({r.path for r in hits})
    if len(good) >= min_materials:
        return MET, f"{prop}: {len(good)} material(s) covered", evidence
    scope = f" of {', '.join(materials)}" if materials else (f" in {', '.join(classes)}" if classes else "")
    missing = [m for m in materials if m not in good] if materials else []
    miss_text = f"; missing {', '.join(missing[:8])}" + ("..." if len(missing) > 8 else "") if missing else ""
    model_text = f" with >= {min_models} model(s)" if kind in ("prediction", "bound") else ""
    if len(loose) >= min_materials:
        uncert = sorted({r.certification or "uncertified" for r in hits if not r.certified})
        return (
            UNCERTIFIED,
            f"{prop}: {len(loose)} material(s){scope}{model_text} found but not certified "
            f"({'; '.join(uncert[:2])}){miss_text}",
            evidence,
        )
    return (
        UNMET,
        f"{prop}: {len(good)} certified material(s){scope}{model_text}; needs {min_materials}{miss_text}",
        evidence,
    )


def resolve_data(req: Requirement, ctx: Context) -> RequirementResult:
    kind = req.kind
    props = _listify(req.spec.get("property"))
    canon = []
    for p in props:
        cp = F.canonical_property(p)
        if cp is None:
            return _result(req, UNMET, f"unknown property {p!r} (not in the facet vocabulary)")
        canon.append(cp)
    statuses, details, evidence = [], [], []
    for prop in canon:
        status, detail, ev = _coverage_for_property(ctx, kind, prop, req.spec)
        statuses.append(status)
        details.append(detail)
        evidence.extend(ev)
    if all(s == MET for s in statuses):
        status = MET
    elif all(s in (MET, UNCERTIFIED) for s in statuses):
        status = UNCERTIFIED
    else:
        status = UNMET
    defaults = {
        "reference": Remediation(
            "Source and cite reference values for the missing (property, material) pairs.",
            "data_sourcing",
            "M",
        ),
        "prediction": Remediation(
            "Run the statics cells for the missing (property, material, model) combinations.",
            "compute",
            "S",
        ),
        "bound": Remediation(
            "Bind the existing predictions to cited references (extend the binder's property map).",
            "ingestion",
            "S",
        ),
    }
    if status == UNCERTIFIED:
        defaults[kind] = Remediation(
            "Certify the found values: add per-value citations or replace kind 'other' sources.",
            "certification",
            "S",
        )
    return _result(req, status, "; ".join(details), evidence, defaults[kind])


# ---------------------------------------------------------------------------
# capability / model / gate / claim / manifest / formal
# ---------------------------------------------------------------------------


def resolve_capability(req: Requirement, ctx: Context) -> RequirementResult:
    cap = str(req.spec["capability"])
    hits = ctx.catalog.query("capability", capability=cap)
    structure = req.spec.get("structure")
    if structure:
        hits = [r for r in hits if not r.facet_values("structures") or r.matches("structures", structure)]
    evidence = sorted({r.path for r in hits})
    certified = [r for r in hits if r.certified]
    if certified:
        notes = "; ".join(sorted({r.note for r in certified if r.note})[:2])
        return _result(req, MET, f"{cap}{' for ' + str(structure) if structure else ''} available" + (f" ({notes})" if notes else ""), evidence)
    if hits:
        why = "; ".join(sorted({r.certification for r in hits if r.certification})[:2])
        return _result(
            req,
            UNCERTIFIED,
            f"{cap} exists but is not usable as evidence ({why})",
            evidence,
            Remediation(f"Make {cap} evidence-grade (remove the mock fallback or wire the backend).", "authoring", "M"),
        )
    return _result(
        req,
        UNMET,
        f"no calculator or compute lane provides {cap}" + (f" for {structure}" if structure else ""),
        default=Remediation(f"Implement and test a {cap} calculator.", "authoring", "L"),
    )


def resolve_model(req: Requirement, ctx: Context) -> RequirementResult:
    wanted = [F.canonical_model(m) or m for m in _listify(req.spec.get("model") or req.spec.get("models"))]
    feature = req.spec.get("feature")
    if feature:
        hits = ctx.catalog.query("model", features=str(feature))
        usable = [r for r in hits if r.certified]
        evidence = sorted({r.path for r in hits})
        if usable:
            names = ", ".join(sorted({v for r in usable for v in r.facet_values("model")}))
            return _result(req, MET, f"model(s) with {feature}: {names}", evidence)
        return _result(
            req,
            UNMET,
            f"no available model declares {feature}",
            evidence,
            Remediation(f"Add and lock a model with {feature} physics.", "access", "L"),
        )
    missing, blocked, evidence = [], [], []
    for model in wanted:
        hits = ctx.catalog.query("model", model=model)
        evidence.extend(r.path for r in hits)
        if not hits:
            missing.append(model)
        elif not any(r.certified for r in hits):
            blocked.append(f"{model} ({'; '.join(sorted({r.certification for r in hits if r.certification}))})")
    if missing:
        return _result(
            req,
            UNMET,
            "model(s) not in any backend catalog: " + ", ".join(missing),
            evidence,
            Remediation("Register the model in a backend catalog with a pinned artifact hash.", "authoring", "M"),
        )
    if blocked:
        return _result(
            req,
            UNMET,
            "model(s) not usable: " + "; ".join(blocked),
            evidence,
            Remediation("Obtain access to the gated checkpoint, then pin its hash.", "access", "S"),
        )
    return _result(req, MET, "available: " + ", ".join(wanted), evidence)


def resolve_gate(req: Requirement, ctx: Context) -> RequirementResult:
    spec = req.spec
    need = str(spec.get("need", "thresholds"))
    prop = F.canonical_property(spec.get("property")) or spec.get("property")
    cls = spec.get("class")
    hits = ctx.catalog.query("gate", gate_type=need, property=prop, **{"class": cls})
    evidence = sorted({r.path for r in hits})
    if need == "license":
        minimum = LICENSE_ORDER[str(spec.get("min_license", "licensed"))]
        best = max((LICENSE_ORDER.get(s, -1) for r in hits for s in r.facet_values("status")), default=-1)
        if best >= minimum:
            return _result(req, MET, f"gate license for {cls}/{prop} at required level", evidence)
        have = [s for r in hits for s in r.facet_values("status")]
        return _result(
            req,
            UNMET,
            f"gate license for {cls}/{prop} is {', '.join(have) or 'absent'}; needs {spec.get('min_license', 'licensed')}",
            evidence,
            Remediation(
                "Grow the out-of-sample reference-bound corpus to n >= 5 with |rho| >= 0.5, then re-derive licenses.",
                "data_sourcing",
                "M",
            ),
        )
    if hits:
        return _result(req, MET, f"{need} present for {cls}/{prop}", evidence)
    return _result(
        req,
        UNMET,
        f"no {need} for {cls}/{prop}",
        evidence,
        Remediation(f"Derive {need} for {cls}/{prop} (needs >= 5 materials in the class).", "compute", "M"),
    )


def resolve_claim(req: Requirement, ctx: Context) -> RequirementResult:
    claim_id = str(req.spec["claim_id"])
    hits = ctx.catalog.query("claim", claim_id=claim_id)
    if not hits:
        return _result(
            req,
            UNMET,
            f"ClaimContract {claim_id} does not exist",
            default=Remediation(f"Author ClaimContract {claim_id} in registry/claims/.", "authoring", "S"),
        )
    outcomes = _listify(req.spec.get("outcome_in"))
    have = sorted({o for r in hits for o in r.facet_values("outcome")})
    if outcomes and not set(have) & set(outcomes):
        return _result(
            req,
            UNMET,
            f"{claim_id} outcome is {', '.join(have)}; needs one of {', '.join(outcomes)}",
            [r.path for r in hits],
        )
    return _result(req, MET, f"{claim_id} present (outcome {', '.join(have) or 'n/a'})", [r.path for r in hits])


def resolve_manifest(req: Requirement, ctx: Context) -> RequirementResult:
    cid = str(req.spec["campaign_id"])
    hits = ctx.catalog.query("manifest", campaign_id=cid)
    if not hits:
        return _result(
            req,
            UNMET,
            f"no CampaignManifest {cid}",
            default=Remediation(f"Preregister CampaignManifest {cid} under campaigns/v1/.", "authoring", "M"),
        )
    evidence = [r.path for r in hits]
    if not any(r.certified for r in hits):
        why = "; ".join(sorted({r.certification for r in hits if r.certification}))
        return _result(
            req,
            UNCERTIFIED,
            f"{cid} present but not verified ({why})",
            evidence,
            Remediation(f"Re-canonicalize {cid} so its content_hash verifies.", "certification", "S"),
        )
    if req.spec.get("registered") and not any(r.matches("registered", "true") for r in hits):
        return _result(
            req,
            UNMET,
            f"{cid} exists but is not in registry/campaigns.v1.json",
            evidence,
            Remediation(f"Register {cid} (run tools/generate_assumptions.py after freezing).", "authoring", "S"),
        )
    return _result(req, MET, f"{cid} frozen and content hash verifies", evidence)


def resolve_formal(req: Requirement, ctx: Context) -> RequirementResult:
    names = _listify(req.spec.get("declaration") or req.spec.get("declarations"))
    found, missing, evidence = [], [], []
    for name in names:
        hits = ctx.catalog.query("formal", declaration=name)
        if hits:
            found.append(name)
            evidence.extend(r.path for r in hits)
        else:
            missing.append(name)
    if missing:
        return _result(
            req,
            UNMET,
            "Lean declaration(s) not found in lean-spec: " + ", ".join(missing),
            evidence,
            Remediation("Land the reviewed Lean declaration(s) in lean-spec with no sorry.", "formal", "M"),
        )
    return _result(req, MET, "Lean declaration(s) present: " + ", ".join(found), evidence)


# ---------------------------------------------------------------------------
# approval / compute
# ---------------------------------------------------------------------------


def resolve_approval(req: Requirement, ctx: Context) -> RequirementResult:
    record = req.spec.get("record")
    decision = str(req.spec.get("decision", "owner decision"))
    if record:
        sub = Requirement(id=req.id, kind="artifact", spec=record)
        res = resolve_artifact(sub, ctx)
        if res.status == MET:
            return _result(req, MET, f"recorded: {decision}", res.evidence)
    cost = req.spec.get("cost_usd")
    return _result(
        req,
        NEEDS_APPROVAL,
        f"awaiting: {decision}",
        default=Remediation(f"Owner decision: {decision}", "approval", "S", cost_usd=cost),
        cost_usd=cost,
    )


def compute_cost(spec: dict[str, Any], policy: dict[str, Any]) -> tuple[float, float]:
    """Return (usd, hours) for a compute requirement under the policy rates."""
    tier = policy["compute_tiers"][spec["tier"]]
    vcpu_hours = float(spec.get("vcpu_hours", 0) or 0)
    gpu_hours = float(spec.get("gpu_hours", 0) or 0)
    usd = vcpu_hours * float(tier.get("usd_per_vcpu_hour", 0)) + gpu_hours * float(
        tier.get("usd_per_gpu_hour", 0)
    )
    return usd, vcpu_hours + gpu_hours


def resolve_compute(req: Requirement, ctx: Context) -> RequirementResult:
    tiers = ctx.policy["compute_tiers"]
    tier_name = str(req.spec["tier"])
    if tier_name not in tiers:
        return _result(req, UNMET, f"unknown compute tier {tier_name!r}")
    tier = tiers[tier_name]
    usd, hours = compute_cost(req.spec, ctx.policy)
    desc = f"{tier_name}: ~{hours:g} h, ~${usd:,.2f}"
    memory = req.spec.get("memory_gb")
    if tier.get("available") is False:
        return _result(
            req,
            UNMET,
            f"{desc}; tier not available ({tier.get('basis', '')})",
            default=Remediation(f"Provision {tier_name} capacity.", "hardware", "L", cost_usd=usd, compute_hours=hours),
            cost_usd=usd,
        )
    if memory is not None and tier.get("max_memory_gb") is not None and float(memory) > float(tier["max_memory_gb"]):
        return _result(
            req,
            UNMET,
            f"{desc}; needs {memory} GB RAM, tier provides {tier['max_memory_gb']} GB",
            default=Remediation(
                "Run on a larger-memory machine or shard the job.", "hardware", "M", cost_usd=usd, compute_hours=hours
            ),
            cost_usd=usd,
        )
    if tier.get("available") is None:
        return _result(
            req,
            UNVERIFIED,
            f"{desc}; availability of {tier_name} cannot be checked from the repository ({tier.get('basis', '')})",
            default=Remediation(f"Confirm {tier_name} is available.", "hardware", "S", cost_usd=usd, compute_hours=hours),
            cost_usd=usd,
        )
    limit = float(ctx.policy.get("autonomy_limit_usd", 0))
    if usd > limit:
        return _result(
            req,
            NEEDS_APPROVAL,
            f"{desc}; above the ${limit:,.2f} autonomy limit",
            default=Remediation(
                f"Owner approves a ~${usd:,.2f} compute spend.", "approval", "S", cost_usd=usd, compute_hours=hours
            ),
            cost_usd=usd,
        )
    return _result(req, MET, desc, cost_usd=usd)


RESOLVERS = {
    "artifact": resolve_artifact,
    "reference": resolve_data,
    "prediction": resolve_data,
    "bound": resolve_data,
    "capability": resolve_capability,
    "model": resolve_model,
    "gate": resolve_gate,
    "claim": resolve_claim,
    "manifest": resolve_manifest,
    "formal": resolve_formal,
    "approval": resolve_approval,
    "compute": resolve_compute,
}


def resolve(req: Requirement, ctx: Context) -> RequirementResult:
    resolver = RESOLVERS.get(req.kind)
    if resolver is None:
        return _result(req, UNMET, f"unknown requirement kind {req.kind!r}")
    return resolver(req, ctx)


def glob_match(name: str, patterns: list[str]) -> bool:
    return any(fnmatch.fnmatch(name, p) for p in patterns)


__all__ = ["Context", "resolve", "compute_cost", "RESOLVERS", "Resource"]
