# Authoring solvability questions

The engine answers one thing per research question: can we answer it with
what the Rhizo tree already holds, and if not, what stands in the way? Each
question lives in `data/solvability/questions.v1.json` with the typed
requirements it needs. The engine resolves every requirement against the
catalog (reference values, prediction cells, calculators, models, gates,
claims, manifests, Lean declarations) and against the files on disk.

A requirement must name a precondition that a reviewer could check by hand.
Do not encode a hoped-for result: "a locked panel of at least 5 materials
exists" is a requirement; "the models pass the gate" is not.

## Question fields

| Field | Meaning |
| --- | --- |
| `id` | Lower-case slug, `^[a-z0-9][a-z0-9.-]*$`, stable forever. |
| `title` | Short name, under 80 characters. |
| `question` | The question in one sentence, ending with `?`. |
| `kind` | `campaign`, `hypothesis`, `binding`, `integrity`, `formal`, `chain` or `capability`. |
| `stage` | `idea`, `planned`, `draft`, `prepared`, `registered`, `queued`, `running`, `deferred`, `open`, `abstained`, `stopped` or `unrecovered`. |
| `ledger_status` | Optional. The public ledger status quoted exactly (Supported, Open, Failed, Abstained, Refuted by us, Self-corrected, Withdrawn), with its qualifier. |
| `value` | `confirmatory`, `replication`, `descriptive`, `integrity`, `formal` or `infrastructure`. |
| `effort` | Effort to execute once unblocked: `none`, `S` (under a day), `M` (days), `L` (weeks), `XL`. |
| `bindings` | Ontology ids: `errorTypes` (T1-T7), `emblems` (E1-E9), `materialClasses` (MC1-MC9), `chains` (C1-C11), `acceptanceTests` (Z1-Z11), `dataLevers` (L1-L3), `killCriteria` (K1-K3). |
| `sources` | Rhizo-relative paths that state the question or its blocker. Other roots use a prefix: `ledger:content/...`, `lupine:paper2/...`. Every path in a root this run was given is checked; sources in other roots are listed under readiness `unverified` as not checked. |
| `terms` | Optional extra vocabulary term ids (`property:C44`, `class:perovskites`). |
| `notes` | Optional caveats, quoted from sources where possible. |
| `requirements` | The typed preconditions (below). |

## Requirement kinds

