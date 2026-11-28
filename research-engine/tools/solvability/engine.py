"""One loaded engine state shared by the CLI, the MCP server and tests."""

from __future__ import annotations

from functools import cached_property
from typing import Any

from .ask import check_answerable
from .assess import (
    assess_all,
    assessment_to_dict,
    load_policy,
    load_questions,
    unchecked_sources,
    validate_questions,
)
from .catalog import Catalog, build_catalog
from .graph import Graph, build_graph
from .model import Assessment
from .ontology import Ontology, load_ontology
from .resolve import Context
from .sources import SourceSet, readiness
from .vocabulary import Vocabulary, load_vocabulary


class Engine:
    def __init__(self, sources: SourceSet):
        self.sources = sources

    @cached_property
    def catalog(self) -> Catalog:
        return build_catalog(self.sources)

    @cached_property
    def ontology(self) -> Ontology:
        return load_ontology(self.sources)

    @cached_property
    def policy(self) -> dict[str, Any]:
        return load_policy(self.sources.registry_dir, self.sources.rhizo)

    @cached_property
    def questions(self):
        return load_questions(self.sources.registry_dir)[0]

    @cached_property
    def assessments(self) -> list[Assessment]:
        ctx = Context(catalog=self.catalog, sources=self.sources, policy=self.policy)
        return assess_all(self.questions, ctx, self.ontology)

    @cached_property
    def vocabulary(self) -> Vocabulary:
        materials = sorted(
            set(self.catalog.facet_values("reference", "material"))
            | set(self.catalog.facet_values("prediction", "material"))
        )
        return load_vocabulary(self.sources.registry_dir, self.ontology, materials)

    @cached_property
    def graph(self) -> Graph:
        return build_graph(self.ontology, self.assessments, self.vocabulary)

    def readiness(self) -> dict[str, Any]:
        ready = readiness(self.sources, self.catalog.counts())
        for name, entry in self.catalog.adapter_report.items():
            for err in entry.get("errors", []):
                ready["blockers"].append(f"adapter {name} failed: {err}")
        problems = validate_questions(self.questions, self.ontology, self.sources.cited_exists)
        ready["unverified"].extend(unchecked_sources(self.questions, self.sources))
        if problems:
            ready["blockers"].append(f"{len(problems)} question-registry problem(s)")
            ready["registry_problems"] = problems
        ready["ready"] = not ready["blockers"]
        return ready

    def assessment(self, question_id: str) -> dict[str, Any] | None:
        for a in self.assessments:
            if a.question.id == question_id:
                return assessment_to_dict(a, self.ontology)
        return None

    def ask(self, text: str) -> dict[str, Any]:
        return check_answerable(text, self.vocabulary, self.catalog, self.assessments)

    def list_questions(self, verdict: str | None = None, chain: str | None = None) -> list[dict[str, Any]]:
        out = []
        for a in self.assessments:
            if verdict and a.verdict != verdict:
                continue
            if chain and chain not in a.question.bindings.get("chains", []):
                continue
            out.append(
                {
                    "rank": a.rank,
                    "id": a.question.id,
                    "title": a.question.title,
                    "verdict": a.verdict,
                    "coverage": a.coverage,
                    "chains": a.question.bindings.get("chains", []),
                    "next_step": next((st["action"] for st in a.next_steps if not st.get("optional")), None),
                }
            )
        return out
