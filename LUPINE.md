# Lupine repositories

Lupine Science measures where machine-learned models of atoms go wrong, against
published references and pass/fail gates set in advance, and publishes every
verdict, failures included.

**Start here:** [RESEARCH_DIRECTION.md](RESEARCH_DIRECTION.md) (December 2026 → 2027 research program, epistemic record & non-goals) · [AGENTS.md](AGENTS.md) (contributor & multi-agent guide)

## This repository

**lupine-science** (<https://github.com/alexwelcing/lupine-science>) builds the
public front door at <https://lupine.science>: the homepage, `/results/`,
`/about/`, `/corrections/`, `/atlas/`, company facts, articles, and evidence
records. Decks are shared privately and are not part of this site.

## Related repositories and instruments

- **lupine-rhizo**: <https://github.com/alexwelcing/lupine-rhizo>. Scientific
  and engineering control plane: `#![forbid(unsafe_code)]` Rust crates
  (`lupine-protocol`, `lupine-atomistic`, `lupine-lab`), benchmark runners,
  preregistrations, replication kits, the hypothesis ledger, and `lean-spec`
  formal arithmetic and lowered-PTX checks.
- **Lupine Desktop & `lupinectl`** (developed in `lupine-rhizo` `desktop/` and
  `distill/`; [`desktop-v1.0.0` GA release](https://github.com/alexwelcing/lupine-rhizo/releases/tag/desktop-v1.0.0),
  with the `v1.1.0` full-viewport Spatial Specimen Desk in active development):
  zero-Python Native Shell (`nsh`) + WebGL2 `<lupi-stage>` 4D Atomistic
  Observatory (`LPT2` trajectories, zero raw coordinates leaving the lab) and
  the static `lupinectl` CLI (`qualify`, `watch`, `exec` `-pgid`, `fit-calm`,
  and `serve-ipi` pre-commit `i-PI` socket proxy CI-tested against stock
  `LAMMPS fix ipi`).
- **lupine-ledger**: <https://github.com/alexwelcing/lupine-ledger>. Standalone
  Library reader at <https://library.lupine.science>, built from versioned
  `library-content.v1` exports.
- **Lupi**: <https://github.com/alexwelcing/Lupi>. LUPI, the zero-install
  browser structure viewer at <https://lupi.live>.
- **lupine**: <https://github.com/alexwelcing/lupine>. Earlier monorepo, kept
  as a historical archive.

## Contract

Claims, preregistrations, and raw evidence live with the research code and data
in `lupine-rhizo`. This site quotes them with their scope qualifiers and links
back; it does not create or adjudicate new scientific results.
