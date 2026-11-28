"""Closed-vocabulary term model and deterministic term extraction.

Answerability checks in enterprise ontologies extract the entities a
question names with a language model, then look each one up by embedding
similarity. This engine stays deterministic and offline: it matches the
question text against a closed vocabulary (ontology concepts, canonical
properties, corpus classes, models, materials, calculators), whole word,
longest phrase first, with simple plural folding. Words that match nothing
are returned as *unrecognized* so a reader can see what the vocabulary did
not cover, instead of the engine silently ignoring them.

A language model can be added later behind the same ``extract`` interface;
its output must still land on vocabulary term ids.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from . import facets as F
from .lineage import load_json
from .ontology import Ontology

VOCABULARY_SCHEMA = "lupine.solvability.vocabulary.v1"
TERM_KINDS = ("property", "material_class", "material", "model", "capability", "method", "concept", "excluded")

_WORD = re.compile(r"[A-Za-z0-9]+(?:\.[0-9]+)?")
_RAW_TOKEN = re.compile(r"[A-Za-z0-9]+(?:[-.][A-Za-z0-9]+)*")

STOPWORDS = frozenset(
    """
    a an the and or of for to in on at by with from into onto over under than then that this these those
    is are was were be been being do does did can could should would will may might must shall have has had
    we our us you your they their it its he she them there here what which who whom whose when where why how
    whether if not no nor yes all any each every some such more most less least very much many few within
    between across against about above below after before during per via vs versus also only just both either
    same other another own so too again further once ever new current currently already still
    predict predicts predicted prediction predictions reproduce reproduces estimate estimates compute computes
    calculate calculates measure measures measured benchmark benchmarks test tests tested testing check
    give gives get gets make makes use uses used using compare compared comparison against match matches
    accurate accuracy accurately error errors wrong right good bad better worse best worst close closer
    model models mlip mlips potential potentials interatomic machine learned learning foundation universal
    value values data result results number numbers set sets case cases study question answer answers
    meV ev mev gpa kelvin percent within held out held-out show shows find found true false
    correct correction corrected corrections systematic systematically bias biased material materials
    property properties energy energies structure structures system systems
    reference references answerable
    """.split()
)

# When two terms match the same span, the more specific kind wins: "C11" is
# the elastic constant before it is discovery chain C11.
_KIND_RANK = {
    "property": 0,
    "material": 1,
    "model": 2,
    "capability": 3,
    "method": 4,
    "material_class": 5,
    "excluded": 6,
    "concept": 7,
}

ELEMENTS = frozenset(
    """
    H He Li Be B C N O F Ne Na Mg Al Si P S Cl Ar K Ca Sc Ti V Cr Mn Fe Co Ni Cu Zn Ga Ge As Se Br Kr
    Rb Sr Y Zr Nb Mo Tc Ru Rh Pd Ag Cd In Sn Sb Te I Xe Cs Ba La Ce Pr Nd Pm Sm Eu Gd Tb Dy Ho Er Tm
    Yb Lu Hf Ta W Re Os Ir Pt Au Hg Tl Pb Bi Po At Rn Fr Ra Ac Th Pa U Np Pu Am Cm Bk Cf Es Fm Md No
    Lr Rf Db Sg Bh Hs Mt Ds Rg Cn Nh Fl Mc Lv Ts Og
    """.split()
)
_FORMULA_PART = re.compile(r"([A-Z][a-z]?)(\d*)")


# Two-letter element symbols that are also ordinary capitalised words or
# units ("In practice", "As", "At", "Be", "He", "No", "Am", "Pa").
AMBIGUOUS_SYMBOL_WORDS: frozenset[str] = frozenset({"In", "As", "At", "Be", "He", "No", "Am", "Pa"})


def looks_like_formula(token: str) -> bool:
    """True for a chemical formula such as MoS2, SiC or LiCoO2.

    Every part must be a real element symbol, and the token needs two or more
    elements or a stoichiometric digit, so words such as "In", "SOC" or "DFT"
    are not read as formulas. All-capital tokens without digits (BN, CO) are
    left alone for the same reason.
    """
    parts = _FORMULA_PART.findall(token)
    if not parts or "".join(a + b for a, b in parts) != token:
        return False
    if any(a not in ELEMENTS for a, _b in parts):
        return False
    has_digit = any(b for _a, b in parts)
    has_lower = any(len(a) == 2 for a, _b in parts)
    return (len(parts) >= 2 and (has_digit or has_lower)) or (len(parts) == 1 and has_digit)


def _stem(token: str) -> str:
    t = token.lower()
    if len(t) > 4 and t.endswith("ies"):
        return t[:-3] + "y"
    if len(t) > 3 and t.endswith("es") and t[-3] in "sxz":
        return t[:-2]
    if len(t) > 3 and t.endswith("s") and not t.endswith("ss"):
        return t[:-1]
    return t


def phrase_tokens(text: str) -> list[str]:
    return [_stem(t) for t in _WORD.findall(text.replace("-", " ").replace("/", " "))]


@dataclass
class Term:
    id: str
    kind: str
    label: str
    synonyms: list[str] = field(default_factory=list)  # case-insensitive phrases
    symbols: list[str] = field(default_factory=list)  # case-sensitive tokens
    facets: dict[str, list[str]] = field(default_factory=dict)
    ontology: list[str] = field(default_factory=list)
    note: str = ""

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {"id": self.id, "kind": self.kind, "label": self.label}
        if self.synonyms:
            out["synonyms"] = self.synonyms
        if self.symbols:
            out["symbols"] = self.symbols
        if self.facets:
            out["facets"] = self.facets
        if self.ontology:
            out["ontology"] = self.ontology
        if self.note:
            out["note"] = self.note
        return out


@dataclass
class Match:
    term: Term
    start: int  # token index (inclusive)
    end: int  # token index (exclusive)
    text: str


class Vocabulary:
    def __init__(self, terms: list[Term]):
        self.terms: dict[str, Term] = {}
        for term in terms:
            if term.id in self.terms:
                existing = self.terms[term.id]
                existing.synonyms = sorted(set(existing.synonyms) | set(term.synonyms))
                existing.symbols = sorted(set(existing.symbols) | set(term.symbols))
                for k, v in term.facets.items():
                    existing.facets[k] = sorted(set(existing.facets.get(k, [])) | set(v))
                existing.ontology = sorted(set(existing.ontology) | set(term.ontology))
                continue
            self.terms[term.id] = term
        self._phrases: list[tuple[tuple[str, ...], Term]] = []
        self._symbols: dict[str, list[Term]] = {}
        for term in self.terms.values():
            for syn in {term.label, *term.synonyms}:
                toks = tuple(phrase_tokens(syn))
                if toks and not (len(toks) == 1 and len(toks[0]) < 3):
                    self._phrases.append((toks, term))
            for sym in term.symbols:
                self._symbols.setdefault(sym, []).append(term)
        self._phrases.sort(key=lambda pt: (-len(pt[0]), pt[1].id))

    def get(self, term_id: str) -> Term | None:
        return self.terms.get(term_id)

    def search(self, query: str, limit: int = 20) -> list[Term]:
        q = phrase_tokens(query)
        if not q:
            return []
        scored = []
        for term in self.terms.values():
            hay = set(phrase_tokens(" ".join([term.label, *term.synonyms, *term.symbols, term.id])))
            hits = sum(1 for t in q if t in hay)
            if hits:
                name_all = all(t in set(phrase_tokens(term.label)) for t in q)
                scored.append((0 if name_all else 1, -hits, len(term.label), term.id, term))
        scored.sort(key=lambda s: s[:4])
        return [s[4] for s in scored[:limit]]

    def extract(self, text: str) -> tuple[list[Match], list[str]]:
        """Return (matches, unrecognized content words) for free text."""
        normalised = text.replace("-", " ").replace("/", " ")  # same length as text
        spans = [(m.group(), m.start(), m.end()) for m in _WORD.finditer(normalised)]
        words = [w for w, _s, _e in spans]
        stems = [_stem(w) for w in words]
        candidates: list[Match] = []
        for toks, term in self._phrases:
            n = len(toks)
            for i in range(len(stems) - n + 1):
                if tuple(stems[i : i + n]) == toks:
                    candidates.append(Match(term, i, i + n, " ".join(words[i : i + n])))
        # Case-sensitive symbols (element symbols, formulas, ontology ids),
        # tried on hyphen-preserving raw tokens and on single words.
        raw_tokens = [(m.group(), m.start(), m.end()) for m in _RAW_TOKEN.finditer(text.replace("/", " "))]
        for raw, cs, ce in raw_tokens + spans:
            terms = self._symbols.get(raw)
            if not terms:
                continue
            # A one-letter symbol inside a unit (the W of W/m/K) is not a material.
            if len(raw) == 1 and (text[cs - 1 : cs] == "/" or text[ce : ce + 1] == "/"):
                continue
            idx = [k for k, (_w, s, e) in enumerate(spans) if s >= cs and e <= ce]
            if not idx:
                continue
            for term in terms:
                candidates.append(Match(term, idx[0], idx[-1] + 1, raw))
        candidates.sort(key=lambda m: (-(m.end - m.start), m.start, _KIND_RANK.get(m.term.kind, 9), m.term.id))
        taken = [False] * len(words)
        chosen: list[Match] = []
        seen_terms: set[str] = set()
        for m in candidates:
            if any(taken[m.start : m.end]):
                continue
            for k in range(m.start, m.end):
                taken[k] = True
            if m.term.id in seen_terms:
                continue
            seen_terms.add(m.term.id)
            chosen.append(m)
        chosen.sort(key=lambda m: (m.start, m.term.id))
        unrecognized = []
        for k, w in enumerate(words):
            if taken[k]:
                continue
            _w, ws, we = spans[k]
            if (
                len(w) == 2
                and w in ELEMENTS
                and w not in AMBIGUOUS_SYMBOL_WORDS
                and text[ws - 1 : ws] != "/"
                and text[we : we + 1] != "/"
            ):
                # An element the catalog does not know (Mg, Os, Hg) must not
                # vanish and silently widen the check to every material.
                # One-letter symbols are skipped: K, C, S, V, W, I double as
                # units, variables and words too often to call them materials.
                unrecognized.append(w)
                continue
            if looks_like_formula(w):
                # Kept in its own case so callers can tell an unknown formula
                # from an unknown word.
                unrecognized.append(w)
                continue
            lw = w.lower()
            if lw in STOPWORDS or _stem(lw) in STOPWORDS or len(lw) < 3 or not lw.isalpha():
                continue
            unrecognized.append(lw)
        return chosen, sorted(set(unrecognized))


# ---------------------------------------------------------------------------
# Building the vocabulary
# ---------------------------------------------------------------------------


def _term_from_dict(raw: dict[str, Any]) -> Term:
    kind = str(raw["kind"])
    if kind not in TERM_KINDS:
        raise ValueError(f"vocabulary term {raw.get('id')}: unknown kind {kind!r}")
    return Term(
        id=str(raw["id"]),
        kind=kind,
        label=str(raw["label"]),
        synonyms=[str(s) for s in raw.get("synonyms", [])],
        symbols=[str(s) for s in raw.get("symbols", [])],
        facets={k: [str(x) for x in v] for k, v in raw.get("facets", {}).items()},
        ontology=[str(x) for x in raw.get("ontology", [])],
        note=str(raw.get("note", "")),
    )


def ontology_terms(ontology: Ontology) -> list[Term]:
    kind_words = {
        "errorType": "error type",
        "emblem": "error emblem",
        "materialClass": "material class",
        "discoveryChain": "discovery chain",
        "acceptanceTest": "acceptance test",
        "dataLever": "correction lever",
        "killCriterion": "kill criterion",
    }
    terms = []
    for concept in ontology.concepts.values():
        label = re.sub(r"\s*\([^)]*\)", "", concept.name).strip() or concept.id
        synonyms = [label] if concept.type != "acceptanceTest" else []
        facets_: dict[str, list[str]] = {"concept": [concept.id]}
        if concept.type == "materialClass":
            classes = [c for c, (_l, mcs, _n) in F.CLASSES.items() if concept.id in mcs]
            if classes:
                facets_["class"] = classes
        terms.append(
            Term(
                id=f"concept:{concept.id}",
                kind="concept",
                label=f"{concept.id} {label}",
                synonyms=synonyms,
                symbols=[concept.id],
                facets=facets_,
                ontology=[concept.id],
                note=kind_words.get(concept.type, concept.type),
            )
        )
    for i, excluded in enumerate(ontology.excluded_classes, start=1):
        name = excluded.get("name", "")
        parts = [p.strip() for p in re.split(r"[/,;]| and ", name) if len(p.strip()) > 3]
        terms.append(
            Term(
                id=f"excluded:X{i}",
                kind="excluded",
                label=name,
                synonyms=parts,
                note=excluded.get("reason", ""),
            )
        )
    return terms


def property_terms() -> list[Term]:
    terms = []
    bases: dict[str, int] = {}
    for label, _unit, _aliases in F.PROPERTIES.values():
        base = _base_label(label)
        bases[base] = bases.get(base, 0) + 1
    for pid, (label, _unit, aliases) in F.PROPERTIES.items():
        base = _base_label(label)
        # A base label shared by several ids ("bulk modulus", "surface
        # energy") would make the winner an accident of id order.
        syns = {label} if bases[base] > 1 else {base, label}
        symbols = []
        if "_" in pid:
            # _WORD splits on "_", so E_coh only ever matches as a phrase.
            syns.add(pid)
        elif re.fullmatch(r"[A-Z][A-Za-z0-9]+", pid):
            symbols.append(pid)
        for alias in aliases:
            if re.fullmatch(r"[CB][0-9]+", alias):
                symbols.append(alias)
        terms.append(
            Term(
                id=f"property:{pid}",
                kind="property",
                label=label,
                synonyms=sorted(syns),
                symbols=sorted(set(symbols)),
                facets={"property": [pid]},
            )
        )
    return terms


def _base_label(label: str) -> str:
    return re.sub(r"\s*\([^)]*\)", "", label).strip().rstrip(",").strip()


def model_terms() -> list[Term]:
    terms = []
    for mid, aliases in F.MODEL_ALIASES.items():
        syns = sorted({mid, *[a for a in aliases if len(a) >= 3 and "/" not in a]})
        terms.append(Term(id=f"model:{mid}", kind="model", label=mid, synonyms=syns, facets={"model": [mid]}))
    return terms


def class_terms() -> list[Term]:
    return [
        Term(
            id=f"class:{cid}",
            kind="material_class",
            label=label,
            synonyms=[cid.replace("-", " ")],
            facets={"class": [cid]},
            ontology=list(mcs),
            note=note,
        )
        for cid, (label, mcs, note) in F.CLASSES.items()
    ]


def material_terms(materials: list[str]) -> list[Term]:
    return [
        Term(id=f"material:{m}", kind="material", label=m, symbols=[m], facets={"material": [m]})
        for m in sorted(set(materials))
        if m and re.fullmatch(r"[A-Z][A-Za-z0-9]*", m)
    ]


def load_vocabulary(
    registry_dir: Path, ontology: Ontology | None, materials: list[str] | None = None
) -> Vocabulary:
    doc = load_json(registry_dir / "vocabulary.v1.json")
    if doc.get("schema") != VOCABULARY_SCHEMA:
        raise ValueError(f"vocabulary.v1.json schema must be {VOCABULARY_SCHEMA}")
    terms: list[Term] = []
    terms.extend(property_terms())
    terms.extend(model_terms())
    terms.extend(class_terms())
    if ontology is not None:
        terms.extend(ontology_terms(ontology))
    terms.extend(material_terms(materials or []))
    terms.extend(_term_from_dict(t) for t in doc.get("terms", []))
    return Vocabulary(terms)
