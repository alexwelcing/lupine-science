# Research engine: solvability

This directory stages a research-engine component for
[lupine-rhizo](https://github.com/alexwelcing/lupine-rhizo). It lives here
until it is ported; it is laid out as an overlay of the Rhizo tree, so the
port is a copy (see [PORTING.md](PORTING.md)). Nothing in this directory is
built into or deployed with the website.

## What it does

The research program has many open questions and most of them are stuck on
something specific: a reference set nobody has cited yet, a lock file a plan
says must exist, a model without the physics a test needs, an owner decision,
a machine with enough memory. The **solvability engine** finds those things
mechanically. For every registered research question it answers:

- **Can we answer it with what we already hold?** It resolves each typed
  requirement (reference values, prediction cells, calculators, models,
  gates, claims, manifests, Lean declarations, approvals, compute) against
  a catalog of everything governed in the Rhizo tree.
- **If not, what exactly blocks it, and what is the cheapest next step?**
  Every unmet requirement carries a remediation with a kind, an effort and,
  where the cost basis allows, a price.

Verdicts, best first: `answerable_now` (all inputs on disk; analysis only),
`runnable` (inputs in hand; compute inside the autonomy budget), `gated`
(technically ready; an owner decision is outstanding), `unverified` (an
input cannot be checked from what this run was given: a missing root,
unrecorded compute hours or tier, or unknown tier availability) and
`blocked`.

It also answers free-text questions nobody registered:

```bash
python -m tools.solvability ask "Can CHGNet predict C44 for halide perovskites?"
```

The latest run against Rhizo is in
[docs/solvability/latest.md](docs/solvability/latest.md) (machine-readable:
[data/solvability/report.v1.json](data/solvability/report.v1.json)).

## What the latest run found

As of 2026-11-28, against lupine-rhizo `03a3c63f1047` and lupine-ledger
`1e148fdc5b12`: of 60 registered questions, 4 are answerable now, 1 is
gated, none is runnable or unverified, and 55 are blocked. Mean coverage
is 0.42. A verdict is a planning aid, not a result.

Answerable now (every input on disk; analysis only, no new compute):

- `z1-guidance-quality-split`: the per-path anatomy of the Z1
  guidance-quality split.
- `ingest-round4-a0-rows`: ingesting the Round-4 a0 negative rows into
  the registry. The optional step is the ingester command that mints the
  bundle.
- `anchor-interval-brackets-ranking`: interval anchors and the
  bracket-driven cross-model cell preference.
- `weak-form-lipschitz-reach`: the Lipschitz and reach definitions for the
  weak acceleration gate.

Gated: `refresh-ontology-lock` is waiting on the owner to decide how a
refreshed lock passes the anti-laundering rule. The live ledger source
retires a corpus document, and `tools/check_status_evidence.py` rejects a
status change that carries no new EvidenceBundle.

The cheapest blocked questions need one or two small steps each:

| Question | Coverage | Next step |
| --- | --- | --- |
| `cross-mlip-ensemble-gain` | 0.80 | Certify the found reference values (per-value citations). |
| `gate-covalent-intermetallic-thresholds` | 0.75 | Add two cubic covalent or intermetallic baseline materials and run their eight cells. |
| `access-uma-model` | 0.67 | Request access to the gated UMA checkpoint repository. |
| `meam-bounded-pr` | 0.60 | Record the duplicate rule and recompute the interval, then certify the found reference values. |
| `z2-soc-mae-ranking`, `z2-tc-prediction` | 0.80, 0.82 | Rebuild and redeploy the Z2 image from the current tree and re-mint `z2_endpoints.lock.json`, which does not record the current panel hash. The scientific run then waits on the owner's execution approval. |

The `lupine` monorepo was not available to this run, so requirements that
live there are unverified, and their questions show a checkout step
first. These are `roster-dedup-qet-tensornet`,
`elastic-blind-correction-16metal`, `pl-r2-h3-allelectron-anchor` and the
optional targets of `bind-metal-elastic-cij`. Run again with
`--extra-root lupine=<path>` to resolve them.

## Where the idea comes from

[NVIDIA Auto Ontology](https://github.com/NVIDIA/auto-ontology) (Apache-2.0)
builds an ontology from enterprise metadata and gives agents a cheap
`check_answerable` pre-flight: grade how much of a question the governed
vocabulary covers and name what it does not, before anyone runs an expensive
query. This engine adapts that design to a scientific registry. It is a
clean reimplementation of the ideas; no upstream code is copied.

| Ontology element | Upstream | Here |
| --- | --- | --- |
| Concept | term with synonyms | ontology ids (T, E, MC, C, Z, L, K) plus canonical properties, classes, models, materials and calculators (`facets.py`, `vocabulary.v1.json`) |
| Mapping | column attributes | catalog resources: every reference value, prediction cell, calculator, model, gate, claim, manifest, panel and Lean declaration, each with lineage |
| Relationship | joins, semantic foreign keys | ontology foreign keys, question bindings and evidence links (`graph.py`, `path` command) |
| Metric | SQL attributes | acceptance predicates, gates and licenses from the registry |
| Lineage | links to source columns | repo-relative path, sha256, sidecar verdict, source commits in every report |
| Certification | expert flags (a UI badge) | a fail-closed gate: an uncited reference, a mismatched sidecar or a mock calculator is reported but never satisfies a requirement |
| `check_readiness` | can this deployment answer anything | roots present, ontology verified, adapters healthy, registry valid |
| `check_answerable` | coverage over question entities | the same 1/n grade, plus a joint reference/prediction/calculator check per property, and uncovered terms always returned |
| MCP, CLI, API | read-only agent tools | `python -m tools.solvability mcp` (stdio, read-only), the CLI, and D1 rows for glim-think |

Two lessons from upstream are built in: certification must gate scoring (it
does here), and uncovered terms must be returned to the caller (they always
are).

## Running it

Python 3.10+, standard library only. From this directory:

```bash
export LUPINE_RHIZO_ROOT=../../lupine-rhizo      # a lupine-rhizo checkout
export LUPINE_LEDGER_ROOT=../../lupine-ledger    # optional: the live ontology
python -m tools.solvability readiness
python -m tools.solvability report --as-of 2026-11-28
python -m tools.solvability list --verdict answerable_now
python -m tools.solvability assess z2-soc-mae-ranking
python -m tools.solvability ask "phonon dispersion of tungsten with MACE"
python -m tools.solvability mcp                  # read-only MCP server on stdio
```

Tests: `python -m pytest python/tests -q -o markers=unit` (set
`LUPINE_RHIZO_ROOT` to also run the real-data tests).

## Layout

| Path | Contents |
| --- | --- |
| `tools/solvability/` | the engine package (catalog adapters under `catalog/`) |
| `data/solvability/questions.v1.json` | the research-question registry with typed requirements |
| `data/solvability/vocabulary.v1.json` | curated synonyms for free-text questions |
| `data/solvability/policy.v1.json` | compute tiers, rates and the autonomy limit (read from Rhizo's cost basis) |
| `data/solvability/report.v1.json` | the latest generated report |
| `docs/solvability/` | the digest, the authoring guide and the architecture note |
| `schemas/solvability-*.v1.schema.json` | JSON Schemas for every file above |
| `python/tests/test_solvability_*.py` | unit and real-data tests |

## What it does not do

It never writes a claim, ledger, readiness or evidence status. A verdict is
a planning aid: it says whether the inputs to answer a question are in hand,
not what the answer is. Status changes still need a new EvidenceBundle
through Rhizo's ingester (anti-laundering rule). Nothing here is published on
lupine.science.
