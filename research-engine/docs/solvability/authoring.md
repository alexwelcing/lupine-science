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
| `sources` | Rhizo-relative paths that state the question or its blocker. Other roots use a prefix: `ledger:content/...`, `lupine:paper2/...`. Every path is checked. |
| `terms` | Optional extra vocabulary term ids (`property:C44`, `class:perovskites`). |
| `notes` | Optional caveats, quoted from sources where possible. |
| `requirements` | The typed preconditions (below). |

## Requirement kinds

Every requirement has `id` (unique within the question), `kind`, `why` (one
sentence), optional `optional: true` (shown, not scored) and optional
`remediation` (`action`, `kind`, `effort`, `cost_usd`, `compute_hours`,
`note`) to override the default next step. Remediation kinds: `authoring`,
`data_sourcing`, `certification`, `compute`, `hardware`, `approval`, `formal`,
`provenance_recovery`, `access`, `ingestion`.

| Kind | Spec fields | Met when |
| --- | --- | --- |
| `artifact` | `path` or `glob` (+`min_matches`), `root` (default `rhizo`), `sidecar` (bool), `count` {`pointer`, `min`}, `must_contain` / `must_not_contain` (regex), `pins` (below), `skip_superseded` | The file exists; the sidecar matches when asked; the count holds; every hash pin matches the bytes it names. A missing root gives `unverified`. A sidecar that is absent or mismatched, or a drifted pin, gives `uncertified`. |
| `reference` | `property` (id or list), `materials` or `class`, `min_materials`, `methods` | Enough materials have certified reference values (accepted method plus a citation). `methods` narrows to method ids such as `experiment` or `Heisenberg-fit-published`. |
| `prediction` | `property`, `materials` or `class`, `models`, `min_models`, `min_materials` | Enough materials have predictions from enough of the named models. |
| `bound` | same as `prediction` | The predictions are already paired with certified references. |
| `capability` | `capability` (id from `facets.CAPABILITIES`), optional `structure` (string or list, any-of) | An evidence-grade calculator or lane exists in code. |
| `model` | `model` / `models`, or `feature` (one of `facets.MODEL_FEATURES`: `dispersion`, `magmom`, `soc`, `spin`) | The model is in a backend catalog and usable (pinned, not access-blocked). An unknown feature is `unmet`. |
| `gate` | `need` (`thresholds` or `license`), `class`, `property`, `min_license` | Thresholds exist, or the gate license is at least `min_license`. |
| `claim` | `claim_id`, optional `outcome_in` | The ClaimContract exists, its content hash verifies (otherwise `uncertified`) and its outcome is allowed. |
| `manifest` | `campaign_id`, optional `registered`, `panel_verified`, `targets_exist` | The CampaignManifest exists and its content hash verifies; with `registered`, it is in `registry/campaigns.v1.json`; with `panel_verified`, its locked panel's pin matches; with `targets_exist`, every target ClaimContract exists. |
| `formal` | `declaration` or `declarations` | Each Lean declaration exists in `lean-spec`; one that contains `sorry` is `uncertified`. |
| `approval` | `decision`, optional `record` (an `artifact` spec), `cost_usd` | Never met unless the record exists: this is how owner gates are modelled. |
| `compute` | `tier` (see `policy.v1.json`), `vcpu_hours`, `gpu_hours`, `memory_gb`, `hours_unknown` | The tier is available and the spend fits the autonomy limit. An unknown tier availability gives `unverified`; spend above the limit gives `needs_approval`. With `hours_unknown: true` and no hours, the result is `unverified` ("hours not recorded"), never a `$0.00` met line. |

A requirement missing a field its kind cannot do without (for example a
`capability` without `capability`) resolves `unmet` as malformed instead of
stopping the report.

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
fixed by superseding them, not by editing them.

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

1. any required input `unmet` or `uncertified`: **blocked**;
2. any required input `unverified`: **unverified**;
3. any owner decision or over-limit spend outstanding: **gated**;
4. any compute still to spend: **runnable**;
5. otherwise: **answerable_now**.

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
  in prose.
- Prefer catalog requirements (`reference`, `prediction`, `bound`,
  `capability`) over `artifact` paths when the question is about coverage of
  a property: they keep working when files move.
- Do not add a question whose answer is already published as a result.
  Failed, abstained and withdrawn campaigns appear only as the follow-up
  question their own record names.
