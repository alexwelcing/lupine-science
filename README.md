# lupine.science

Lupine Science studies errors in atomic simulations. Can three errors measured against reference calculations predict the error for a new crystal face?

**Start here:** [RESEARCH_DIRECTION.md](RESEARCH_DIRECTION.md) (2026–2027 research program & non-goals) · [AGENTS.md](AGENTS.md) (contributor & multi-agent guide) · [LUPINE.md](LUPINE.md) (repository map)

This repository builds the public website at <https://lupine.science> (the
homepage, `/results/`, `/about/`, `/corrections/`, the articles, `llms.txt`,
the feed and the sitemap) and deploys it to Cloudflare Pages from `public/`.
Edit the sources, not the generated pages: `data/company.json`,
`data/corrections.json`, `articles/*.md`, `scripts/lib/marketing-pages.mjs`,
and `public/index.html` outside its `<!-- discovery:* -->` regions.

## Local commands

```bash
npm ci
npm run build     # regenerate pages, llms.txt, feed, sitemap and headers
npm run lint
npm run verify    # static checks, article images, motion manifests, perf budget
npm test
npm run dev       # preview at http://localhost:8080/
```

## Links

- Research code, `Lupine` desktop/CLI (`v1.0.0` GA / `v1.1.0` spatial desk) & ledger: <https://github.com/alexwelcing/lupine-rhizo>
- Library: <https://library.lupine.science> · LUPI browser viewer: <https://lupi.live>
- Earlier monorepo history: <https://github.com/alexwelcing/lupine>

Research partners, model builders, press and investors: alex@lupinesci.com.

You can reuse our code (MIT) and our first-party text and data (CC BY 4.0) with attribution and no share-alike obligations; see `NOTICE.md`.

## More

- [docs/site-strategy-2027.md](docs/site-strategy-2027.md) covers the audience, dated sources and portfolio gaps.

- [RESEARCH_DIRECTION.md](RESEARCH_DIRECTION.md): active research pillars, proven/negative/open record, non-goals
- [AGENTS.md](AGENTS.md): contributor gates, boundaries and git worktree workflow
- [docs/site-structure.md](docs/site-structure.md): what each source builds, and the public posture
- [docs/messaging-canon.md](docs/messaging-canon.md): claims, voice, status labels, word budgets
- [docs/operations.md](docs/operations.md): CI, deploy, container smoke and live checks
- [docs/release-checklist.md](docs/release-checklist.md): release gate · [docs/brand-book.md](docs/brand-book.md): visual system · [docs/boundaries.md](docs/boundaries.md): repo boundary
