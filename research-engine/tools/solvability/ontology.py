"""Load the Lupine ontology and expose its concepts as engine terms.

Preferred source: the live ledger file
``lupine-ledger/content/ontology/lupine-ontology.json``, verified against its
``PROVENANCE.sha256``. Fallback: Rhizo's locked snapshot
``registry/ontology/atlas.v2.json`` (verified against
``snapshots/ontology.lock.json``). The two agree on every id the engine
uses (T1-T7, E1-E9, MC1-MC9, C1-C11, Z1-Z11, L1-L3, K1-K3); they differ in
prose that the engine does not score.

The ontology is read-only here. Nothing in this module writes a status or a
readiness grade (Rhizo's anti-laundering rule).
"""

from __future__ import annotations

import hashlib
import re
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .lineage import load_json, sha256_file
from .sources import LEDGER_ONTOLOGY, LEDGER_PROVENANCE, SourceSet

ATLAS_SNAPSHOT = "registry/ontology/atlas.v2.json"
ATLAS_LOCK = "snapshots/ontology.lock.json"

ID_PATTERNS: dict[str, str] = {
    "errorType": r"^T[1-7]$",
    "emblem": r"^E[1-9]$",
    "materialClass": r"^MC[1-9]$",
    "discoveryChain": r"^C([1-9]|1[01])$",
    "acceptanceTest": r"^Z([1-9]|1[01])$",
    "dataLever": r"^L[1-3]$",
    "killCriterion": r"^K[1-3]$",
}


@dataclass
class Concept:
    id: str  # e.g. "MC4"
    type: str  # e.g. "materialClass"
    name: str
    readiness: str | None = None
    links: dict[str, list[str]] = field(default_factory=dict)
    text: str = ""

    @property
    def node(self) -> str:
        return f"{self.type}:{self.id}"


@dataclass
class Ontology:
    source: str  # display path
    sha256: str
    verified: bool
    verification: str
    concepts: dict[str, Concept]
    excluded_classes: list[dict[str, str]]
    raw: dict[str, Any]

    def get(self, cid: str) -> Concept | None:
        return self.concepts.get(cid)

    def valid(self, cid: str) -> bool:
        return cid in self.concepts

    def chain_priority(self, chain_id: str) -> int:
        order = [c.get("id") for c in self.raw.get("discoveryChains", [])]
        return order.index(chain_id) + 1 if chain_id in order else 99

    def kind_of(self, cid: str) -> str | None:
        concept = self.concepts.get(cid)
        return concept.type if concept else None


class OntologyError(ValueError):
    pass


def _as_list(value: Any) -> list[str]:
    if value is None:
        return []
    if isinstance(value, str):
        return [part.strip() for part in re.split(r"[,/]", value) if part.strip()]
    return [str(v) for v in value]


def _text(entry: dict[str, Any], keys: tuple[str, ...]) -> str:
    return " ".join(str(entry[k]) for k in keys if isinstance(entry.get(k), str))


