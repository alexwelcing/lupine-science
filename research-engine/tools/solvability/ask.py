"""Free-text answerability: "can we solve this?" for a question nobody registered.

``check_answerable(text)`` is the deterministic counterpart of an ontology
answerability pre-flight:

1. extract the vocabulary terms the text names (properties, classes,
   materials, models, calculators, ontology concepts) and the words it
   could not place;
2. grade each term against the catalog: *covered* when at least one
   certified resource binds it, *uncertified* when only uncertified ones do,
   *uncovered* otherwise; ``coverage = covered / terms``;
3. run the joint check that actually decides answerability: for each named
   property, are there certified references in the named scope, certified
   predictions from the named models, and a calculator that could produce
   the missing predictions?
4. return a verdict (``answerable_now``, ``runnable``, ``blocked``,
   ``out_of_scope`` or ``underspecified``), the blockers, and the registered
   questions that overlap with the text.

Unlike the upstream design, uncovered terms are always returned, and
certification gates coverage: an uncited reference does not count.
"""

from __future__ import annotations

from collections import defaultdict
from typing import Any

from . import facets as F
from .catalog import Catalog
from .model import ANSWERABLE_NOW, BLOCKED, RUNNABLE, Assessment, Resource
from .vocabulary import ELEMENTS, Vocabulary, looks_like_formula

OUT_OF_SCOPE = "out_of_scope"
UNDERSPECIFIED = "underspecified"


def _summarise(resources: list[Resource]) -> dict[str, Any]:
    certified = [r for r in resources if r.certified]
    return {
        "resources": len(resources),
        "certified": len(certified),
        "materials": sorted({m for r in certified for m in r.facet_values("material")})[:40],
        "models": sorted({m for r in certified for m in r.facet_values("model")}),
        "paths": sorted({r.path for r in resources})[:8],
    }


def _entity_status(term_kind: str, facets: dict[str, list[str]], catalog: Catalog) -> tuple[str, list[Resource]]:
    hits: list[Resource] = []
    if "property" in facets:
        for kind in ("reference", "prediction", "bound"):
            hits += catalog.query(kind, property=facets["property"])
        hits += catalog.query("capability", properties=facets["property"])
    if "class" in facets:
        for kind in ("reference", "prediction", "panel"):
            hits += catalog.query(kind, **{"class": facets["class"]})
    if "material" in facets:
        for kind in ("reference", "prediction", "panel"):
            hits += catalog.query(kind, material=facets["material"])
    if "model" in facets:
        hits += catalog.query("model", model=facets["model"])
        hits += catalog.query("prediction", model=facets["model"])
    if "capability" in facets:
        hits += catalog.query("capability", capability=facets["capability"])
    if "method" in facets:
        hits += catalog.query("reference", method=facets["method"])
    if term_kind == "concept":
        return "covered", hits
    if any(r.certified for r in hits):
        return "covered", hits
    if hits:
        return "uncertified", hits
    return "uncovered", hits


def _question_terms(a: Assessment) -> set[str]:
    out: set[str] = set()
    for ids in a.question.bindings.values():
        out.update(f"concept:{i}" for i in ids)
    for req in a.question.requirements:
        spec = req.spec
        for p in (spec.get("property") if isinstance(spec.get("property"), list) else [spec.get("property")]):
            cp = F.canonical_property(p) if p else None
            if cp:
                out.add(f"property:{cp}")
        for c in spec.get("class", []) if isinstance(spec.get("class"), list) else [spec.get("class")]:
            if c:
                out.add(f"class:{c}")
        for m in spec.get("materials", []) or []:
            out.add(f"material:{m}")
        for m in spec.get("models", []) or []:
            cm = F.canonical_model(m)
            if cm:
                out.add(f"model:{cm}")
        if spec.get("capability"):
            out.add(f"capability:{spec['capability']}")
    out.update(a.question.terms)
    return out


