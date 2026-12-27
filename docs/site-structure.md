# Site structure

What each source in this repository builds, and the posture every public page
keeps. Moved here from the README on 2026-11-13, when the site was cut to one
question per page.

## One page, one question

| Page            | Question                         | Built from                                                            |
| --------------- | -------------------------------- | --------------------------------------------------------------------- |
| `/`             | What is this, and is it real?    | `public/index.html` (hand-written) plus its generated regions          |
| `/approach/`    | How do we investigate a discrepancy? | `data/company.json` `operatingApproach`, `scripts/lib/marketing-pages.mjs` |
| `/research/`    | What are we investigating? | `scripts/lib/marketing-pages.mjs`, existing evidence rows |
| `/software/`    | Which tools and tested scope? | `scripts/lib/marketing-pages.mjs`, release sources |
| `/contact/`     | How can a useful conversation start? | `scripts/lib/marketing-pages.mjs`, canonical contact facts |
| `/results/`     | What held and what did not?      | `data/company.json` `tested`, `resultGroups`, `instrumentation`, `resultProvenance`, limitations    |
| `/about/`       | Who, how, and how to get in touch | `data/company.json` facts, `howWeWork`, `faq`                        |
| `/corrections/` | What did you retract?            | `data/corrections.json`                                               |
| `/articles/`    | What can I read?                 | `articles/*.md` (`> **Featured:** N` pins up to five under Start here) |

`scripts/lib/discovery.mjs` renders `/results/`, `/about/`, `/corrections/`,
`/llms.txt`, `/feed.xml` and the homepage regions
`<!-- discovery:jsonld -->`, `<!-- discovery:found -->` (one scoped
study, `data/company.json` `featuredStudy` plus its existing result row) and `<!-- discovery:next -->`
(the next public appearance). `scripts/lib/brand-header.mjs` renders the generated
company navigation (Approach · Research · Software · About · Contact), historical
navigation (Home · Results · Articles · About · Library · LUPI) and shared footer.
The homepage uses the same generated index (`discovery:index`) and footer (`discovery:footer`).
`scripts/build-articles.mjs` runs both. The marketing pages use
`public/marketing.css`; the article publication layout remains separate.
The homepage introduces the scientific focus on errors in atomic simulations,
an actual study, model-builder and simulation-team pathways, and a supporting
AI-operated research method. The Library is the distinct knowledge surface.
All article, Atlas and viewer
URLs remain accessible.

`npm run build:marketing` rebuilds only the marketing surfaces and discovery
metadata using Node builtins and committed page shells. `node
scripts/build-marketing.mjs --check` checks source parity without writing.
It does not replace the full article build or its dependency-based tests.
Results shows the newest explicitly cited source update, not an inferred
experiment/review date. Its source citation is pinned to the reviewed revision;
the sitemap does not infer a page modification date from that source update. The word budgets for each page are in
[messaging-canon.md](messaging-canon.md) §9 and are enforced by
`tests/front-door-structure.test.mjs`.

## Homepage motion and preview

The homepage draws an ideal crystal using `public/crystal.mjs`. To regenerate
the three WebP stills and optional silent MP4 in `public/media/`, run
`CHROME_PATH=/path/to/chromium node scripts/render-copper.mjs` with the
repository's Playwright Core and Sharp packages and FFmpeg with libx264.
The standard site build uses the committed media.

`public/marketing-motion.js` maps document scroll to the illustration and
passage controls. Reduced motion and data saving start with static poses.
Ambient movement suspends offscreen, in a hidden tab or under the open index.
Manual pause persists on return. Without scripting, the stills, explanations,
plot and source links remain. The optional MP4 opens separately on request.
The study plot reads `data/figure-4.json`, a projection of the pinned source
manifest. The original figure remains in the article directory.

Use `npm run dev` for the local preview. Verify any hosting edge serves
`video/mp4` and honors single byte requests with `206 Partial Content`,
`Content-Range` and accurate `Content-Length`. An origin returning only
`200` may leave Chrome unable to seek in standalone videos. The homepage
timeline uses document scroll independently of media byte ranges.

## Other sources

- `articles/*.md`: articles, built into `public/articles/` by
  `scripts/build-articles.mjs`. Archived pieces keep their URL behind a dated
  banner and are left out of every index.
- Decks are shared privately and are not part of this site. `/venture`
  redirects to `/about/` (`public/_redirects`, `nginx.conf`).

## Public posture

- No Lupine paper has been peer-reviewed or accepted yet. Say so plainly.
- Quote a number only with the scope and qualifiers its evidence file attaches
  to it, and keep failures beside passes.
- Counts of theorems, commits or articles are not evidence and do not appear
  as headlines. Lean 4 checks the arithmetic and stated inequalities behind
  published numbers; it does not check the physics, the reference data or the
  pipeline.
- No funding statements. Investors appear only in the contact line.
- Correction is a research question here, not a product: it has held only in
  narrow, stated cases.
- When a public claim is retired, add it to `data/corrections.json` with the
  date and the reason. Move detail between pages freely; never drop a
  disclosed failure, abstention or qualifier.

## Licence files

`LICENSE` (code, MIT), `LICENSE-CONTENT.md` and `LICENSE-DATA.md` (first-party
text and data, CC BY 4.0) and `NOTICE.md`. Third-party material keeps its own
terms.

## Container smoke

See [operations.md](operations.md) ("Local Checks").

## Landscape and narrative provenance

[The source-based company strategy](site-strategy-2027.md) records dated
primary sources, observed field developments, the explicitly forward-looking
2027 direction, claim boundaries and the reviewer's Library session observations.
The mission and headline in messaging-canon.md are editorial choices.