def build_concepts(raw: dict[str, Any]) -> dict[str, Concept]:
    concepts: dict[str, Concept] = {}

    def add(concept: Concept) -> None:
        pattern = ID_PATTERNS.get(concept.type)
        if pattern and not re.match(pattern, concept.id):
            raise OntologyError(f"{concept.type} id {concept.id!r} does not match {pattern}")
        if concept.id in concepts:
            raise OntologyError(f"duplicate ontology id {concept.id}")
        concepts[concept.id] = concept

    for e in raw.get("errorTypes", []):
        add(Concept(e["id"], "errorType", e.get("name", ""), text=_text(e, ("definition", "lever"))))
    for e in raw.get("emblems", []):
        add(
            Concept(
                e["id"],
                "emblem",
                e.get("name", ""),
                links={"errorTypes": _as_list(e.get("types"))},
                text=_text(e, ("host", "fact")),
            )
        )
    for e in raw.get("materialClasses", []):
        add(
            Concept(
                e["id"],
                "materialClass",
                e.get("name", ""),
                links={
                    "errorTypes": _as_list(e.get("dominantErrorTypes")),
                    "chains": _as_list(e.get("chain")),
                },
                text=_text(e, ("headlineError",)),
            )
        )
    for e in raw.get("discoveryChains", []):
        add(
            Concept(
                e["id"],
                "discoveryChain",
                e.get("capability", ""),
                readiness=e.get("readiness"),
                text=_text(e, ("class", "anchor", "primaryGate", "horizon", "impact")),
            )
        )
    for e in raw.get("acceptanceTests", []):
        add(
            Concept(
                e["id"],
                "acceptanceTest",
                e.get("test", "")[:120],
                links={"chains": _as_list(e.get("chain"))},
                text=_text(e, ("test", "solvedProvenance")),
            )
        )
    for e in raw.get("dataLevers", []):
        add(Concept(e["id"], "dataLever", e.get("name", ""), text=_text(e, ("note",))))
    for e in raw.get("killCriteria", []):
        add(
            Concept(
                e["id"],
                "killCriterion",
                e.get("name", ""),
                text=_text(e, ("endpoint", "decisionRule")),
            )
        )

    # Every chain must be gated by exactly one acceptance test (A1 parity).
    for cid, concept in concepts.items():
        if concept.type == "discoveryChain":
            gates = [
                z.id for z in concepts.values()
                if z.type == "acceptanceTest" and cid in z.links.get("chains", [])
            ]
            concept.links["acceptanceTests"] = gates
            concept.links["materialClasses"] = sorted(
                m.id for m in concepts.values()
                if m.type == "materialClass" and cid in m.links.get("chains", [])
            )
    return concepts


def _verify_ledger(path: Path, provenance: Path) -> tuple[bool, str]:
    if not provenance.is_file():
        return False, "PROVENANCE.sha256 missing"
    lines = [ln for ln in provenance.read_text(encoding="utf-8").splitlines() if ln.strip()]
    recorded = next((ln.split()[0] for ln in lines if not ln.startswith("#")), None)
    actual = hashlib.sha256(path.read_bytes()).hexdigest()
    if recorded != actual:
        return False, f"PROVENANCE.sha256 records {recorded}, file hashes to {actual}"
    return True, "matches PROVENANCE.sha256"


def _verify_snapshot(path: Path, lock: Path) -> tuple[bool, str]:
    if not lock.is_file():
        return False, f"{ATLAS_LOCK} missing"
    lock_doc = load_json(lock)
    recorded = str(lock_doc.get("sha256") or lock_doc.get("artifact", {}).get("sha256") or "")
    actual = sha256_file(path)
    if recorded and recorded.removeprefix("sha256:") == actual.removeprefix("sha256:"):
        return True, f"matches {ATLAS_LOCK}"
    return False, f"{ATLAS_LOCK} records {recorded or 'no hash'}, file hashes to {actual}"


def load_ontology(sources: SourceSet) -> Ontology:
    if sources.ledger is not None and (sources.ledger / LEDGER_ONTOLOGY).is_file():
        path = sources.ledger / LEDGER_ONTOLOGY
        verified, why = _verify_ledger(path, sources.ledger / LEDGER_PROVENANCE)
    elif sources.rhizo is not None and (sources.rhizo / ATLAS_SNAPSHOT).is_file():
        path = sources.rhizo / ATLAS_SNAPSHOT
        verified, why = _verify_snapshot(path, sources.rhizo / ATLAS_LOCK)
        why += " (fallback: superseded snapshot, see registry/ontology/README.md)"
    else:
        raise OntologyError("no ontology source: give --ledger-root or a Rhizo root with " + ATLAS_SNAPSHOT)
    raw = load_json(path)
    if not isinstance(raw, dict):
        raise OntologyError(f"{path.name} is not a JSON object")
    return Ontology(
        source=sources.display(path),
        sha256=sha256_file(path),
        verified=verified,
        verification=why,
        concepts=build_concepts(raw),
        excluded_classes=[
            {"name": str(e.get("name", "")), "reason": str(e.get("reason", ""))}
            for e in raw.get("excludedClasses", [])
        ],
        raw=raw,
    )