def check_answerable(
    text: str,
    vocabulary: Vocabulary,
    catalog: Catalog,
    assessments: list[Assessment] | None = None,
) -> dict[str, Any]:
    matches, unrecognized = vocabulary.extract(text)
    entities = []
    merged: dict[str, set[str]] = defaultdict(set)
    excluded = []
    for m in matches:
        term = m.term
        if term.kind == "excluded":
            excluded.append({"text": m.text, "term": term.id, "reason": term.note})
            continue
        status, hits = _entity_status(term.kind, term.facets, catalog)
        entities.append(
            {
                "text": m.text,
                "term": term.id,
                "kind": term.kind,
                "status": status,
                "resources": len(hits),
                "certified": sum(1 for r in hits if r.certified),
            }
        )
        for facet, values in term.facets.items():
            merged[facet].update(values)
        # Capability terms may name the property they produce.
        for value in term.facets.get("produces", []):
            merged["property"].add(value)

    covered = sum(1 for e in entities if e["status"] == "covered")
    coverage = round(covered / len(entities), 4) if entities else 0.0

    properties = sorted(merged.get("property", set()))
    materials = sorted(merged.get("material", set()))
    classes = sorted(merged.get("class", set()))
    models = sorted(merged.get("model", set()))
    capabilities = sorted(merged.get("capability", set()))
    methods = sorted(merged.get("method", set()))
    unknown_formulas = [w for w in unrecognized if looks_like_formula(w) or w in ELEMENTS]

    blockers: list[str] = []
    caveats: list[str] = []
    joint: dict[str, Any] = {}
    verdicts: list[str] = []

    for prop in properties:
        scope: dict[str, Any] = {"property": prop}
        if materials:
            scope["material"] = materials
        elif classes:
            scope["class"] = classes
        refs = catalog.query("reference", **scope)
        if methods:
            refs = [r for r in refs if r.matches("method", methods)]
        preds = catalog.query("prediction", **scope)
        bound = catalog.query("bound", **scope)
        if models:
            preds = [r for r in preds if r.matches("model", models)]
            bound = [r for r in bound if r.matches("model", models)]
        calcs = catalog.query("capability", properties=prop)
        model_ok = True
        model_why: list[str] = []
        if models:
            model_hits = catalog.query("model", model=models)
            usable = {v for r in model_hits if r.certified for v in r.facet_values("model")}
            model_ok = set(models) <= usable
            for m in sorted(set(models) - usable):
                notes = sorted({r.certification for r in model_hits if m in r.facet_values("model") and r.certification})
                model_why.append(f"{m}: {notes[0]}" if notes else f"{m}: not in any backend catalog")
        # References and predictions are paired per material: one
        # well-covered material must not make an uncovered one answerable.
        ref_mats = {m for r in refs if r.certified for m in r.facet_values("material")}
        pred_by_mat: dict[str, set[str]] = defaultdict(set)
        for r in preds:
            if r.certified:
                for m in r.facet_values("material"):
                    pred_by_mat[m].update(r.facet_values("model"))

        def _preds_ok(material: str) -> bool:
            have = pred_by_mat.get(material, set())
            return bool(have) and (not models or set(models) <= have)

        if materials:
            ref_missing = [m for m in materials if m not in ref_mats]
            pred_missing = [m for m in materials if not _preds_ok(m)]
            ref_ok, pred_ok = not ref_missing, not pred_missing
        else:
            ref_missing, pred_missing = [], []
            ref_ok = bool(ref_mats)
            pred_ok = any(_preds_ok(m) for m in ref_mats)
        calc_ok = any(r.certified for r in calcs)
        joint[prop] = {
            "label": F.property_label(prop),
            "reference": _summarise(refs),
            "prediction": _summarise(preds),
            "bound": _summarise(bound),
            "calculator": sorted({v for r in calcs if r.certified for v in r.facet_values("capability")}),
            "paired_materials": sorted(m for m in ref_mats if _preds_ok(m))[:40],
        }
        method_text = f" (method {', '.join(methods)})" if methods else ""

        def _where(missing: list[str]) -> str:
            scope = missing or materials or classes
            return (f" for {', '.join(scope)}" if scope else "") + method_text

        if ref_ok and pred_ok:
            verdicts.append(ANSWERABLE_NOW)
        elif ref_ok and calc_ok and model_ok:
            verdicts.append(RUNNABLE)
            blockers.append(
                f"COMPUTE: {prop} | predictions{_where(pred_missing)} must be computed (calculator and references exist)"
            )
        else:
            verdicts.append(BLOCKED)
            if not ref_ok:
                missing_set = set(ref_missing)
                loose = [r for r in refs if not missing_set or missing_set & set(r.facet_values("material"))]
                tag = "UNCERTIFIED" if loose else "INCOMPLETE"
                blockers.append(f"{tag}: {prop} | no certified reference values{_where(ref_missing)}")
            if not pred_ok and not calc_ok:
                blockers.append(
                    f"INCOMPLETE: {prop} | no predictions{_where(pred_missing)} and no calculator that can produce them"
                )
            if models and not model_ok:
                blockers.append(f"INCOMPLETE: {', '.join(models)} | model not usable ({'; '.join(model_why)})")

    for cap in capabilities:
        hits = catalog.query("capability", capability=cap)
        if not any(r.certified for r in hits):
            verdicts.append(BLOCKED)
            blockers.append(f"INCOMPLETE: {cap} | no evidence-grade calculator or lane")

    for e in entities:
        if e["status"] == "uncovered" and e["kind"] not in ("property", "capability"):
            blockers.append(f"INCOMPLETE: {e['term']} | nothing in the catalog binds this term")
            verdicts.append(BLOCKED)

    # An unknown formula must not silently widen the check to every material.
    for formula in unknown_formulas:
        blockers.append(f"INCOMPLETE: {formula} | material not in the vocabulary or catalog")
        verdicts.append(BLOCKED)

    if excluded:
        verdict = OUT_OF_SCOPE
    elif not properties and not capabilities:
        verdict = UNDERSPECIFIED
        caveats.append("Name an observable (for example C44, migration barrier, surface energy) to get a verdict.")
    else:
        order = [ANSWERABLE_NOW, RUNNABLE, BLOCKED]
        verdict = max(verdicts, key=order.index) if verdicts else UNDERSPECIFIED
    if unrecognized:
        caveats.append(
            "Words the vocabulary does not know (they may name something the catalog lacks): "
            + ", ".join(unrecognized)
        )

    related = []
    if assessments:
        named = {e["term"] for e in entities}
        for a in assessments:
            overlap = named & _question_terms(a)
            if overlap:
                related.append(
                    {
                        "id": a.question.id,
                        "title": a.question.title,
                        "verdict": a.verdict,
                        "coverage": a.coverage,
                        "overlap": sorted(overlap),
                    }
                )
        related.sort(key=lambda r: (-len(r["overlap"]), r["id"]))
        related = related[:8]

    return {
        "question": text,
        "verdict": verdict,
        "coverage": coverage,
        "entities": entities,
        "uncovered": [e["term"] for e in entities if e["status"] != "covered"],
        "unrecognized": unrecognized,
        "excluded": excluded,
        "joint": joint,
        "blockers": sorted(set(blockers)),
        "caveats": caveats,
        "related_questions": related,
        "advisory": "A planning aid, not evidence. It does not change any claim status.",
    }
