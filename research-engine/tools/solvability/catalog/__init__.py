"""The resource catalog: every governed binding the engine can score against.

Each adapter module in this package exposes::

    NAME: str
    def scan(sources: SourceSet) -> ScanResult

and returns :class:`~tools.solvability.model.Resource` objects built from one
family of Rhizo files. Adapters translate source names through
:mod:`tools.solvability.facets` and never invent values: a name they cannot
map goes into ``ScanResult.unmapped`` so the gap is reported.

An adapter that raises is recorded as an error (and makes readiness fail
for the kinds it owns); it never silently drops out.
"""

from __future__ import annotations

import importlib
from collections import Counter, defaultdict
from collections.abc import Iterable
from dataclasses import dataclass, field
from typing import Any

from ..model import Resource
from ..sources import SourceSet

ADAPTER_MODULES: tuple[str, ...] = ("references", "predictions", "capabilities", "registry")


@dataclass
class ScanResult:
    resources: list[Resource] = field(default_factory=list)
    unmapped: list[str] = field(default_factory=list)
    errors: list[str] = field(default_factory=list)
    scanned: list[str] = field(default_factory=list)  # display paths read


class Catalog:
    def __init__(self, resources: Iterable[Resource], report: dict[str, Any] | None = None):
        self.resources: list[Resource] = []
        self.by_id: dict[str, Resource] = {}
        self.by_kind: dict[str, list[Resource]] = defaultdict(list)
        for resource in resources:
            if resource.id in self.by_id:
                # Deterministic: the first adapter wins; later duplicates are counted.
                continue
            self.resources.append(resource)
            self.by_id[resource.id] = resource
            self.by_kind[resource.kind].append(resource)
        self.adapter_report: dict[str, Any] = report or {}

    def query(self, kind: str, **facets: Any) -> list[Resource]:
        """Resources of ``kind`` whose facets match every given facet.

        A facet value may be a string or a list (any-of). ``None`` means
        "do not filter on this facet".
        """
        out = []
        for resource in self.by_kind.get(kind, []):
            if all(resource.matches(name, wanted) for name, wanted in facets.items()):
                out.append(resource)
        return out

    def counts(self) -> dict[str, int]:
        return dict(sorted(Counter(r.kind for r in self.resources).items()))

    def facet_values(self, kind: str, facet: str) -> list[str]:
        values: set[str] = set()
        for resource in self.by_kind.get(kind, []):
            values.update(resource.facet_values(facet))
        return sorted(values)


def build_catalog(sources: SourceSet, modules: tuple[str, ...] = ADAPTER_MODULES) -> Catalog:
    resources: list[Resource] = []
    report: dict[str, Any] = {}
    for name in modules:
        entry: dict[str, Any] = {"resources": 0, "unmapped": [], "errors": [], "scanned": 0}
        try:
            module = importlib.import_module(f"{__name__}.{name}")
            result: ScanResult = module.scan(sources)
        except Exception as exc:  # noqa: BLE001 - recorded, never swallowed
            entry["errors"] = [sources.redact(f"{type(exc).__name__}: {exc}")]
            report[name] = entry
            continue
        # Adapter text can carry an OSError's absolute filename: outputs
        # must stay repo-relative.
        for r in result.resources:
            r.certification = sources.redact(r.certification)
            r.note = sources.redact(r.note)
        resources.extend(result.resources)
        entry["resources"] = len(result.resources)
        entry["kinds"] = dict(sorted(Counter(r.kind for r in result.resources).items()))
        entry["unmapped"] = sorted(set(result.unmapped))[:50]
        entry["unmapped_total"] = len(set(result.unmapped))
        entry["errors"] = sorted({sources.redact(e) for e in result.errors})
        entry["scanned"] = len(set(result.scanned))
        report[name] = entry
    resources.sort(key=lambda r: (r.kind, r.id))
    return Catalog(resources, report)
