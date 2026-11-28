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
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from . import facets as F
from .catalog import Catalog
from .lineage import content_hash, count_items, load_json, resolve_pointer, sha256_file, sidecar_status
from .model import (
    EFFORT_RANK,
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
from .sources import ENGINE_OWNED, SourceSet, engine_owned, root_flag, root_flag_marker

LICENSE_ORDER = {"anti-correlated": 0, "descriptive": 1, "licensed": 2}


@dataclass
class Context:
    catalog: Catalog
    sources: SourceSet
    policy: dict[str, Any]
    # Results already resolved for the question being assessed, by
    # requirement id. A compute requirement's ``budget_from`` reads its
    # approval here (assess resolves approvals before compute).
    results: dict[str, RequirementResult] = field(default_factory=dict)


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
    override: bool = True,
) -> RequirementResult:
    """Build a result. The requirement's own remediation replaces ``default``
    unless ``override`` is False (a missing root needs the checkout step,
    whatever the author wrote for the missing work itself)."""
    remediation = (req.remediation if override else None) or default
    return RequirementResult(
        requirement=req,
        status=status,
        detail=detail,
        evidence=evidence or [],
        remediation=remediation if status != MET else None,
        cost_usd=cost_usd,
    )


_CLAUSE_SPLIT = re.compile(r";\s(?![^()]*\))")


def _first_clause(reason: str) -> str:
    """The first '; '-separated clause, never splitting inside parentheses."""
    return _CLAUSE_SPLIT.split(reason, maxsplit=1)[0]


def checkout_step(root: str) -> Remediation:
    """The engine's own step for a root this run was not given."""
    return Remediation(
        action=f"Check out the '{root}' source and pass {root_flag(root)} to verify.",
        kind="provenance_recovery",
        effort="S",
    )


def authored_checkout(req: Requirement, root: str) -> bool:
    """Whether the author's remediation already says how to supply the root
    (an access or recovery step naming its flag), so it can stand in for
    the generic checkout step and keep its detail (which bucket to mirror)."""
    rem = req.remediation
    return bool(
        rem and rem.kind in ("provenance_recovery", "access") and root_flag_marker(root) in rem.action
    )


def _unverified_root(req: Requirement, root: str) -> RequirementResult:
    """A requirement in a root this run was not given. The step is the
    checkout (assess lists the author's remediation after it, since the
    work it names may still be missing in that root)."""
    result = _result(
        req,
        UNVERIFIED,
        f"needs the '{root}' root, which this run was not given",
        default=req.remediation if authored_checkout(req, root) else checkout_step(root),
        override=False,
    )
    result.missing_root = root
    return result


def _engine_owned(base: Path, path: Path) -> bool:
    try:
        rel = path.relative_to(base).as_posix()
    except ValueError:
        return False
    return engine_owned(rel)


def _climbs(pattern: str) -> bool:
    """Whether a path or glob has a '..' component (or is absolute), which
    could step around the root or the ENGINE_OWNED guard."""
    parts = pattern.replace("\\", "/").split("/")
    return pattern.startswith(("/", "\\")) or ".." in parts


# ---------------------------------------------------------------------------
# artifact
# ---------------------------------------------------------------------------


