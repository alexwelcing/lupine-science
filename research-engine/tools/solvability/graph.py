"""A small relationship graph for explaining why things connect.

Nodes are ontology concepts (``concept:MC4``), vocabulary terms
(``property:C44``, ``class:perovskites``), registered questions
(``question:<id>``) and evidence files (``file:<path>``). Edges come only
from recorded links: ontology foreign keys (emblem -> error type, material
class -> chain, acceptance test -> chain), question bindings, the terms a
question's requirements name, and the files that resolved each requirement.
``path(a, b)`` is a breadth-first shortest path with deterministic
tie-breaking, returned as ordered hops.
"""

from __future__ import annotations

from collections import defaultdict, deque
from typing import Any

from . import facets as F
from .model import Assessment
from .ontology import Ontology
from .vocabulary import Vocabulary


class Graph:
    def __init__(self) -> None:
        self.edges: dict[str, set[tuple[str, str]]] = defaultdict(set)

    def add(self, a: str, relation: str, b: str) -> None:
        self.edges[a].add((relation, b))
        self.edges[b].add((f"~{relation}", a))

    def neighbours(self, node: str) -> list[tuple[str, str]]:
        return sorted(self.edges.get(node, set()), key=lambda e: (e[1], e[0]))

    def path(self, start: str, goal: str, max_depth: int = 8) -> list[dict[str, str]] | None:
        if start not in self.edges or goal not in self.edges:
            return None
        previous: dict[str, tuple[str, str] | None] = {start: None}
        queue = deque([(start, 0)])
        while queue:
            node, depth = queue.popleft()
            if node == goal:
                break
            if depth >= max_depth:
                continue
            for relation, nxt in self.neighbours(node):
                if nxt not in previous:
                    previous[nxt] = (node, relation)
                    queue.append((nxt, depth + 1))
        if goal not in previous:
            return None
        hops = []
        node = goal
        while previous[node] is not None:
            parent, relation = previous[node]  # type: ignore[misc]
            hops.append({"source": parent, "relationship": relation, "target": node})
            node = parent
        return list(reversed(hops))

    def stats(self) -> dict[str, Any]:
        return {"nodes": len(self.edges), "edges": sum(len(v) for v in self.edges.values()) // 2}


def build_graph(ontology: Ontology, assessments: list[Assessment], vocabulary: Vocabulary) -> Graph:
    g = Graph()
    for concept in ontology.concepts.values():
        node = f"concept:{concept.id}"
        g.edges.setdefault(node, set())
        for key, targets in concept.links.items():
            for t in targets:
                if ontology.valid(t):
                    g.add(node, key, f"concept:{t}")
    for term in vocabulary.terms.values():
        for cid in term.ontology:
            if ontology.valid(cid):
                g.add(term.id, "aboutConcept", f"concept:{cid}")
    for a in assessments:
        q = f"question:{a.question.id}"
        for key, ids in a.question.bindings.items():
            for cid in ids:
                g.add(q, f"binds.{key}", f"concept:{cid}")
        for req, result in zip(a.question.requirements, a.results):
            spec = req.spec
            props = spec.get("property")
            for p in props if isinstance(props, list) else [props]:
                cp = F.canonical_property(p) if p else None
                if cp:
                    g.add(q, f"needs.{req.kind}", f"property:{cp}")
            classes = spec.get("class")
            for c in classes if isinstance(classes, list) else [classes]:
                if c:
                    g.add(q, f"needs.{req.kind}", f"class:{c}")
            for m in spec.get("models", []) or []:
                cm = F.canonical_model(m)
                if cm:
                    g.add(q, "needs.model", f"model:{cm}")
            for path in result.evidence[:6]:
                g.add(q, f"evidencedBy.{req.id}", f"file:{path}")
    return g
