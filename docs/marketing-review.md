# First marketing iteration — historical review

The messaging in this iteration was rejected. The substantive replacement is
documented in [positioning-2027.md](positioning-2027.md). The validation and
Library observations below describe the first iteration only, not the current
preview or complete current Library state.

Base: current `main` at `1c1f5c1dd52c15f7e2ee132d162e23606ff79fb4`.
Work branch: `redesign/focused-marketing` in this existing repository.

## What changed

The homepage now introduces Lupine as a founder-led research company with
three connected activities: measuring model behavior, separating error sources,
and developing instruments for simulation workflows. Results and a research
conversation are its primary routes. A labelled original vector illustration
contains no experimental data. It requires no animation or GPU runtime.

Results now groups the evidence under four research questions. All fifteen
existing result objects, qualifiers, statuses and anchors are preserved verbatim;
the 547-case negative triage result has been added from the existing source
record. Software evidence sits in its own section with explicit integration and
scientific limits. About and Corrections share the marketing visual system.

The Library remains the knowledge surface. Articles, the Atlas, the hypothesis
ledger, corrections, source records and the LUPI viewer remain reachable. No
Library, Lupi Live, article, research-code, security-setting or deployment changes
are part of this work.

## Provenance and date meaning

The result added to the page is already documented in both the
[December 18 release note](../articles/lupine-1-0-proof-carrying-atomistic-observatory.md)
and the [December 22 program summary](../RESEARCH_DIRECTION.md), which records
547 held-out cases across three domains, with no learned triage policy promoted
under its preregistered matched-budget controls. This redesign does not establish
a new experiment date or independently re-adjudicate that verdict.

Results therefore says **Sources through December 22, 2026**, links both records,
and explicitly distinguishes source publication/update dates from experiment or
review dates. The program-summary link is pinned to the reviewed base revision.
Structured metadata cites that source's update date; it does not infer a new page
publication/review date. The sitemap omits an inferred Results `lastmod`.

## Portfolio gaps supported by the reviewed record

