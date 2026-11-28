"""Data model for the solvability engine.

The engine answers one question per research item: can we answer it with
what we already hold, and if not, what exactly stands in the way?

It borrows its shape from ontology-grounded question answering (an
"answerability" pre-flight that grades how much of a question the governed
vocabulary covers and names what it does not):

* a **Resource** is one governed binding of a concept to something on disk
  (a reference value, a prediction cell, a calculator, a model checkpoint, a
  gate, a claim, a manifest, a Lean declaration). It carries lineage (path,
  hash, sidecar verdict) and a certification flag that *gates* scoring: an
  uncertified resource is reported but never satisfies a requirement.
* a **Requirement** is one typed precondition a research question needs.
* a **RequirementResult** is that precondition resolved against the
  catalog: met, uncertified, unmet, needs_approval or unverified (the
  tri-state "cannot tell from here" is kept separate from "missing").
* an **Assessment** folds the results into a verdict, a coverage grade, the
  blockers and the cheapest next steps.

Nothing here reads a clock, the network or a model. A verdict is a planning
aid: it is not evidence and never changes a claim status.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any

RESOURCE_KINDS: tuple[str, ...] = (
    "reference",  # a reference (ground-truth) value for (property, material)
    "prediction",  # a model prediction for (property, material, model)
    "bound",  # a prediction already paired with a reference (scored cell)
    "capability",  # a calculator / compute lane that can produce a property
    "model",  # an interatomic-potential checkpoint and whether it is usable
    "gate",  # a statistical gate: thresholds or a gate license for (class, property)
    "claim",  # a ClaimContract in the machine registry
    "manifest",  # a frozen CampaignManifest
    "panel",  # a locked candidate panel (with sha256 sidecar)
    "measurement",  # recorded campaign measurement rows
    "formal",  # a Lean declaration
    "hypothesis",  # a typed literature hypothesis
    "artifact",  # any other file the engine was asked to look at
)

REQUIREMENT_KINDS: tuple[str, ...] = (
    "artifact",
    "reference",
    "prediction",
    "bound",
    "capability",
    "model",
    "gate",
    "claim",
    "manifest",
    "formal",
    "approval",
    "compute",
)

# Requirement statuses, best first.
MET = "met"
UNCERTIFIED = "uncertified"
UNMET = "unmet"
NEEDS_APPROVAL = "needs_approval"
UNVERIFIED = "unverified"
REQUIREMENT_STATUSES: tuple[str, ...] = (MET, UNCERTIFIED, UNMET, NEEDS_APPROVAL, UNVERIFIED)

# Verdicts, best first. The rank is the primary sort key of the report.
ANSWERABLE_NOW = "answerable_now"  # everything on disk; no new compute
RUNNABLE = "runnable"  # inputs in hand; needs compute inside the autonomy budget
GATED = "gated"  # technically ready; waits on an owner decision or spend
UNVERIFIED_VERDICT = "unverified"  # depends on something this run cannot see
BLOCKED = "blocked"  # at least one input is missing or uncertified
VERDICTS: tuple[str, ...] = (ANSWERABLE_NOW, RUNNABLE, GATED, UNVERIFIED_VERDICT, BLOCKED)
VERDICT_RANK: dict[str, int] = {v: i for i, v in enumerate(VERDICTS)}

EFFORT_RANK: dict[str, int] = {"none": 0, "S": 1, "M": 2, "L": 3, "XL": 4}

REMEDIATION_KINDS: tuple[str, ...] = (
    "authoring",  # write a contract, preregistration, target family or code
    "data_sourcing",  # find and cite reference values
    "certification",  # add a citation, hash sidecar or review to something that exists
    "compute",  # run cells
    "hardware",  # needs a machine class not available
    "approval",  # an owner decision or spend authorization
    "formal",  # land a Lean declaration
    "provenance_recovery",  # recover a lost snapshot, receipt or source repo
    "access",  # obtain access to a gated model or dataset
    "ingestion",  # bind recorded results into the registry through the ingester
)


@dataclass
class Resource:
    """One governed binding of a concept to something on disk."""

    id: str
    kind: str
    path: str
    facets: dict[str, Any] = field(default_factory=dict)
    certified: bool = True
    certification: str = ""
    count: int | None = None
    lineage: dict[str, Any] = field(default_factory=dict)
    note: str = ""

    def facet_values(self, name: str) -> list[str]:
        value = self.facets.get(name)
        if value is None:
            return []
        if isinstance(value, (list, tuple, set, frozenset)):
            return [str(v) for v in value]
        return [str(value)]

    def matches(self, name: str, wanted: str | list[str] | None) -> bool:
        if wanted is None:
            return True
        wanted_values = [wanted] if isinstance(wanted, str) else list(wanted)
        have = set(self.facet_values(name))
        return any(w in have for w in wanted_values)

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {
            "id": self.id,
            "kind": self.kind,
            "path": self.path,
            "facets": _jsonable(self.facets),
            "certified": self.certified,
        }
        if self.certification:
            out["certification"] = self.certification
        if self.count is not None:
            out["count"] = self.count
        if self.lineage:
            out["lineage"] = _jsonable(self.lineage)
        if self.note:
            out["note"] = self.note
        return out


@dataclass
class Remediation:
    action: str
    kind: str
    effort: str = "M"
    cost_usd: float | None = None
    compute_hours: float | None = None
    note: str = ""
    after: tuple[str, ...] = ()

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {"action": self.action, "kind": self.kind, "effort": self.effort}
        if self.cost_usd is not None:
            out["cost_usd"] = round(float(self.cost_usd), 2)
        if self.compute_hours is not None:
            out["compute_hours"] = round(float(self.compute_hours), 2)
        if self.note:
            out["note"] = self.note
        if self.after:
            out["after"] = list(self.after)
        return out

    @staticmethod
    def from_dict(data: dict[str, Any] | None) -> Remediation | None:
        if not data:
            return None
        return Remediation(
            action=str(data["action"]),
            kind=str(data.get("kind", "authoring")),
            effort=str(data.get("effort", "M")),
            cost_usd=data.get("cost_usd"),
            compute_hours=data.get("compute_hours"),
            note=str(data.get("note", "")),
            after=tuple(str(a) for a in (data.get("after") or ())),
        )


@dataclass
class Requirement:
    id: str
    kind: str
    spec: dict[str, Any]
    why: str = ""
    remediation: Remediation | None = None
    optional: bool = False


@dataclass
class RequirementResult:
    requirement: Requirement
    status: str
    detail: str
    evidence: list[str] = field(default_factory=list)
    remediation: Remediation | None = None
    cost_usd: float | None = None
    # The root this run was not given, when that is why the result is
    # unverified. Not serialized: assess folds these into one checkout step
    # per root.
    missing_root: str | None = None

    def to_dict(self) -> dict[str, Any]:
        out: dict[str, Any] = {
            "id": self.requirement.id,
            "kind": self.requirement.kind,
            "status": self.status,
            "detail": self.detail,
        }
        if self.requirement.why:
            out["why"] = self.requirement.why
        if self.requirement.optional:
            out["optional"] = True
        if self.evidence:
            out["evidence"] = sorted(set(self.evidence))[:12]
            if len(set(self.evidence)) > 12:
                out["evidence_truncated"] = len(set(self.evidence)) - 12
        if self.status != MET and self.remediation is not None:
            out["remediation"] = self.remediation.to_dict()
        if self.cost_usd is not None:
            out["cost_usd"] = round(self.cost_usd, 2)
        return out


@dataclass
class Question:
    id: str
    title: str
    question: str
    kind: str
    stage: str
    requirements: list[Requirement]
    bindings: dict[str, list[str]] = field(default_factory=dict)
    sources: list[str] = field(default_factory=list)
    ledger_status: str | None = None
    value: str = "descriptive"
    effort: str = "M"
    notes: str = ""
    terms: list[str] = field(default_factory=list)


@dataclass
class Assessment:
    question: Question
    results: list[RequirementResult]
    verdict: str
    coverage: float
    blockers: list[str]
    next_steps: list[dict[str, Any]]
    unblock: dict[str, Any]
    rank: int = 0

    def counts(self) -> dict[str, int]:
        counts = {s: 0 for s in REQUIREMENT_STATUSES}
        for r in self.results:
            counts[r.status] += 1
        return counts


def _jsonable(value: Any) -> Any:
    if isinstance(value, dict):
        return {str(k): _jsonable(v) for k, v in sorted(value.items(), key=lambda kv: str(kv[0]))}
    if isinstance(value, (list, tuple)):
        return [_jsonable(v) for v in value]
    if isinstance(value, (set, frozenset)):
        return sorted(_jsonable(v) for v in value)
    return value