def resolve_artifact(req: Requirement, ctx: Context) -> RequirementResult:
    spec = req.spec
    root_name = str(spec.get("root", "rhizo"))
    climbing = [s for s in (_listify(spec["glob"]) if "glob" in spec else [str(spec["path"])]) if _climbs(s)]
    if climbing:
        return _result(
            req,
            UNMET,
            f"malformed artifact requirement: {climbing[0]} climbs out of its root ('..' or an absolute path)",
            default=Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
        )
    base = ctx.sources.root(root_name)
    if base is None:
        return _unverified_root(req, root_name)
    paths: list[Path]
    shown: str
    if "glob" in spec:
        # A list of globs is any-of: the union of their matches.
        patterns = _listify(spec["glob"])
        guard = root_name == "rhizo"
        paths = sorted(
            {p for pattern in patterns for p in base.glob(pattern)
             if p.is_file() and not (guard and _engine_owned(base, p))}
        )
        if spec.get("sidecar"):
            paths = [p for p in paths if not p.name.endswith(".sha256")]
        shown = " or ".join(patterns)
        minimum = int(spec.get("min_matches", 1))
        if len(paths) < minimum:
            return _result(
                req,
                UNMET,
                f"{len(paths)} file(s) match {shown}; needs at least {minimum}",
                default=Remediation(f"Create the files matching {shown}.", "authoring", "M"),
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
        if target.is_file():
            paths = [target]
        else:
            # A directory named outside the engine's own tree never lists the
            # engine's files (see ENGINE_OWNED).
            guard = root_name == "rhizo" and not _engine_owned(base, target / "_")
            paths = sorted(
                p for p in target.rglob("*") if p.is_file() and not (guard and _engine_owned(base, p))
            )
        if spec.get("sidecar") and not target.is_file():
            paths = [p for p in paths if not p.name.endswith(".sha256")]
    evidence = [ctx.sources.display(p) for p in paths[:12]]
    if not paths and ("count" in spec or spec.get("sidecar") or spec.get("pins")):
        return _result(
            req,
            UNMET,
            f"{shown} holds no file to {'count' if 'count' in spec else 'verify'}",
            default=Remediation(f"Create the files under {_prefix(root_name)}{shown}.", "authoring", "M"),
        )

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
                f"cannot count {count_spec.get('pointer', '')} in {shown}: {_safe_text(exc, ctx)}",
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

    if spec.get("pins"):
        pinned = _check_pins(req, ctx, paths, root_name, shown, evidence)
        if pinned is not None:
            return pinned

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


def _bare_hash(value: Any) -> str:
    text = str(value or "").strip().lower()
    return text.removeprefix("sha256:")


def _escapes(base: Path, rel: str) -> bool:
    """True when a data-supplied path is absolute, a URL, or climbs out of its root."""
    if not rel or rel.startswith(("/", "~", "\\")) or "://" in rel or re.match(r"^[A-Za-z]:[/\\]", rel):
        return True
    if any(part == ".." for part in re.split(r"[/\\]", rel)):
        return True
    try:
        (base / rel).resolve().relative_to(base.resolve())
    except ValueError:
        return True
    return False


def _compare_pin(base: Path, pin_root: str, rel: str, recorded: Any, shown_doc: str, drifted: list[str]) -> None:
    target = base / rel
    if not target.is_file():
        drifted.append(f"{shown_doc} -> {_prefix(pin_root)}{rel} (file missing)")
        return
    actual = _bare_hash(sha256_file(target))
    if _bare_hash(recorded) != actual:
        drifted.append(
            f"{shown_doc} -> {_prefix(pin_root)}{rel} (records {_bare_hash(recorded)[:8]}, file is {actual[:8]})"
        )


def _check_pins(
    req: Requirement, ctx: Context, paths: list[Path], root_name: str, shown: str, evidence: list[str]
) -> RequirementResult | None:
    """Check recorded hash pins against the bytes of the files they name.

    Each pin is ``{"hash_pointer": ..., "path_pointer": ...}`` (both JSON
    pointers into the matched file) or ``{"hash_pointer": ..., "path": ...}``
    (a fixed path), with an optional ``path_root``. With ``"each": <pointer>``
    the two pointers are relative to every element of the array there (for
    example every entry of an EvidenceBundle's ``/evidence_refs``). Returns
    None when every pin in every matched file holds.
    """
    pins = req.spec["pins"]
    if isinstance(pins, dict):
        pins = [pins]
    if not isinstance(pins, list) or not all(isinstance(p, dict) for p in pins):
        return _result(
            req,
            UNMET,
            "malformed pins: expected a list of objects",
            evidence,
            Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
        )
    drifted: list[str] = []
    broken: list[str] = []
    docs: list[tuple[str, Any]] = []
    for doc_path in paths:
        shown_doc = ctx.sources.display(doc_path)
        try:
            docs.append((shown_doc, load_json(doc_path)))
        except (OSError, ValueError) as exc:
            broken.append(f"{shown_doc}: not JSON ({_safe_text(exc, ctx)})")
    # Immutable records are fixed by superseding them, so a record that a
    # later one supersedes no longer has to hold its pins.
    # Only a successor whose own content address verifies may retire a
    # record; a hand-written successor could otherwise hide a drifted pin.
    skip = req.spec.get("skip_superseded")
    superseded: set[str] = set()
    if isinstance(skip, dict):
        id_ptr = str(skip.get("id_pointer", "/id"))
        id_key = id_ptr[1:] if id_ptr.count("/") == 1 else None
        for shown_doc, doc in docs:
            try:
                ids = resolve_pointer(doc, str(skip.get("supersedes_pointer", "/supersedes")))
            except (KeyError, IndexError, TypeError, ValueError):
                continue
            if not isinstance(ids, list) or not ids:
                continue
            try:
                own = str(resolve_pointer(doc, id_ptr))
            except (KeyError, IndexError, TypeError, ValueError):
                own = ""
            if id_key is None or not own or content_hash(doc, drop=id_key) != own:
                broken.append(f"{shown_doc}: supersedes records but its own {id_ptr} does not verify")
                continue
            superseded.update(str(i) for i in ids)
    for shown_doc, doc in docs:
        if superseded:
            try:
                own_id = str(resolve_pointer(doc, str(skip.get("id_pointer", "/id"))))
            except (KeyError, IndexError, TypeError, ValueError):
                own_id = ""
            if own_id in superseded:
                continue
        for pin in pins:
            pin_root = str(pin.get("path_root", root_name))
            base = ctx.sources.root(pin_root)
            if base is None:
                return _unverified_root(req, pin_root)
            if "each" in pin:
                try:
                    items = resolve_pointer(doc, str(pin["each"]))
                except (KeyError, IndexError, TypeError, ValueError):
                    items = None
                if not isinstance(items, list):
                    broken.append(f"{shown_doc}: no array at {pin['each']}")
                    continue
                scopes = items
            else:
                scopes = [doc]
            for scope in scopes:
                try:
                    recorded = resolve_pointer(scope, str(pin["hash_pointer"]))
                    rel = str(pin["path"]) if "path" in pin else str(resolve_pointer(scope, str(pin["path_pointer"])))
                except (KeyError, IndexError, TypeError, ValueError):
                    broken.append(f"{shown_doc}: no pin at {pin.get('hash_pointer')}")
                    continue
                if _escapes(base, rel):
                    broken.append(f"{shown_doc}: pin path escapes the {pin_root} root")
                    continue
                _compare_pin(base, pin_root, rel, recorded, shown_doc, drifted)
    if broken:
        return _result(
            req,
            UNMET,
            "hash pin unreadable: " + "; ".join(broken[:3]),
            evidence,
            Remediation(f"Fix the pin pointers for {shown}.", "authoring", "S"),
        )
    if drifted:
        more = f" (+{len(drifted) - 4} more)" if len(drifted) > 4 else ""
        return _result(
            req,
            UNCERTIFIED,
            f"{len(drifted)} hash pin(s) do not match the current bytes: " + "; ".join(drifted[:4]) + more,
            evidence,
            Remediation(
                "Re-pin through the sanctioned path (a superseding record) or restore the recorded bytes.",
                "certification",
                "S",
            ),
        )
    return None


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
    excluded = _excluded_materials(ctx, spec)
    if excluded:
        hits = [r for r in hits if not set(r.facet_values("material")) & excluded]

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
    uncertified_only = [m for m in materials if m in loose and m not in good] if materials else []
    absent = [m for m in materials if m not in loose] if materials else []

    def _names(items: list[str]) -> str:
        return ", ".join(items[:8]) + ("..." if len(items) > 8 else "")

    miss_text = ""
    if uncertified_only:
        miss_text += f"; uncertified only: {_names(uncertified_only)}"
    if absent:
        miss_text += f"; missing {_names(absent)}"
    model_text = f" with >= {min_models} model(s)" if kind in ("prediction", "bound") else ""
    if excluded:
        scope += f" outside {len(excluded)} excluded material(s)"
    if len(loose) >= min_materials:
        # Reasons come from the uncertified rows of the materials that are
        # still short, not from rows of materials other rows already cover.
        short = set(uncertified_only) if materials else set(loose) - set(good)
        blocking = [
            r for r in hits
            if not r.certified and (set(r.facet_values("material") or ["*"]) & (short | {"*"}))
        ] or [r for r in hits if not r.certified]
        # One entry per distinct leading reason, so a shared prefix is not repeated.
        uncert = sorted({_first_clause(r.certification or "uncertified") for r in blocking})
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


class SpecError(ValueError):
    """A requirement spec that cannot be applied as written."""


def _excluded_materials(ctx: Context, spec: dict[str, Any]) -> set[str]:
    """Materials named by the files in ``exclude_materials_of`` (e.g. prior panels).

    A file's materials are the material facets of every catalog resource read
    from it. A listed file that is missing, or that no adapter catalogs,
    cannot be applied, so the requirement fails closed (SpecError -> unmet).
    """
    files = _listify(spec.get("exclude_materials_of"))
    if not files:
        return set()
    rhizo = ctx.sources.root("rhizo")
    out: set[str] = set()
    for rel in files:
        if rhizo is not None and not (rhizo / rel).is_file():
            raise SpecError(f"exclude_materials_of names {rel}, which does not exist")
        named = {
            m for kind in ("reference", "panel", "prediction")
            for r in ctx.catalog.by_kind.get(kind, []) if r.path == rel
            for m in r.facet_values("material")
        }
        if not named:
            raise SpecError(f"exclude_materials_of: no cataloged materials for {rel}, so the exclusion cannot be applied")
        out |= named
    return out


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
    wanted = [F.canonical_property(p) or p for p in _listify(req.spec.get("property"))]
    if wanted:
        lacking = [r for r in hits if not set(wanted) <= set(r.facet_values("properties"))]
        hits = [r for r in hits if set(wanted) <= set(r.facet_values("properties"))]
        if not hits and lacking:
            have = sorted({v for r in lacking for v in r.facet_values("properties")})
            return _result(
                req,
                UNMET,
                f"{cap} exists but produces {', '.join(have) or 'no listed property'}, not {', '.join(wanted)}",
                sorted({r.path for r in lacking}),
                Remediation(f"Extend {cap} to produce {', '.join(wanted)}, with tests.", "authoring", "M"),
            )
    scope = (f" for {structure}" if structure else "") + (f" producing {', '.join(wanted)}" if wanted else "")
    evidence = sorted({r.path for r in hits})
    certified = [r for r in hits if r.certified]
    if certified:
        notes = "; ".join(sorted({r.note for r in certified if r.note})[:2])
        return _result(req, MET, f"{cap}{scope} available" + (f" ({notes})" if notes else ""), evidence)
    if hits:
        reasons = sorted({r.certification for r in hits if r.certification})
        why = "; ".join(reasons[:2])
        return _result(
            req,
            UNCERTIFIED,
            f"{cap} exists but is not usable as evidence ({why})",
            evidence,
            _capability_fix(cap, hits),
        )
    return _result(
        req,
        UNMET,
        f"no calculator or compute lane provides {cap}{scope}",
        default=Remediation(f"Implement and test a {cap} calculator.", "authoring", "L"),
    )


# Why a capability is not evidence-grade -> the step that fixes it.
_CAPABILITY_FIXES: tuple[tuple[str, str, str], ...] = (
    ("no test file references", "S", "add a test that exercises {path}"),
    ("archived only", "M", "port the archived code into active code, with tests"),
    ("served only by the mock backend", "M", "wire a real backend for the suite (it is served only by the mock)"),
    ("has no backend that serves it", "M", "implement a backend that serves the suite"),
)


def _capability_fix(cap: str, hits: list[Resource]) -> Remediation:
    """One action per distinct certification reason, in the table's order."""
    actions: list[str] = []
    efforts: list[str] = []
    reasons = sorted({r.certification for r in hits if r.certification})
    for marker, effort, action in _CAPABILITY_FIXES:
        for r in sorted(hits, key=lambda h: h.path):
            if marker in (r.certification or ""):
                text = action.format(path=r.path)
                if text not in actions:
                    actions.append(text)
                    efforts.append(effort)
    if not actions:
        first = _first_clause(reasons[0]) if reasons else "see its recorded reason"
        actions.append(f"resolve what keeps it from evidence grade ({first})")
        efforts.append("M")
    text = "; ".join(actions)
    return Remediation(
        f"Make {cap} evidence-grade: {text}.",
        "authoring",
        max(efforts, key=lambda e: EFFORT_RANK.get(e, 9)),
    )


def resolve_model(req: Requirement, ctx: Context) -> RequirementResult:
    wanted = [F.canonical_model(m) or m for m in _listify(req.spec.get("model") or req.spec.get("models"))]
    feature = req.spec.get("feature")
    if feature and str(feature) not in F.MODEL_FEATURES:
        return _result(
            req,
            UNMET,
            f"unknown model feature {feature!r} (known: {', '.join(F.MODEL_FEATURES)})",
            default=Remediation(f"Fix requirement {req.id}: use a feature from facets.MODEL_FEATURES.", "authoring", "S"),
        )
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
    if not wanted:
        return _result(req, UNMET, "model requirement names no model or feature")
    missing, blocked, evidence = [], [], []
    for model in wanted:
        hits = ctx.catalog.query("model", model=model)
        evidence.extend(r.path for r in hits)
        if not hits:
            missing.append(model)
        elif not any(r.certified for r in hits):
            blocked.append(f"{model} ({'; '.join(sorted({r.certification for r in hits if r.certification}))})")
    if missing:
        # A lane id that names the model but loads another checkpoint (the
        # "m3gnet" lane runs the MatPES checkpoint) does not provide it.
        # Its recorded hold or missing pin still applies after a repoint.
        hints, held = [], []
        for model in missing:
            for r in ctx.catalog.query("model", backend_ids=model):
                hints.append(f"lane {model} runs {', '.join(r.facet_values('model'))}")
                evidence.append(r.path)
                if not r.certified and r.certification:
                    held.append(f"lane {model}: {_first_clause(r.certification)}")
        held = sorted(set(held))
        alternative = ""
        if hints:
            alternative = (
                " (or point the existing lane at its checkpoint, then clear its recorded hold and pin the artifact hash)"
                if held else " (or point the existing lane at its checkpoint)"
            )
        return _result(
            req,
            UNMET,
            "model(s) not in any backend catalog: " + ", ".join(missing)
            + (f" ({'; '.join(sorted(set(hints)))})" if hints else "")
            + (f"; {'; '.join(held)}" if held else ""),
            sorted(set(evidence)),
            Remediation(
                "Register the model in a backend catalog with a pinned artifact hash" + alternative + ".",
                "authoring",
                "M",
            ),
        )
    if blocked:
        return _result(req, UNMET, "model(s) not usable: " + "; ".join(blocked), evidence, _model_fix(blocked))
    return _result(req, MET, "available: " + ", ".join(wanted), evidence)


# Why a model is unusable -> the step that fixes it, most binding first.
_MODEL_FIXES: tuple[tuple[str, str, str, str], ...] = (
    ("HTTP 403", "access", "S", "obtain access to the gated checkpoint, then pin its hash"),
    ("cloud lane held", "certification", "S", "clear the recorded lane hold (run the canary it names), then pin the artifact hash"),
    ("local_windows blocked", "authoring", "M", "open a usable lane (cloud job or a supported local stack)"),
    ("no backend lane configured", "authoring", "M", "wire a backend lane for it in the cell runner"),
    ("no campaigns/v1 manifest pins", "certification", "S", "pin its artifact_hash in a campaigns/v1 manifest"),
)


def _model_fix(blocked: list[str]) -> Remediation:
    """One step per unusable model, chosen from its recorded reason."""
    parts, kinds, efforts = [], [], []
    for entry in blocked:
        name = entry.split(" (", 1)[0]
        for marker, kind, effort, action in _MODEL_FIXES:
            if marker in entry:
                parts.append(f"{name}: {action}")
                kinds.append(kind)
                efforts.append(effort)
                break
        else:
            parts.append(f"{name}: make it usable (see its recorded reason), then pin its hash")
            kinds.append("authoring")
            efforts.append("M")
    order = [k for _m, k, _e, _a in _MODEL_FIXES]
    kind = min(kinds, key=lambda k: order.index(k) if k in order else len(order))
    effort = max(efforts, key=lambda e: EFFORT_RANK.get(e, 9))
    return Remediation("; ".join(parts) + ".", kind, effort)


def resolve_gate(req: Requirement, ctx: Context) -> RequirementResult:
    classes = _listify(req.spec.get("class"))
    if len(classes) <= 1:
        return _resolve_gate_one(req, ctx)
    # A list of classes means every class must hold (all-of), like a list
    # of materials in a data requirement.
    parts = [_resolve_gate_one(Requirement(req.id, req.kind, {**req.spec, "class": c}, req.why, req.remediation, req.optional), ctx) for c in classes]
    evidence = sorted({e for r in parts for e in r.evidence})
    statuses = {r.status for r in parts}
    detail = "; ".join(f"{c}: {r.detail}" for c, r in zip(classes, parts))
    if statuses == {MET}:
        return _result(req, MET, detail, evidence)
    worst = UNMET if UNMET in statuses else UNCERTIFIED
    first = next(r for r in parts if r.status == worst)
    return _result(req, worst, detail, evidence, first.remediation)


def _resolve_gate_one(req: Requirement, ctx: Context) -> RequirementResult:
    spec = req.spec
    need = str(spec.get("need", "thresholds"))
    prop = F.canonical_property(spec.get("property")) or spec.get("property")
    cls = spec.get("class")
    hits = ctx.catalog.query("gate", gate_type=need, property=prop, **{"class": cls})
    evidence = sorted({r.path for r in hits})
    certified = [r for r in hits if r.certified]
    why = "; ".join(sorted({r.certification for r in hits if not r.certified and r.certification})[:2])
    uncertified_fix = Remediation(
        f"Certify the {need} entry for {cls}/{prop} (out-of-sample corpus or a matching registry sidecar).",
        "certification",
        "M",
    )
    if need == "license":
        wanted_level = str(spec.get("min_license", "licensed"))
        if wanted_level not in LICENSE_ORDER:
            return _result(req, UNMET, f"unknown min_license {wanted_level!r}", evidence)
        minimum = LICENSE_ORDER[wanted_level]
        best = max((LICENSE_ORDER.get(s, -1) for r in certified for s in r.facet_values("status")), default=-1)
        if best >= minimum:
            return _result(req, MET, f"gate license for {cls}/{prop} at required level", evidence)
        loose = max((LICENSE_ORDER.get(s, -1) for r in hits for s in r.facet_values("status")), default=-1)
        if loose >= minimum:
            return _result(
                req, UNCERTIFIED, f"gate license for {cls}/{prop} found but not certified ({why})", evidence,
                uncertified_fix,
            )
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
    if certified:
        return _result(req, MET, f"{need} present for {cls}/{prop}", evidence)
    if hits:
        return _result(req, UNCERTIFIED, f"{need} for {cls}/{prop} found but not certified ({why})", evidence,
                       uncertified_fix)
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
    certified = [r for r in hits if r.certified]
    if not certified:
        why = "; ".join(sorted({r.certification for r in hits if r.certification}))
        return _result(
            req,
            UNCERTIFIED,
            f"{claim_id} present but not verified ({why})",
            [r.path for r in hits],
            Remediation(f"Re-canonicalize {claim_id} so its content_hash verifies.", "certification", "S"),
        )
    hits = certified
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
            f"no CampaignManifest {cid} in campaigns/v1",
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
    if req.spec.get("panel_verified") and not any(r.matches("panel_status", "match") for r in hits):
        have = ", ".join(sorted({v for r in hits for v in r.facet_values("panel_status")})) or "not recorded"
        return _result(
            req,
            UNCERTIFIED,
            f"{cid}: locked panel does not verify (panel status {have})",
            evidence,
            Remediation(f"Restore or re-lock the panel {cid} names, with a matching sidecar.", "certification", "S"),
        )
    if req.spec.get("targets_exist"):
        missing = sorted({v for r in hits for v in r.facet_values("missing_target_claims")})
        if missing:
            return _result(
                req,
                UNMET,
                f"{cid} targets ClaimContract(s) that do not exist: {', '.join(missing[:6])}",
                evidence,
                Remediation(f"Author the target ClaimContract(s) of {cid} in registry/claims/.", "authoring", "S"),
            )
    return _result(req, MET, f"{cid} frozen and content hash verifies", evidence)


def resolve_formal(req: Requirement, ctx: Context) -> RequirementResult:
    names = _listify(req.spec.get("declaration") or req.spec.get("declarations"))
    if not names:
        return _result(req, UNMET, "formal requirement names no declaration")
    found, missing, unproven, evidence = [], [], [], []
    for name in names:
        hits = ctx.catalog.query("formal", declaration=name)
        evidence.extend(r.path for r in hits)
        if any(r.certified for r in hits):
            found.append(name)
        elif hits:
            reasons = "; ".join(sorted({r.certification for r in hits if r.certification}))
            unproven.append(f"{name} ({reasons})")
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
    if unproven:
        return _result(
            req,
            UNCERTIFIED,
            "Lean declaration(s) present but not sorry-free: " + "; ".join(unproven),
            evidence,
            Remediation("Close the sorry in the Lean declaration(s) and rebuild lean-spec.", "formal", "M"),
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
        if res.status == UNVERIFIED:
            # The record lives in a root this run cannot see: the decision
            # may already be recorded there.
            out = _result(
                req, UNVERIFIED, f"cannot check the record of: {decision} ({res.detail})",
                default=res.remediation, override=False,
            )
            out.missing_root = res.missing_root
            return out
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
    if not req.spec.get("tier"):
        # Only reachable with hours_unknown (REQUIRED_SPEC): no source names
        # where or how long the job runs, so nothing can be checked.
        return _result(
            req,
            UNVERIFIED,
            "no compute tier or hours recorded, so neither availability nor the spend can be checked",
            default=Remediation(
                "Record where the run would execute (a policy compute tier) and a wall-time estimate.",
                "compute",
                "S",
            ),
        )
    tier_name = str(req.spec["tier"])
    if tier_name not in tiers:
        return _result(req, UNMET, f"unknown compute tier {tier_name!r}")
    tier = tiers[tier_name]
    unknown = bool(req.spec.get("hours_unknown")) and not (req.spec.get("vcpu_hours") or req.spec.get("gpu_hours"))
    usd, hours = compute_cost(req.spec, ctx.policy)
    desc = f"{tier_name}: hours not recorded" if unknown else f"{tier_name}: ~{hours:g} h, ~${usd:,.2f}"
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
    budget = _approved_budget(req, ctx) if unknown else None
    if budget is not None:
        status, ceiling, source = budget
        # One approved ceiling caps one compute requirement; computes resolve
        # in registry order, so the first keeps it (validate_questions also
        # reports the sharing).
        sharing = sorted(
            other.requirement.id for other in ctx.results.values()
            if other.requirement.kind == "compute" and other.requirement.id != req.id
            and str(other.requirement.spec.get("budget_from", "")) == source
        )
        if sharing:
            return _result(
                req,
                UNMET,
                f"malformed compute requirement: budget_from {source!r} already caps {', '.join(sharing)}; "
                "one approved ceiling caps one compute requirement",
                default=Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
            )
        if status == NEEDS_APPROVAL:
            return _result(
                req,
                NEEDS_APPROVAL,
                f"{tier_name}: hours not recorded; the spend is capped by a ${ceiling:,.2f} ceiling "
                f"that awaits approval ({source})",
                default=Remediation(
                    f"Run the {tier_name} job within the ${ceiling:,.2f} ceiling once {source} is approved.",
                    "compute",
                    "M",
                    after=(source,),
                ),
            )
        if tier.get("available") is None:
            return _result(
                req,
                UNVERIFIED,
                f"{tier_name}: spend capped at the approved ${ceiling:,.2f} ({source}); availability of "
                f"{tier_name} cannot be checked from the repository ({tier.get('basis', '')})",
                default=Remediation(f"Confirm {tier_name} is available.", "hardware", "S"),
                cost_usd=ceiling,
            )
        # Approved by the owner: the autonomy limit does not apply again.
        return _result(
            req, MET, f"{tier_name}: hours not recorded; spend capped at the approved ${ceiling:,.2f} ({source})",
            cost_usd=ceiling,
        )
    if unknown:
        # Tier and memory checks above do not need hours; the spend does.
        return _result(
            req,
            UNVERIFIED,
            f"{tier_name}: compute hours not recorded, so the spend cannot be checked against the autonomy limit",
            default=Remediation(
                f"Record a wall-time estimate for the {tier_name} run (a pilot cell or the runner log).", "compute", "S"
            ),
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


def approved_spend(result: RequirementResult, ctx: Context) -> bool:
    """Whether a met compute result's spend is an approved ceiling (budget_from)."""
    req = result.requirement
    if req.kind != "compute" or result.status != MET or not req.spec.get("hours_unknown"):
        return False
    if req.spec.get("vcpu_hours") or req.spec.get("gpu_hours"):
        return False
    budget = _approved_budget(req, ctx)
    return budget is not None and budget[0] == MET


def _approved_budget(req: Requirement, ctx: Context) -> tuple[str, float, str] | None:
    """(status, ceiling, approval id) when ``budget_from`` names an approval
    whose recorded cost_usd caps this spend and that approval is met or
    awaiting the owner. None otherwise (the hours stay unknown)."""
    source = req.spec.get("budget_from")
    if not source:
        return None
    approval = ctx.results.get(str(source))
    # An optional approval is never scored, so its ceiling would gate the
    # spend without ever appearing as a step (validate_questions reports it).
    if approval is None or approval.requirement.kind != "approval" or approval.requirement.optional:
        return None
    ceiling = approval.requirement.spec.get("cost_usd")
    if not isinstance(ceiling, (int, float)) or isinstance(ceiling, bool) or ceiling <= 0:
        return None
    if approval.status not in (MET, NEEDS_APPROVAL):
        return None
    return approval.status, float(ceiling), str(source)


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
    missing = [k for k in REQUIRED_SPEC.get(req.kind, ()) if not any(req.spec.get(a) for a in k.split("|"))]
    if missing:
        return _result(
            req,
            UNMET,
            f"malformed {req.kind} requirement: needs {', '.join(m.replace('|', ' or ') for m in missing)}",
            default=Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
        )
    try:
        return resolver(req, ctx)
    except SpecError as exc:
        return _result(
            req,
            UNMET,
            _safe_text(exc, ctx),
            default=Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
        )
    except Exception as exc:  # a malformed spec must not abort the whole report
        return _result(
            req,
            UNMET,
            f"malformed {req.kind} requirement: {type(exc).__name__}: {_safe_text(exc, ctx)}",
            default=Remediation(f"Fix requirement {req.id} in data/solvability/questions.v1.json.", "authoring", "S"),
        )


def _safe_text(exc: BaseException, ctx: Context) -> str:
    """Exception text with local roots replaced by their display prefix."""
    text = str(exc.strerror if isinstance(exc, OSError) and exc.strerror else exc)
    return ctx.sources.redact(text)


# Spec fields each kind cannot do without ("a|b" means either). Mirrors
# schemas/solvability-questions.v1.schema.json so a malformed requirement
# resolves unmet instead of raising KeyError and aborting the report.
REQUIRED_SPEC: dict[str, tuple[str, ...]] = {
    "artifact": ("path|glob",),
    "reference": ("property",),
    "prediction": ("property",),
    "bound": ("property",),
    "capability": ("capability",),
    "gate": ("property", "class"),
    "model": ("model|models|feature",),
    "claim": ("claim_id",),
    "manifest": ("campaign_id",),
    "formal": ("declaration|declarations",),
    "compute": ("tier|hours_unknown",),
}


def glob_match(name: str, patterns: list[str]) -> bool:
    return any(fnmatch.fnmatch(name, p) for p in patterns)


__all__ = [
    "ENGINE_OWNED",
    "Context",
    "resolve",
    "compute_cost",
    "approved_spend",
    "authored_checkout",
    "checkout_step",
    "RESOLVERS",
    "Resource",
]
