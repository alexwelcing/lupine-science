# Contributor & Multi-Agent Guide (`lupine-science`)

Orientation and mandatory verification gates for human authors and AI engineering/research agents (Claude Code Opus 5.6, Antigravity, Hermes) working in `alexwelcing/lupine-science`.

Read **[RESEARCH_DIRECTION.md](RESEARCH_DIRECTION.md)** first for the active December 2026 → 2027 research program, epistemic record, and retired tracks, then read **[docs/messaging-canon.md](docs/messaging-canon.md)** and **[docs/boundaries.md](docs/boundaries.md)** before editing any copy.

## 1. Repository Ownership Boundary

`lupine.science` presents results with their scope qualifiers; it does not produce or adjudicate scientific claims.

| Belongs in `lupine-science` (this repo) | Belongs in [`lupine-rhizo`](https://github.com/alexwelcing/lupine-rhizo) (sibling control plane) |
| --- | --- |
| Public website (<https://lupine.science>): `/`, `/results/`, `/about/`, `/corrections/`, `/atlas/`, `/contact/` | `#![forbid(unsafe_code)]` Rust crates (`lupine-protocol`, `lupine-atomistic`, `lupine-lab`) and `lupinectl` CLI (`qualify`, `watch`, `exec`, `fit-calm`, `serve-ipi`) |
| Canonical public metadata: `data/company.json` and `data/corrections.json` | `Lupine` Desktop (`desktop/` Native Shell `nsh` + WebGL2 `<lupi-stage>` 4D Observatory, `v1.0.0` GA → `v1.1.0` spatial atrium slices) |
| Public articles & release monographs (`articles/*.md`), evidence records, and discovery feeds (`/llms.txt`, `/feed.xml`, `/sitemap.xml`) | `lean-spec/` formal arithmetic, `LPT2` quantization bounds, and `TensorLean` PTX models |
| Build scripts (`scripts/`), Cloudflare Pages config (`wrangler.toml`, `public/_headers`, `public/_redirects`), and static/media/copy tests (`tests/`) | Preregistered benchmark campaigns, DFT/MLIP runners, raw/derived evidence ledgers, and replication kits |

Related standalone surfaces: **[`lupine-ledger`](https://github.com/alexwelcing/lupine-ledger)** (<https://library.lupine.science>, Library reader consuming `library-content.v1` bundles) and **[`Lupi`](https://github.com/alexwelcing/Lupi)** (<https://lupi.live>, browser structure viewer).

## 2. Edit Sources, Never Generated Output Alone

1. **Company facts, `/results/`, `/about/`, `/llms.txt`, `/feed.xml`, and homepage discovery blocks**: edit `data/company.json` (and `public/index.html` *outside* `<!-- discovery:* -->` regions), then run `npm run build`.
2. **Retractions and retired claims (`/corrections/`)**: append to `data/corrections.json` (`Was` / `Now` / `Why` with retirement date; entries are added, never dropped), then run `npm run build`.
3. **Articles (`/articles/<slug>/`)**: edit `articles/<slug>.md` and `public/articles/styles.css`. `scripts/build-articles.mjs` sanitizes raw HTML through `scripts/lib/article-markdown.mjs` (`ALLOWED_RAW_HTML` tag/attribute allowlist — no `<script>`, no inline `<svg>`, no inline `style=` attributes) and stamps a deterministic SHA-256 query hash on `/articles/styles.css?v=<hash>`.

## 3. Mandatory Pre-PR Verification Gates

Every pull request must pass all five local gates cleanly before merge:

```bash
npm run build && npm run build   # 1. Deterministic build: second pass must yield `git diff --exit-code` == 0
git diff --exit-code             #    (after staging or committing regenerated public/ files)
npm run lint                     # 2. JS/MJS syntax, 2-space indentation, zero trailing whitespace
npm run verify                   # 3. Static links, CSP script hashes, <350 KB/JPEG, <2,560 KB page budget
npm test                         # 4. Full test suite (copy guards, word budgets, Gate 5, security, /venture 301)
```

### Critical Guardrails Enforced by `lint`, `verify`, and `test`

- **Gate 5 — Zero Hand-Typed Lean Theorem Totals**: Never hand-type Lean theorem or declaration totals anywhere in prose, headings, share text, or metadata. Counts of theorems, commits, or articles are not evidence (`tests/theorem-count.test.mjs`, `tests/discovery-copy.test.mjs`). Whenever Lean 4 is discussed, state its exact boundary: *"Lean 4 checks the arithmetic and stated inequalities behind published numbers; it does not check the physics, the reference data or the pipeline."*
- **House Canon & Word Budgets (`docs/messaging-canon.md`)**:
  - Lead with scope (what was tested, on what panel, against which reference) before stating the outcome, and keep failures and abstentions beside supported results.
  - State peer-review status plainly: *"No Lupine paper has been peer-reviewed or accepted yet."* Never write *"submitted to"*, *"accepted at"*, or *"published in"* for Lupine manuscripts (`scripts/check-static.mjs`).
  - Use replacement vocabulary (`docs/messaging-canon.md` §6): write *"evidence record"* in prose (never retired pack terminology), write *"correction clearance"* in prose, make zero physical-property certification claims, publish **zero funding statements**, mention investors *only* in the canonical contact line (`Research partners, model builders, press and investors: alex@lupinesci.com.`), and write public copy as *"we"* or *"Lupine Science"* (never *"the team"* or internal agent/stage names).
  - Respect enforced front-door budgets (`tests/front-door-structure.test.mjs`): homepage `≤ 350` visible words, `/about/` `≤ 450` visible words, `/results/` rows `≤ 45` words, `/corrections/` entries `≤ 60` words, and `README.md` `≤ 45` lines.
- **Asset & Cold-Load Budgets (`npm run verify`)**: Every article raster JPEG must stay `< 350 KB` with verified dimensions (`scripts/verify-article-images.mjs`), and total cold page weight must stay within `< 2,560 KB` (`scripts/perf-budget.mjs`). Self-host all fonts under `public/fonts/` (never link Google Fonts).
- **Zero OPSEC / Workstation Leaks**: Never commit local filesystem paths, workstation usernames or hostnames, internal agent directory names, Tailscale domains, preview Worker subdomains, signed URL tokens, or tenant identifiers in any source file, test fixture, commit message, or pull request description.

## 4. Multi-Agent Git Worktree Workflow

Multiple human and AI contributors operate concurrently across Lupine repositories. To prevent dirty-checkout drift and merge collisions:

1. **Keep the primary checkout clean on `main`**: Do not leave experimental branches, untracked media scratch directories, or uncommitted edits in the main checkout; keep it fast-forwarded to `origin/main` (`git pull --ff-only origin main`).
2. **One isolated worktree per task**:
   ```bash
   git fetch origin --prune
   git worktree add -b <type>/<short-topic> <scratch-worktree-path> origin/main
   ```
3. **Commit regenerated `public/` artifacts alongside source edits**: CI (`Build site` → `Deploy` in `.github/workflows/ci.yml`) runs `npm run build`, `npm run lint`, and `npm run verify`, then deploys `public/` directly to Cloudflare Pages (branch preview on PRs, production on `main`).
4. **Land and clean up**: Wait for all GitHub Actions checks (`Build site` and `Deploy`) to pass 100%, squash-merge to `main`, fast-forward the primary `main` checkout, and remove the temporary worktree (`git worktree remove <scratch-worktree-path>`).