| Gap | Evidence and boundary | Consequence for the public story |
| --- | --- | --- |
| Deployable correction remains open | [Company record](../data/company.json): the CHGNet energy correction is one model, two metals, one facet; the elastic ceiling needs the held-out answer; alloy transfer worsened error. | Present measurement and research instruments. Do not sell a general correction. |
| Broader learned triage did not clear its controls | [Program summary, epistemic record](../RESEARCH_DIRECTION.md#2-current-epistemic-record-proven-vs-negative-vs-open): 547 held-out cases, none of three policies promoted. | Include the negative result alongside the narrower supported findings. |
| New model families remain untested | [Company limitations and FAQ](../data/company.json): newest multi-head, multi-fidelity and confidence-head models have not been tested. | Do not claim coverage of all current models. |
| Independent scientific validation is pending | [Company FAQ](../data/company.json): no Lupine paper has been peer-reviewed or accepted. TMS acceptance concerns a poster, not a paper. | Keep the review-status statement visible; no independent-review claim. |
| Integration validation is narrow | [Release evidence status and engine sections](../articles/lupine-1-0-proof-carrying-atomistic-observatory.md): stock LAMMPS `fix ipi` is CI-tested; CP2K, Quantum ESPRESSO and VASP/ASE snippets are not yet CI-tested. | Separate released software from tested integration coverage and physical accuracy. |
| Desktop distribution assurance is incomplete | [Release distribution disclosure](../articles/lupine-1-0-proof-carrying-atomistic-observatory.md): macOS packaging is ad hoc-signed and not notarized; Windows has no Authenticode signature. | Preserve the disclosure. No signing or security changes were attempted. |
| Founder dependency remains | [How we work](../data/company.json): the program depends on one founder. | Retain the human-accountability and key-person disclosures. |

Public customer adoption, agreed pilots, independent replication and measured lab
savings were not established by the reviewed material. These are unverified
portfolio dimensions, not proven absences. No customer, partner, savings or
physical-certification claim was added. Lean's arithmetic-only boundary remains
verbatim on Results.

Presentation gaps addressed: the old homepage omitted Desktop/lupinectl, led
visitors toward the viewer, and emphasized application-direction essays. The old
Results table mixed prediction, correction, benchmark choices and campaign
outcomes without explaining their relationship. The new structure connects those
activities without treating them as interchangeable kinds of evidence.

## Library symptom investigation — read only

Direct requests to the live Library, main site and configured activity feed
returned HTTP 403 / Cloudflare 1010 from this environment. The reported rendered
state could not be reproduced, and no access settings were changed.

At Library `main` revision
[`1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7`](https://github.com/alexwelcing/lupine-ledger/commit/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7):

- [`content/research-activity.json`](https://github.com/alexwelcing/lupine-ledger/blob/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7/content/research-activity.json)
  contains ten records, all observed October 6, 2026. The newest observation is
  `2026-10-06T20:50:56.056Z`.
- The separate [article bundle manifest](https://github.com/alexwelcing/lupine-ledger/blob/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7/content/latest/manifest.json)
  was generated November 13, 2026. Activity and article-corpus freshness are
  separate facts.
- [`researchActivity.js`](https://github.com/alexwelcing/lupine-ledger/blob/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7/src/researchActivity.js#L138)
  tries a live feed with an eight-second timeout, retains valid saved content
  on failure, or loads the bundled feed. This is a plausible path to October
  content, not an established cause in the affected client.
- October UI source called the panel [Latest research](https://github.com/alexwelcing/lupine-ledger/blob/f7780652cbae0d58309604536be4757cae69786c/src/index.html#L81);
  November source calls it Research activity. That alone proves neither a stale
  deployment nor a cache problem.
- The reported **Research Connections / 0 of 12 reports verified** wording was
  not mapped to the inspected current UI. Current [graph statistics](https://github.com/alexwelcing/lupine-ledger/blob/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7/src/knowledgeGraphView.js#L456)
  count nodes, links, articles and visible nodes. Its [provenance checks](https://github.com/alexwelcing/lupine-ledger/blob/1e148fdc5b1234ac51e54bf823e2aeff6fabf6b7/scripts/build-knowledge-graph.mjs#L79)
  can reject links with missing endpoints, unavailable bytes, stale hashes or
  bad anchors. They are not scientific validation and do not establish the
  reported 0/12 cause.

Further diagnosis needs the affected deployed build/version, exact route, visible
status and feed/graph responses from that client. No Library edit was made.

## Validation and review

- `npm run build:marketing`, repeated, and `node scripts/build-marketing.mjs --check`:
  pass. This Node-only path regenerates the marketing surfaces from canonical
  sources and committed page shells. Its page output was checked against the
  full builder's templates. It is not a substitute for rendering every article.
- `npm run lint`: pass.
- `npm run verify`: pass, including static coverage, images, motion manifests and
  performance budgets. Only the obsolete MOF hero assertions were replaced;
  source assets, evidence, links, sitemap and CSP coverage remain checked.
- Front-door structure and discovery-copy tests: **52 passed**. They cover
  word budgets, every historical result anchor, complete question grouping,
  failures/abstentions, source-date meaning and scientific-copy boundaries.
- Existing Chromium with existing Python Playwright: **24 page/viewport checks**
  across 320, 390, 768, 1024, 1440 and 1920 pixels, with no overflow or page/console
  errors. Six viewport click-throughs verified primary Results navigation,
  question anchors, a historical result anchor, contact navigation, email and
  telephone destinations. 540 internal-link/anchor checks passed. External
  destinations were inspected without sending messages. Core content and
  navigation were also checked with JavaScript disabled.
- `npm run build`: blocked at the article Markdown stack by missing `jsdom`.
  The full `npm test` run had **261 passed, 13 failed, 10 cancelled**; the failed
  entry points and cancelled dependent tests report unavailable packages
  (`jsdom`, `pdf-lib`, `axe-core`, `playwright-core`, `sharp`, `tesseract.js`).
  No package or browser was installed; the requested full gates remain incomplete.

To review locally, use the work branch, run `npm run build:marketing`, then
`PORT=3000 npm run dev`, and inspect `/`, `/results/`, `/about/#contact` and
`/corrections/`. The running personal Cloud preview serves the same pages on
port 3000. It may need a manual restart after the environment sleeps because the
restart-on-wake launcher could not write its state under the environment's
read-only home directory. No deploy or pull request was created.