Every requirement has `id` (unique within the question), `kind`, `why` (one
sentence), optional `optional: true` (shown, not scored) and optional
`remediation` (`action`, `kind`, `effort`, `cost_usd`, `compute_hours`,
`note`, `after`) to override the default next step. Remediation kinds: `authoring`,
`data_sourcing`, `certification`, `compute`, `hardware`, `approval`, `formal`,
`provenance_recovery`, `access`, `ingestion`. `after` lists the requirement
ids whose steps must come first (a plan's own order, such as "after the owner
cap is recorded"); a dependency that is already met does not hold a step back.

| Kind | Spec fields | Met when |
| --- | --- | --- |
| `artifact` | `path` or `glob` (a string, or a list matched as any-of; +`min_matches`; never absolute and never with a `..` component, which is `unmet` as malformed), `root` (default `rhizo`), `sidecar` (bool), `count` {`pointer`, `min`}, `must_contain` / `must_not_contain` (regex), `pins` (below), `skip_superseded` | The file exists; the sidecar matches when asked; the count holds; every hash pin matches the bytes it names. A missing root gives `unverified`. A sidecar that is absent or mismatched, or a drifted pin, gives `uncertified`. |
| `reference` | `property` (id or list), `materials` or `class`, `min_materials`, `methods`, `exclude_materials_of` | Enough materials have certified reference values (accepted method plus a citation). `methods` narrows to method ids such as `experiment` or `Heisenberg-fit-published`; `DFT-PBE-spin` and `DFT-PBE-NM` match only rows whose source records that id, since plain `DFT-PBE` says nothing about spin. `exclude_materials_of` lists repository files (prior panels) whose cataloged materials do not count; a listed file that is missing or uncataloged makes the requirement `unmet`. |
| `prediction` | `property`, `materials` or `class`, `models`, `min_models`, `min_materials`, `exclude_materials_of` (as for `reference`) | Enough materials have predictions from enough of the named models. |
| `bound` | same as `prediction` | The predictions are already paired with certified references. |
| `capability` | `capability` (id from `facets.CAPABILITIES`), optional `structure` (string or list, any-of), optional `property` (string or list, all-of) | An evidence-grade calculator or lane exists in code; with `property`, it produces those properties (a GPAW barrier lane does not produce `forces`). The default next step follows the recorded reason: a test for untested code, a port for archived code, a real backend for a mock-only suite. Known gaps are detected when their code lands: statics `compute_*` exports for physics calculators (`build_*` only for the `calc.alloy.sro` structure builder, since a builder produces no property), and top-level function names in `tools/`, `python/` and `gcp/` for `calc.delta.embedding_gpr`, `train.finetune` and `dft.allelectron`, matched on whole name tokens (`define_tuning_grid` is not a fine-tune). Tests decide certification, and the engine's own tests never count. |
| `model` | `model` / `models`, or `feature` (one of `facets.MODEL_FEATURES`: `dispersion`, `magmom`, `soc`, `spin`) | The model is in a backend catalog and usable (pinned, not access-blocked). An unknown feature is `unmet`. The default next step follows the recorded reason: access for an HTTP 403, a canary for a held lane, a manifest pin for an available but unpinned model. A cell-runner lane serves the checkpoint it loads, not the model its id names: the `m3gnet` lane loads `M3GNet-PES-MatPES-PBE-2025.2` by default, so it is `m3gnet-matpes-pbe`, and a requirement for the original `m3gnet` is `unmet` with a hint naming the lane and any hold it carries. The checkpoint is read from the lane's own `if mlip_id == "<id>":` branch; a lane whose checkpoint facets does not know serves no known model until the alias is added, and one with two defaults is recorded as unmapped. A campaigns/v1 `model_id` names a lane too, so its pin certifies the lane's checkpoint. |
| `gate` | `need` (`thresholds` or `license`), `class` (string or list, all-of), `property`, `min_license` | Thresholds exist, or the gate license is at least `min_license`, for every listed class. |
| `claim` | `claim_id`, optional `outcome_in` | The ClaimContract exists, its content hash verifies (otherwise `uncertified`) and its outcome is allowed. |
| `manifest` | `campaign_id`, optional `registered`, `panel_verified`, `targets_exist` | The CampaignManifest exists and its content hash verifies; with `registered`, it is in `registry/campaigns.v1.json`; with `panel_verified`, its locked panel's pin matches; with `targets_exist`, every target ClaimContract exists. |
| `formal` | `declaration` or `declarations` | Each Lean declaration exists in `lean-spec`; one that contains `sorry` is `uncertified`. |
| `approval` | `decision`, optional `record` (an `artifact` spec), `cost_usd` | Never met unless the record exists: this is how owner gates are modelled. A record in a root this run was not given is `unverified`. |
| `compute` | `tier` (see `policy.v1.json`), `vcpu_hours`, `gpu_hours`, `memory_gb`, `hours_unknown`, `budget_from` | The tier is available and the spend fits the autonomy limit. An unknown tier availability gives `unverified`; spend above the limit gives `needs_approval`. With `hours_unknown: true` and no hours, the result is `unverified` ("hours not recorded"), never a `$0.00` met line; an unavailable tier or too little memory is still `unmet`. `tier` may be left out only with `hours_unknown: true`, when no source names where the job runs (`unverified`, "no compute tier or hours recorded"). `budget_from` (with a `tier` and `hours_unknown: true`) names a scored `approval` requirement whose `cost_usd` caps the spend: while that approval is outstanding the compute is `needs_approval`; once it is recorded the compute is `met` at the ceiling and is not counted against the autonomy limit again. An approval caps at most one compute requirement: a second compute naming it is `unmet` as malformed. An optional approval caps nothing. A tierless compute with hours or a `budget_from` is reported, since the resolver cannot use either. |

A requirement missing a field its kind cannot do without (for example a
`capability` without `capability`), or one whose spec cannot be evaluated (a
bad regex, malformed `pins`), resolves `unmet` as malformed instead of
stopping the report. `validate_questions` reports both, and so do `readiness`
and `report`, together with cited sources that do not exist and a
`budget_from` that names no costed, scored approval or shares one with
another compute.

A glob, or a directory given as `path`, never matches the engine's own files
(`tools/solvability/`, `data/solvability/`, `docs/solvability/`, the
`solvability-*` schemas and `python/tests/test_solvability_*.py`) once the
engine lives in the Rhizo tree, and the capability test index skips the
engine's tests: the engine must not satisfy a requirement with its own
pattern tables, test fixtures or docs. Naming one of them as `path` still
works.

### Hash pins

`pins` checks hashes a JSON record keeps against the raw sha256 of the
files they name, so a question never hard-codes today's hash:

```json
{"id": "lock-source", "kind": "artifact", "path": "snapshots/ontology.lock.json",
 "pins": [{"hash_pointer": "/source/sha256", "path": "content/ontology/lupine-ontology.json", "path_root": "ledger"}]}
```

Each pin gives `hash_pointer` and either `path_pointer` (both JSON pointers
into the matched file) or a fixed `path`, with an optional `path_root`.
With `"each": "/evidence_refs"` the pointers are relative to every element of
that array. `skip_superseded` ({`id_pointer`, `supersedes_pointer`}) skips a
record that another matched record supersedes, because immutable records are
fixed by superseding them, not by editing them. Only a successor whose own
content address verifies (the id equals the sha256 of the rest of the record)
can retire a record. A pin path that is absolute or climbs out of its root is
`unmet`.

### Preconditions no source has named yet

When a plan needs a file that no document names yet (a protocol to be
written, a panel to be locked), use an `artifact` `glob` for the pattern the
file would plausibly have and say so in `remediation.note`:
`"Placeholder pattern; no source names the future file."` A reviewer then
knows the glob is not a claimed path. When the precondition is "a registered
campaign other than X", use an `artifact` on `registry/campaigns.v1.json`
with a `must_contain` regex that rejects the existing campaign ids and
accepts the new one; test the regex on both before committing.

Property ids, class ids, model ids and capability ids are the canonical ones
in `tools/solvability/facets.py`. A source name the facet tables do not know
is an error, never a guess.

## Verdicts

The first rule that fires wins:

1. any required input `unmet` or `uncertified`, or no required input at all: **blocked**;
2. any required input `unverified`: **unverified**;
3. any owner decision or over-limit spend outstanding: **gated**. The
   autonomy limit applies to the question's total met compute spend, so a job
   split across requirements is still gated when the sum is over the limit;
4. any compute still to spend: **runnable**;
5. otherwise: **answerable_now**.

Next steps are listed cheapest first, compute (and hardware) steps last
because compute is spent once its preconditions hold, then reordered so each
step follows the steps its `after` names. Requirements in a root this run
was not given share one `checkout:<root>` step, whose `also` lists them;
the step names the flag that supplies the root (`--ledger-root`,
`--extra-root <name>=<path>`), or uses the author's own access or recovery
step when that already names the flag. Any other authored remediation for
such a requirement still follows the checkout, with `after` naming it,
because the work it names may be missing in that root too; a step that
depends on it waits for it, not just for the checkout. When a question
can proceed (answerable_now or runnable), the steps of its non-met optional
requirements that have an authored remediation follow with `optional: true`
(for example the ingestion that would mint the result bundle), built the
same way (a missing root gives its checkout first); they never count toward
`unblock`.

Coverage is `met / required`. Blockers use the line format
`<TAG>: <requirement> | <what is missing>`, where TAG is `INCOMPLETE`
(unmet), `UNCERTIFIED`, `UNVERIFIED` or `APPROVAL` (needs_approval). A verdict is a planning aid:
it is not evidence and never changes a claim, ledger or readiness status.

## Rules for authors

- Quote blockers from the source documents; do not paraphrase them into
  something stronger.
- A file that a plan says is missing is a requirement on that path, so the
  engine will report it as missing and flip the verdict when it lands.
- Model an owner gate as an `approval` requirement, even when the spend is
  small. Model spend as a `compute` requirement with hours, never as a guess
  in prose; when no source records the hours, use `hours_unknown: true` rather
  than leaving the compute out, or the question would skip `runnable`.
- A placeholder `campaign_id` for a future manifest must follow Rhizo's
  campaign naming (`discovery.round-N.zN-<slug>.v1`,
  `correction.round-N.<slug>.vN` or `literature.<id>.v1`, as in
  `campaigns/v1`), not the ClaimContract id pattern, or a real manifest would
  never satisfy it. When the round is not known, use an `artifact` glob such
  as `campaigns/v1/z4*.json` with a `must_contain` on the campaign id instead.
- A precondition the question's own notes call optional must carry
  `optional: true`; an alternative route that the notes accept must not be a
  scored requirement.
- Prefer catalog requirements (`reference`, `prediction`, `bound`,
  `capability`) over `artifact` paths when the question is about coverage of
  a property: they keep working when files move.
- Do not add a question whose answer is already published as a result.
  Failed, abstained and withdrawn campaigns appear only as the follow-up
  question their own record names.
