# Lupine Science — Research Direction (December 2026 → 2027)

> **Status:** Direction (active research program statement; updated 2026-12-22)
> **Posture:** Evidence before claim. No Lupine paper has been peer-reviewed or accepted yet. Correction is a research question here, not a product: it has held only in narrow, stated cases.

Lupine Science measures where machine-learned models of atoms go wrong, against published references and pass/fail gates set in advance, and publishes every verdict, failures included.

This document is the canonical root statement of **what Lupine Science is researching right now (December 2026 through 2027), why, what has held versus failed or remained open, and what we are explicitly not doing**. For contributor gates and repository boundaries, read [AGENTS.md](AGENTS.md) and [docs/messaging-canon.md](docs/messaging-canon.md).

---

## 1. Core Thesis

Machine-learned interatomic potentials (MLIPs) and production atomistic simulators fail silently along **three distinct, separable error modes** in the [Lupine error ontology](https://lupine.science/atlas/):

1. **Hardware, numerical, and floating-point execution defects (`Taxonomy T4`)** — precision loss, catastrophic cancellation in extensive total energies, silent tensor-core mantissa truncation, and GPU neighbor-list integer wraparound that corrupt trajectories without raising `NaN` or runtime exceptions.
2. **Out-of-distribution structural and electronic extrapolation (`Taxonomy T2 / T3`)** — smooth, finite force predictions in coordination shells, core-overlap recoils, shear instabilities, or spin/entropic electronic branches outside the training manifold.
3. **First-principles reference offsets (`Taxonomy T1`)** — systematic exchange-correlation functional shifts (for example, `PAW-PBE` underbinding versus `PAW-r²SCAN` or all-electron `FP-LAPW`) and `0 K`-to-`300 K` thermal/zero-point offsets that contaminate benchmarks when compared directly against room-temperature experiment.

Pooling these discrepancies into a single leaderboard MAE hides execution bugs inside physics benchmarks and confuses functional shifts with architecture accuracy. We build **preregistered benchmarks**, **machine-checked arithmetic and lowered-kernel bounds**, and **zero-Python, coordinate-private laboratory instruments** that separate `T4`, `T2/T3`, and `T1` before a lab commits synthesis time or HPC/DFT campaigns — and we publish every verdict (`PASS` / `Supported`, `ARCHIVE_NEGATIVE` / `Failed`, `REFUSE` / `Abstained`) openly.

---

## 2. Current Epistemic Record: Proven vs. Negative vs. Open

Every public figure carries its tested scope and qualifiers. Full rows and links live at <https://lupine.science/results/> and in [`lupine-rhizo`](https://github.com/alexwelcing/lupine-rhizo); retired claims stay on the record at <https://lupine.science/corrections/>.

| Scope & Question | Tested Panel & Reference | Current Verdict | Key Finding & Boundary |
| --- | --- | --- | --- |
| **Blind fcc `(110)` surface-energy error** | 9 elemental fcc metals × 4 foundation MLIPs (36 cells) | **Supported** *(narrow)* | Error field fitted to 3 non-`(110)` observables predicted blind `(110)` error at $r = 0.906$ (material-clustered 95% CI $0.82\text{--}0.96$; permutation null near $0.44$; significant for three of the four models). Beside CHGNet, energy-only error fell $9.7\% \to 1.5\%$ on Ni and $28.0\% \to 13.7\%$ on Cu (one model, two metals, one facet). |
| **Small-cell vs. supercell elastic parity** | 16 elemental cubic metals, `TensorNet/PBE` | **Supported** *(narrow)* | `1×1×1` primitive cells matched `3×3×3` supercells on elastic-constant error ($14.55$ vs. $14.61\text{ GPa}$ MAE), whereas applying a global correction degraded error to $63.40\text{ GPa}$ (**Failed**). |
| **Surface-energy rankings vs. magnitudes** | 21 materials, 228 published references, 4 foundation MLIPs | **Supported** / **Failed** | Models ranked surface energies accurately ($\text{Spearman } 0.88\text{--}1.00$, **Supported**) while missing magnitudes by tens of percent; apparent cross-model error-direction alignment sat inside a coupling-aware null (**Failed**). |
| **3-Domain electronic-state ambiguity triage** | 547 held-out cases across $-TS$/spin branches, 7-NN local elasticity, and $\mathrm{Li}^+$ migration | **Failed** (`ARCHIVE_NEGATIVE`) | Under preregistered falsification gates and matched DFT reference budgets, **`0 / 3` learned triage policies** cleared trivial geometry/random controls at the 95% cluster-bootstrap lower bound. Kept permanently in the workbench as the house standard for negative results. |
| **Round 4 preregistered correction campaigns** | 30-path $\mathrm{Li}^+$ barriers, rocksalt/perovskite elasticity, catalyst adsorption, magnetism | **Failed** (`3`) / **Abstained** (`1`) | Zero gates passed: barriers missed the $40\text{ meV}$ gate ($135.0\text{--}242.5\text{ meV}$ MAE); rocksalt ($0/4$) and perovskite ($0/1$ post-amendment) corrections failed; catalyst $\Delta$-corrections worsened holdout error; magnetism abstained for lack of spin degrees of freedom. |
| **Round 5 direction-gated barrier correction** | 30-path $\mathrm{Li}^+$ panel (12 disjoint training paths), 4 MLIPs | **Abstained** | All four models abstained at the preregistered direction gate (`REFUSE`); no correction was applied. |
| **Functional-conditioned cubic elastic ceiling** | 16 elemental cubic metals × 4 MatPES MLIPs (128 cases, approximate `r²SCAN` targets) | **Open** *(ceiling only)* | One bias direction per training functional transfers out of sample ($17.84 \to 10.36\text{ GPa}$ MAE *only* when the held-out reference sets the step scale). Blind scaling without seeing the held-out answer remains open; derived moduli are uncertified. |
| **Cross-engine sparse-DFT (`GPAW`) anchor pilot** | 23 of 30 $\mathrm{Li}^+$ migration paths against published `VASP` barriers | **Open** *(same-engine only)* | Missed the preregistered $40\text{ meV}$ cross-code gate ($118.8\text{ meV}$ on path 7; $693.0\text{--}705.7\text{ meV}$ against published `VASP`). Passed only under a labelled post-failure same-engine amendment. |

---

## 3. Active Research Pillars (December 2026 → 2027)

### Pillar 1 — Execution & Precision Verification (`Taxonomy T4` Closure)

Before blaming an interatomic potential for a collapsed migration barrier or a stalled structural relaxation, we close numerical and GPU execution defects down to IEEE-754 arithmetic and lowered CUDA assembly:

- **Catastrophic `FP32` cancellation & `TF32` drift**: Subtracting two extensive `FP32` total energies erases small intensive energy differences at routine supercell sizes (reaching a `65.6 meV` single-ULP quantization floor near $10^5$ atoms, and erasing a `1.179750 meV` gap inside a `1.5 meV` gate across `174 → 0` out-of-tolerance pairs in the bundled 1,238-pair lithium halide study when total energies are rounded to 32 bits prior to `FP64` subtraction). Default tensor-core `TF32` (10-bit mantissa) arithmetic similarly stalls tight alloy relaxations, while signed `int32` GPU edge-stride indexing silently wraps above model-specific atom thresholds (`4,279` in `eSEN`, `34,952` in `Orb-v3`, `46,603` in `MACE`, `83,886` in `PET`).
- **Paired `Lean 4` & `TensorLean` PTX attestation**: `lean-spec` (in `lupine-rhizo`) verifies published arithmetic inequalities, `LPT2` coordinate quantization envelopes, and physical barrier/regime bounds, paired with `TensorLean` models of lowered CUDA PTX kernels (`exports/ptx-kernel-certificates.v1.json`) and runtime `libcuda` `ptx_sha256` digest checks.
- **Exact formal-methods boundary**: *Lean 4 checks the arithmetic and stated inequalities behind published numbers; it does not check the physics, the reference data or the pipeline.*

### Pillar 2 — Multi-Model Error Geometry & Paired First-Principles Anchors (`Taxonomy T1` vs. `T2`, TMS 2027)

To separate exchange-correlation reference shifts (`T1`) from true architectural and out-of-distribution errors (`T2`), our 2027 elasticity program anchors open-weight MLIPs against a **4-Tier First-Principles & Experimental Ladder**:

1. **`300 K` Experimental Ultrasonic Elasticity** (room-temperature + zero-point experimental anchor)
2. **`0 K` `GPAW PAW-PBE`** (matched GGA projector-augmented-wave anchor)
3. **`0 K` `GPAW PAW-r²SCAN`** (matched meta-GGA anchor)
4. **`0 K` `Elk FP-LAPW` All-Electron** (pseudopotential-free linearized augmented plane-wave benchmark)

Across both 15–16 elemental cubic metals and general **$6\times 6$ Kelvin-notation anisotropic non-cubic crystals** (`Ti` HCP with five independent $C_{ij}$, monoclinic/tetragonal `ZrO₂`, and orthorhombic olivine `LiFePO₄` with nine independent $C_{ij}$), we decouple functional variance ($S_{\mathrm{func}}$) from cross-architecture consensus and residual variance ($S_{\mathrm{arch}}$) and audit full $6\times 6$ Born mechanical stability ($\lambda_{\min}(K) > 0$) under finite shear.

*TMS2027 disclosure:* A poster abstract was accepted for TMS2027 (Orlando, 14–18 March 2027). It is a conference presentation, not a peer-reviewed paper. The accepted abstract described a universal error "hyper-ribbon"; our coupling-aware permutation record no longer supports that claim ([retired on `/corrections/`](https://lupine.science/corrections/#tms-abstract)), and the proceedings manuscript replaces it with narrower, stratified measurement claims.

### Pillar 3 — Electronic-State Ambiguity & Pre-Registered Falsification (`Taxonomy T2 / T3`)

Standard atomistic potentials map nuclear coordinates $(\mathbf{R}, Z)$ to a single scalar potential energy surface, leaving an irreducible ambiguity whenever near-identical geometries represent distinct electronic, magnetic, or entropic regimes:

- **Targeted ambiguity regimes**: Metallic electronic-entropy smearing ($-TS$) and collinear/non-collinear spin-branch switching, 7-nearest-neighbor local elastic heterogeneity, and transition-metal oxide $\mathrm{Li}^+$ migration saddle triage.
- **Falsification-first protocol**: Every candidate diagnostic or triage policy is preregistered against matched-budget controls (random selection and trivial geometry baselines) using 95% cluster-bootstrap confidence intervals, automated `0.00 CCU/hr` cloud GPU teardown verification at run completion, and Lean-checked arithmetic receipts.
- **Standard for negative results**: Our 547-case, 3-domain evaluation (`0/3` learned triage policies promoted; locked as `ARCHIVE_NEGATIVE`) establishes the template for 2027 runs: negative verdicts are preserved permanently in code and public ledgers rather than discarded or tuned past the gate.

### Pillar 4 — Zero-Python Lab Instrumentation & Spatial 4D Observatory (`Lupine v1.0` → `v1.1`)

Measurement findings only help a working simulation lab if they run inside real HPC and workstation workflows without Python environment fragility or coordinate exfiltration:

- **`#![forbid(unsafe_code)]` Rust Core & Coordinate Privacy**: `lupine-protocol`, `lupine-atomistic`, and `lupine-lab` (`lupine-rhizo/distill/`) implement `O(N)` skewed triclinic Minimum-Image Convention (MIC) spatial hashing, `FP64`-prewhitened Cholesky `CALM γ` out-of-distribution scoring (`lupinectl fit-calm`), and the `LPT2` binary trajectory codec (`≤ 250,000` atoms per frame). Zero raw atomic coordinates leave the lab perimeter; optional durable ledger receipts carry only SHA-256 commitments and scalar metrics.
- **Single-Binary `lupinectl` & Pre-Commit `i-PI` Proxy**: `lupinectl` ships as a static `musl` / native binary (`qualify`, `watch`, `exec` POSIX `-pgid` MPI/SLURM supervisor, `fit-calm`, and `serve-ipi`). In `serve-ipi` proxy mode, `lupinectl` sits between an upstream `i-PI` or ASE `SocketIOCalculator` integrator and downstream force engines, inspecting skewed triclinic $r_{\min}$ and `CALM γ` on every `POSDATA` frame *before* returning `FORCEREADY` — routing core overlaps or out-of-distribution steps to a certified `FP64` engine or a $C^2$-quintic-switched ZBL short-range shield and writing `0600` `.extxyz` DFT relabel pockets. **Stock `LAMMPS` (`fix ipi`) is CI-tested end-to-end on every push and pull request**; `CP2K`, `Quantum ESPRESSO`, and `VASP`/`ASE` socket templates share the `i-PI` wire protocol and are documented as not yet CI-tested.
- **Spatial 4D Observatory (`Lupine v1.0.0` GA → `v1.1.0` Spatial Specimen Desk)**: Built on the `Lupine` Native Shell (`nsh`) with dual native Rust `Painter` and WebGL2 GLSL ES 3.00 `<lupi-stage>` rendering (`[hkl]` crystallographic cross-sections, Wigner–Seitz defect occupancy, Stukowski adaptive CNA, Marching-Tetrahedra `CALM γ` and $\mathrm{Li}^+$ percolation glass isosurfaces, $g(r)$ RDF, and `2`/`3`/`4`-atom MIC metrology). Following the [`desktop-v1.0.0` GA release](https://lupine.science/articles/lupine-1-0-proof-carrying-atomistic-observatory/), active `v1.1.0` work on `lupine-rhizo` reorganizes the workbench into a full-viewport (`100vw × 100vh`) four-lens spatial atrium (`I · Observatory`, `II · Elastic Matrix`, `III · Precision & PTX`, `IV · Ledger & Proofs`) with `<lupi-stage>` 100% above the fold on boot.

---

## 4. Explicit Non-Goals & Retired Tracks

To prevent contributor drift or revival of superseded summer 2026 explorations, the following tracks are explicitly **out of scope**:

- **No closed-weight model dependencies where open weights exist**: Active benchmarks and sidecars target open-weight potentials (`GRACE`, `MACE`, `PET`, `eSEN`, `Orb`, `MatPES`) with reproducible local/container weights rather than opaque API-only checkpoints.
- **No Python required in production lab supervision loops**: `lupinectl` and the `Lupine` desktop observatory remain zero-Python binaries. Python is used only for upstream MLIP model execution in external force engines and offline benchmark/figure tooling.
- **No cloud ingestion of raw partner-lab atomic coordinates**: `lupine.science` and optional cloud ledgers never accept or store private atomic coordinates; coordinate-leak schema guards fail closed.
- **No post-hoc gate loosening**: When a learned correction or triage policy fails preregistered matched-budget controls, we record `ARCHIVE_NEGATIVE` / `Failed` or `Abstained`. Any follow-up hypothesis requires a newly preregistered gate on held-out data.
- **No retired pitch decks, funding claims, or bare theorem-count headlines**: Public venture decks (`/venture` → `301 /about/`), funding status statements, brand-exploration media web apps, unverified "universal correction vector" / "hyper-ribbon" claims, and bare theorem-count badges remain permanently retired per [docs/messaging-canon.md](docs/messaging-canon.md) and [`/corrections/`](https://lupine.science/corrections/).

---

## 5. Multi-Repository Map

| Surface / Repository | Role & Ownership Boundary |
| --- | --- |
| **[`lupine-science`](https://github.com/alexwelcing/lupine-science)** (<https://lupine.science>) | Public front door: homepage, `/results/`, `/about/`, `/corrections/`, `/atlas/`, `data/company.json`, `data/corrections.json`, articles, evidence records, and static/media verifiers. Presents scoped results; never adjudicates claims. |
| **[`lupine-rhizo`](https://github.com/alexwelcing/lupine-rhizo)** | Scientific & engineering control plane: `#![forbid(unsafe_code)]` Rust crates, `lupinectl` CLI (`serve-ipi`), `Lupine` Desktop (`desktop/` `nsh` + `<lupi-stage>`), `lean-spec/` formal arithmetic & PTX models, preregistered campaigns, hypothesis ledger, and replication kits. |
| **[`lupine-ledger`](https://github.com/alexwelcing/lupine-ledger)** (<https://library.lupine.science>) | Standalone Library reader consuming versioned, hash-verified `library-content.v1` exports from `lupine-rhizo`. |
| **[`Lupi`](https://github.com/alexwelcing/Lupi)** (<https://lupi.live>) | Zero-install browser structure and LAMMPS dump viewer for WebGPU-capable browsers. |
| **[`lupine`](https://github.com/alexwelcing/lupine)** | Earlier monorepo retained as a frozen historical archive. |

Research partners, model builders, press and investors: alex@lupinesci.com.

You can reuse our code (MIT) and our first-party text and data (CC BY 4.0) with attribution and no share-alike obligations. Third-party material keeps its own terms; see [NOTICE.md](NOTICE.md).
