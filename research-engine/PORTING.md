# Porting the solvability engine into lupine-rhizo

This directory is an overlay of the Rhizo tree: every engine path here is
the path it will have in Rhizo. The engine detects the ported layout itself
(when `registry/claims`, `campaigns/v1` and `data/candidates` sit next to
`tools/`, the Rhizo root defaults to the repository root), so no code
changes are needed to move it.

## 1. Copy the overlay

```bash
research-engine/port.sh ../lupine-rhizo          # dry run: lists what would be copied
research-engine/port.sh ../lupine-rhizo --apply  # copies into the checkout
```

The script refuses to run against anything that does not look like a Rhizo
checkout and never overwrites a file that exists with different content
unless `--force` is given. It copies exactly:

| Staged path | Rhizo path |
| --- | --- |
| `tools/solvability/**` | `tools/solvability/**` |
| `data/solvability/{questions,vocabulary,policy}.v1.json` | same |
| `data/solvability/report.v1.json` | same (regenerate after the port) |
| `docs/solvability/**` | same |
| `schemas/solvability-*.v1.schema.json` | same |
| `python/tests/test_solvability_*.py` | same |

`README.md`, `PORTING.md` and `port.sh` stay behind: they describe the
staging copy.

## 2. Regenerate inside Rhizo

```bash
cd lupine-rhizo
LUPINE_LEDGER_ROOT=../lupine-ledger python -m tools.solvability report --as-of <today>
python -m tools.solvability report --check
cd python && python -m pytest -m unit -q tests/test_solvability_*.py
```

The tests carry `pytestmark = pytest.mark.unit`, so `verify.yml`'s
`python-distill` job collects them with no workflow change.

## 3. Ledger updates in the same pull request

Rhizo's conventions ask for these with a new component:

- `NOTICE.md`: add the design-attribution line from lupine-science's
  `NOTICE.md` (NVIDIA Auto Ontology, Apache-2.0, ideas reimplemented, no code
  copied).
- `tools/README.md`: a row for `tools/solvability` (category: control plane,
  advisory).
- `CHANGELOG.md`: an entry with Why / What / Results / Next. Results are the
  verdict counts from the regenerated report.
- `docs/decisions/00NN-solvability-engine.md`: adapt
  `docs/solvability/architecture.md`.
- `ROOTS.md`: no change (no new root).
- `docs/conjectures/ledger.md`: no change. The engine never moves a status.

## 4. Wire the gate into CI

Add to `verify.yml`'s `evidence-formal-bridge` job, next to
`tools/generate_assumptions.py --check`:

```yaml
- uses: actions/checkout@v4
  with:
    repository: alexwelcing/lupine-ledger
    ref: <the ledger commit recorded in data/solvability/report.v1.json>
    path: _ledger
- run: LUPINE_LEDGER_ROOT=_ledger python -m tools.solvability report --check
```

The workflow in lupine-science (`.github/workflows/research-engine.yml`)
already reads both pinned commits out of the report and does exactly this;
copy its `reproduce` job, minus the Rhizo checkout. Inside Rhizo the report
records the Rhizo root as `{"commit": null, "dirty": null, "self": true}`:
the report describes the commit that contains it, because committing the
report changes HEAD and would otherwise make `report --check` fail on every
regenerate-and-commit cycle. Only the ledger commit is pinned.

The anti-laundering workflow does not need to change: the engine writes
nothing under `registry/`, `snapshots/` or `evidence/`.

## 5. Connect it to the scheduler (phase 2)

These steps change running systems and belong in their own pull requests:

1. **Nightly run.** In `evidence-nightly.yml`, after
   `tools/nightly_ontology_feedback.py`, run
   `python -m tools.solvability report --as-of "$CYCLE_DATE" --out-sql nightly-output/solvability.sql --d1`
   and apply it with `npx wrangler d1 execute glim-ledger --remote --file nightly-output/solvability.sql`.
2. **D1 table.** Add the next free migration number under
   `glim-think/migrations/` with the text from
   `python -m tools.solvability d1-schema`, and mirror it in `schema.sql`
   (bootstrap convention).
3. **Agenda.** Add `glim-think/src/research/solvability.ts` (read the latest
   cycle's rows) and a `solvability-triage` `ResearchWorkflowAdapter` in
   `workflowRegistry.ts`. Map `answerable_now` and `runnable` rows to agenda
   tasks through `insertWorkflowAgendaTasks`, and `gated` and `blocked` rows
   to `repair_input` actions whose reason is the blocker list. Have
   `claimAgendaTasks` prefer solvable rows over the horizon-only order.
4. **Routes.** `GET /research/solvability` and
   `GET /research/solvability/{question_id}`, documented in `src/openapi.ts`.
5. **Agents.** Register the MCP server for agent sessions:
   `{"command": "python", "args": ["-m", "tools.solvability", "mcp"]}`.
6. **Public surfaces.** If a "what we are working on next" view is wanted on
   the Library or the website, publish `exports/solvability/latest.json`
   under a schema and label it Direction, never as a result. Owner gates
   and spend figures are internal planning detail; leave them out of any
   public export.

## 6. After the port

Delete `research-engine/` from lupine-science in the same week, keeping the
`NOTICE.md` attribution only if anything engine-derived remains there.
