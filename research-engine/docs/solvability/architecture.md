# Solvability engine: architecture

Status: staged in lupine-science `research-engine/`, to be ported into
lupine-rhizo as `tools/solvability` (decision record draft).

## Problem

The registered campaigns have failed, abstained or been withdrawn, the public
activity feed has been silent since 2026-10-06, and the open queue is spread
across plans, amendments, deferral files, agendas and the ledger. Each open
item is stuck on something concrete, but nothing in the control plane checks
which items are executable. glim-think's agenda orders tasks by horizon only.
The nightly ontology feedback grades readiness, but only for chains that have
literature hypotheses, and glim-think never reads its output.

## Decision

Add a deterministic, advisory **solvability engine** that resolves the typed
requirements of every open research question against a catalog of what the
Rhizo tree holds, and reports a verdict, a coverage grade, the blockers and
the cheapest next steps. Its design follows an ontology answerability
pre-flight (NVIDIA Auto Ontology's `check_answerable`), adapted to a
scientific registry.

## Components

```text
            questions.v1.json   vocabulary.v1.json   policy.v1.json
                    |                   |                  |
 Rhizo tree --> catalog adapters --> Catalog --> resolvers --> assessments --> report.v1.json
 (data/, registry/,   references        (resources      (one per         (verdict,        latest.md
  campaigns/, code,   predictions        with facets,    requirement      coverage,        D1 rows
  lean-spec/)         capabilities       lineage and     kind)            blockers,        MCP tools
                      registry           certification)                   next steps)
 ledger ontology ------------------------> concepts, chain order, vocabulary terms
```

- `catalog/` adapters read one family of files each and emit resources with
  canonical facets (`facets.py`). Capabilities are derived from code
  constants, not prose.
- `resolve.py` has one resolver per requirement kind. Fail-closed rules:
  uncertified resources never satisfy a requirement; missing roots give
  `unverified`; owner gates give `needs_approval`.
- `assess.py` folds results into verdicts and ranks questions by (verdict,
  unblock effort, steps, known cost, execution effort, value, chain priority).
- `ask.py` is the free-text check: closed-vocabulary extraction, per-term
  coverage, and a joint reference/prediction/calculator check per property.
- `report.py` writes the JSON report and the digest; `--check` regenerates
  and compares bytes. `sqlout.py` writes idempotent D1 rows.
- `mcp_server.py` serves read-only tools over stdio.

## Invariants

1. Advisory only. The engine never writes a status, readiness grade,
   evidence bundle or registry file.
2. No invented data. Unknown names go to `unmapped`; nothing is guessed.
3. Certification gates scoring. Uncited references, absent or mismatched
   sidecars, content-hash mismatches and mock outputs are reported, never
   counted.
4. Deterministic. No clock, network or model calls; sorted output; source
   commits and registry hashes embedded; byte-stable regeneration.
5. No local paths. Roots come from flags or environment variables; all
   reported paths are repo-relative.
6. No self-evidence. Once ported, the engine's own code, tests, docs and
   data sit inside the Rhizo tree; globs, directory requirements, gap
   detectors and the test index that certifies capabilities skip them (a
   '..' spelling is normalized first), so neither a pattern table nor an
   engine test fixture can satisfy a requirement.

## Alternatives considered

- **Run upstream Auto Ontology.** It is built for SQL warehouses
  (Postgres + pgvector, NIM models, text-to-SQL agent). Rhizo's records are
  JSON, CSV, Lean and code constants, not a warehouse, and its evidence rules
  forbid model judgement in the scoring path.
- **Extend `nightly_ontology_feedback.py`.** It grades readiness from
  evidence bundles and is hard-allowlisted to C1/Z1 predicates. Solvability
  is a different question (are the inputs present?) and covers every chain.
  The two stay separate; the engine reads the same inputs.
- **Model-graded triage (Clef).** Useful later for ranking within a verdict,
  but a Clef score is a recommendation and the verdicts here must be
  reproducible from files.

## Consequences

- The question registry becomes a maintained artifact: when a plan names a
  new prerequisite, add it as a requirement so the verdict flips when the
  file lands.
- The verdict counts are a progress measure for unblocking, not for science.
