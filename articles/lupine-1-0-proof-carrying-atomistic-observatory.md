# Lupine 1.0: A Proof-Carrying 4D Atomistic Observatory and In-Flight Simulator Guard

> **Type:** Release note
> **Date:** 2026-12-18
> **Deck:** A pure-Rust desktop, browser, and CLI suite for inspecting 4D atomistic trajectories, interposing a pre-commit i-PI socket proxy between an integrator and force engines before a bad step commits, and keeping raw atomic coordinates inside the lab.
> **Summary:** Lupine 1.0 ships a zero-Python Rust and WebGL2 4D observatory (lupi-stage and native Painter), a pre-commit binary i-PI socket proxy and driver (lupinectl serve-ipi, CI-tested end-to-end against stock LAMMPS fix ipi behind an i-PI integrator) with POSIX process-group MPI/SLURM supervision and zero-coordinate telemetry, runtime CUDA PTX SHA-256 attestation against 30 TensorLean-audited kernels, a four-tier paired-DFT elastic baseline switcher with general 6×6 Kelvin non-cubic Born stability, and a 547-case three-domain ambiguity explorer reporting 0 of 3 learned triage policies promoted under preregistered falsification gates.
> **Status:** Published
> **Evidence Status:** Software release note for Lupine 1.0.0 (MIT code; CC BY 4.0 first-party text and data). Lean 4 checks the arithmetic and stated inequalities behind published numbers, LPT2 quantization bounds, and lowered PTX kernel models; it does not check the physics, the reference data or the pipeline. In-flight i-PI proxy routing is CI-tested against stock LAMMPS (fix ipi); CP2K, Quantum ESPRESSO, and VASP/ASE downstream snippets use the same standard i-PI wire protocol and are not yet CI-tested. In the bundled 547-case three-domain ambiguity evaluation, 0 of 3 learned triage policies cleared preregistered matched-budget controls at the 95% cluster-bootstrap lower bound (recorded as ARCHIVE_NEGATIVE). Not peer-reviewed.
> **OG Image:** /articles/lupine-1-0-proof-carrying-atomistic-observatory/hero.jpg
> **Ontology:** T1, T2, T3, T4, E4, MC3, MC4, MC7

<p class="lead">Modern atomistic discovery pipelines run foundation machine-learned interatomic potentials alongside classical and first-principles simulators across tens of thousands of GPU hours before a human ever inspects a trajectory. When a relaxation stalls, a barrier collapses, or a high-energy recoil unphysically overlaps two atomic cores, the simulator rarely crashes — it returns smooth numbers for the wrong calculation. Lupine 1.0 is a pure-Rust, zero-Python observatory and in-flight execution guard built to measure, visualize, and intercept those failures before a lab commits synthesis time or DFT budget to an artifact.</p>

<div class="cta">
  <p><strong>Get Lupine 1.0.0:</strong> Native Linux, macOS Universal, Windows x64, static musl CLI binaries (lupinectl), Cloudflare WebAssembly bundle, and self-contained offline HTML replay.</p>
  <a href="https://github.com/alexwelcing/lupine-rhizo/releases/tag/desktop-v1.0.0">Download Lupine 1.0.0 on GitHub Releases →</a>
</div>

## 1. Why Simulation Labs Need an Execution & Geometry Trust Layer

Foundation machine-learned interatomic potentials (`GRACE`, `MACE`, `PET`, `eSEN`, `Orb`) and production simulation engines (`LAMMPS`, `VASP`, `CP2K`, `Quantum ESPRESSO`, `TorchSim`) fail silently across three distinct axes in the [Lupine error ontology](/atlas/). Treating every discrepancy between a predicted property and experiment as "model accuracy" conflates bugs in floating-point execution, extrapolation outside the training manifold, and shifts in the underlying quantum-mechanical reference:

- **Taxonomy T4 — Numerical and hardware execution defects.** At $10^5$ atoms (a total cohesive energy near $-5.5 \times 10^5\text{ eV}$), subtracting two `FP32` total energies suffers a single-ULP cancellation floor of `65.6 meV` — wider than an entire `40 meV` solid-state battery $\mathrm{Li}^+$ migration-barrier tolerance, erasing transition-state energetics before the potential's physics is even tested. On NVIDIA tensor cores, default TensorFloat-32 (`TF32`, 10-bit mantissa) rounding introduces directional force noise that stalls alloy vacancy relaxations and climbing-image saddle searches well above their true force tolerances. Worse, 32-bit signed (`int32`) GPU neighbor-list and message-passing edge strides wrap silently at routine supercell sizes across current foundation architectures: `4,279` atoms for `eSEN / UMA-L` ($L_{\max} = 6$), `34,952` atoms for `Orb-v3`, `46,603` atoms for `MACE-MP-0-L`, and `83,886` atoms for `PET-OAM-XL`. None of these failures necessarily raises a NaN or a CUDA runtime exception.
- **Taxonomy T2 & T3 — Out-of-distribution architectural extrapolation.** Equivariant graph potentials remain smooth and differentiable far outside the coordination shells and bond lengths present in their training corpora. During primary knock-on atom (`PKA`) radiation cascades, grain-boundary shear, or disordered battery interphase hops, interatomic separations below $1.45\text{ \AA}$ or rare coordination topologies can enter unvisited regions where learned repulsion softens instead of stiffening, or where crystal shear modes quietly violate Born mechanical stability.
- **Taxonomy T1 — DFT exchange-correlation reference shifts.** Even an exact emulator reproduces the bias of the functional it was trained on. Comparing a `PAW-PBE`-trained potential against a `300 K` ultrasonic elastic constant or a `PAW-r²SCAN` benchmark mixes GGA underbinding and zero-point/thermal softening with true emulator error unless every evaluation is anchored to a matched first-principles baseline.

Separating these three failure modes requires an instrument that couples directly to live simulators without invading their software stack, inspects local 3D geometry in $O(N)$ time per frame, and verifies its own numerical pipeline down to lowered GPU assembly.

## 2. Live Walkthrough — The 4D Proof-Carrying Atomistic Observatory

Lupine 1.0 unifies trajectory qualification and interactive 3D/4D structural analysis across desktop and browser targets. The WebGL2 stage (`lupi-stage`, a zero-dependency `229 KiB` ES-module engine written in GLSL ES 3.00) and the native Rust desktop `Painter` share the exact `#![forbid(unsafe_code)]` analysis kernel (`lupine-atomistic`) and the `LPT2` binary trajectory codec (`lupine-protocol::lptraj`). `LPT2` streams and seeks trajectories up to `250,000` atoms using delta-quantized keyframes with automatic periodic re-anchors, triclinic cell-deformation tracking, per-atom force magnitudes, and `T4` precision-divergence vectors.

<figure class="article-screen-recording" aria-labelledby="rec-observatory-caption">
  <video controls muted loop playsinline preload="metadata" width="1600" height="1000" poster="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour-poster.jpg" aria-label="Lupine 1.0 4D Atomistic Observatory three-act WebGL2 walkthrough">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.webm" type="video/webm">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.mp4" type="video/mp4">
    <p>Your browser does not support HTML5 video. <a href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.mp4" download>Download the MP4 screen recording</a>.</p>
  </video>
  <figcaption id="rec-observatory-caption">Screen Recording 1 — Three-act WebGL2 walkthrough of the Lupine 1.0 4D Atomistic Observatory: (1) Cu256 primary knock-on recoil with a live (111) crystallographic cross-section plane and CALM γ histogram colorbar; (2) 623-atom Li₆PS₅Cl argyrodite solid electrolyte in X-Ray Bulk mode with Marching-Tetrahedra 3D Li⁺ percolation channels; (3) 251-atom BCC-Fe ⟨110⟩ split-interstitial dumbbell colored by adaptive CNA crystal phase with 3-atom triclinic MIC angle metrology (θ = 132.4°) and live g(r) RDF.</figcaption>
</figure>

Every sphere and bond in `lupi-stage` is ray-cast analytically per pixel from compact point and oriented-quad impostors rather than tessellated triangle meshes, preserving crisp silhouettes at arbitrary zoom while maintaining exact `gl_FragDepth` depth compositing:

- **Analytic `[hkl]` crystallographic cross-sections and 27-image skewed triclinic MIC.** Slicing along `(100)`, `(110)`, `(111)`, or arbitrary Miller planes intersects the analytic ray-sphere equation directly in the fragment shader, capping bisected atoms with solid, diffuse-lit mineral cross-section discs at exact depth rather than hollow back-culled shells. Periodic bonds and supercell replicas (`1×1×1` up to multi-cell tilings) resolve across all 27 periodic images of arbitrarily skewed triclinic lattice matrices.
- **Real-time $O(N)$ defect topology, X-Ray Bulk isolation, and $<3\text{ ms}$ 3D volumetric isosurfaces.** On every frame or fractional scrub position, `lupine-atomistic::topology` computes parameter-free Wigner–Seitz reference-lattice occupancy (flagging empty vacancy cages and multi-atom split-interstitial crowdions or dumbbells) alongside Stukowski adaptive Common Neighbor Analysis (`a-CNA`) local crystal-phase labels (`FCC`, `BCC`, `HCP`, `ICO`, and disordered defect cores). Toggling **X-Ray Bulk** ghosts equilibrium host-lattice atoms to translucent silhouettes so buried reaction cores stand out immediately. Around those cores, a pure-Rust $24^3$ Marching-Tetrahedra extractor (`lupine-atomistic::isosurface`) builds watertight translucent 3D volumetric glass envelopes in under `3 ms` — displaying either instantaneous `CALM γ` out-of-distribution shells or time-integrated $\mathrm{Li}^+$ diffusion percolation tubes across the full trajectory.
- **Triclinic MIC metrology, live partial $g_{\alpha\beta}(r)$ RDF, 120 Hz Hermite playback, and studio export.** Clicking two, three, or four atoms measures exact minimum-image pair distances, bond angles, and dihedral torsions across periodic boundaries, overlaid beside a live partial and total radial distribution function $g_{\alpha\beta}(r)$. Trajectory playback runs at up to `120 Hz` using MIC-unwrapped cubic Hermite velocity interpolation across synchronized `Passive` (unassisted) and `Active` (Lupine-guarded) simulation arms, with one-click export to `4× MSAA` publication PNGs, `60 fps WebM` clips, or local `.extxyz` and VASP `POSCAR` spherical defect pockets.

![Cu256 primary knock-on recoil sliced along the (111) crystallographic plane with solid lit mineral disc caps and live CALM gamma histogram colorbar](images/lupine-v100-fig02-hkl-slice-calm-colorbar.jpg)
*Figure 2 — Analytic (111) crystallographic cross-section through a 256-atom copper knock-on recoil cascade (Cu256 NVE). Sliced ray-cast sphere impostors render with solid lit mineral disc caps and exact gl_FragDepth occlusion, colored by per-atom CALM γ Mahalanobis distance (Turbo colormap with live frame distribution histogram).*

![623-atom Li6PS5Cl solid-state electrolyte in X-Ray Bulk mode showing Wigner-Seitz occupancy and translucent 3D Marching-Tetrahedra Li+ percolation channels](images/lupine-v100-fig03-xray-li-percolation-isosurface.jpg)
*Figure 3 — 623-atom Li₆PS₅Cl argyrodite solid-state battery saddle trajectory in X-Ray Bulk mode. Equilibrium framework atoms recede into ghosted silhouettes while Wigner–Seitz defect occupancy and sub-3 ms 24³ Marching-Tetrahedra volumetric glass tubes trace connected Li⁺ migration channels.*

![251-atom BCC-Fe <110> split-interstitial dumbbell colored by adaptive CNA crystal phase with 3-atom triclinic MIC angle metrology and live g(r) radial distribution function](images/lupine-v100-fig04-cna-metrology-rdf.jpg)
*Figure 4 — 251-atom BCC-Fe ⟨110⟩ split-interstitial dumbbell colored by Stukowski adaptive CNA phase (bulk BCC host lattice vs. disordered dumbbell core), paired with interactive 3-atom skewed triclinic MIC bond-angle metrology (θ = 132.4°) and the live g\(r\) radial distribution function overlay.*

## 3. How Pre-Commit Steering Works — Zero-Python `lupinectl serve-ipi` & Coordinate Privacy

Post-mortem trajectory auditing catches failures after compute has been spent; preventing an integrator from taking a corrupted step requires sitting inside the force-evaluation loop without demanding custom C++ patches or brittle Python wrappers inside an HPC job's MPI environment.

<figure class="article-screen-recording" aria-labelledby="rec-workflow-caption">
  <video controls muted loop playsinline preload="metadata" width="1600" height="1000" poster="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry-poster.jpg" aria-label="Lupine 1.0 lab workflow, in-flight i-PI steering, paired-DFT baselines, and ambiguity explorer walkthrough">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.webm" type="video/webm">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.mp4" type="video/mp4">
    <p>Your browser does not support HTML5 video. <a href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.mp4" download>Download the MP4 screen recording</a>.</p>
  </video>
  <figcaption id="rec-workflow-caption">Screen Recording 2 — Real-lab workflow tour in Lupine 1.0: (1) zero-Python trajectory qualification on Fe–Cr–Ni alloy vacancy migration and i-PI integrator ↔ serve-ipi proxy ↔ engine snippets; (2) live 4-Tier First-Principles Paired-DFT baseline switching and 6×6 Kelvin non-cubic Born stability screening on Ti, ZrO₂, and LiFePO₄; (3) the 547-case 3-Domain Ambiguity and Lean-Receipt Explorer.</figcaption>
</figure>

Lupine 1.0 introduces `lupinectl serve-ipi`, a single static `#![forbid(unsafe_code)]` Rust binary that acts as a **pre-commit proxy** (or standalone client driver) speaking the standard binary `i-PI` socket wire protocol (`12`-byte ASCII headers `STATUS`, `NEEDINIT`, `READY`, `HAVEDATA`, `INIT`, `POSDATA`, `GETFORCE`, `FORCEREADY`, `EXIT`, with exact Bohr, Hartree, and $\text{Ha}/\text{Bohr} \leftrightarrow \text{eV}/\text{\AA}$ conversions).

In the `i-PI` architecture, the **integrator is the socket server** (`i-PI` `ffsocket` or ASE `SocketIOCalculator`, which listens and sends `POSDATA` and `GETFORCE`), while **force engines are socket clients** (`LAMMPS` `fix ipi`, `CP2K` `RUN_TYPE DRIVER`, `Quantum ESPRESSO` `pw.x --ipi`, or ASE `SocketClient` / `VASP`, which connect and return `FORCEREADY`). `lupinectl serve-ipi` sits cleanly between them — connecting upstream as an `i-PI` client (`--integrator-unix` or `--integrator-tcp`) and listening downstream as an `i-PI` server (`--fast-unix` / `--fast-tcp` and optional `--certified-unix` / `--certified-tcp`), where any bare `<NAME>` resolves automatically to `/tmp/ipi_<NAME>`:

1. **Sub-millisecond pre-commit geometry and `CALM γ` check.** Each time the upstream integrator proposes trial coordinates via `POSDATA`, `lupinectl serve-ipi` evaluates $O(N)$ skewed triclinic MIC minimum pair separation $r_{\min}$ and per-atom Mahalanobis distance $\gamma$ against a fitted `.calm.json` sidecar *before* choosing which downstream force engine evaluates the step. Because radial Gaussian shell covariances in dense crystals are severely ill-conditioned ($\kappa \approx 4 \times 10^8$), `lupinectl fit-calm` and `serve-ipi` operate on `FP64`-prewhitened Cholesky factors rather than single-precision matrix inverses.
2. **Split force routing, standalone driver mode, and automatic DFT relabel capture.** Peaceful trial steps ($\gamma < \tau_{\mathrm{refuse}}$ and $r_{\min} \ge r_{\mathrm{ZBL}}$) dispatch to the downstream fast engine socket at native speed. Whenever a trial frame breaches the out-of-distribution threshold ($\gamma \ge \tau_{\mathrm{refuse}}$) or approaches nuclear core overlap ($r_{\min} < r_{\mathrm{ZBL}}$), `serve-ipi` routes *pre-commit* to the downstream certified `FP64`/DFT engine socket — or engages its built-in $C^2$-quintic-switched Ziegler–Biersack–Littmark (ZBL) repulsive core shield — before returning `FORCEREADY` upstream to the integrator, while writing `0600` `.extxyz` active-learning snapshots (`--relabel-dir`). Omitting `--fast-*` and `--certified-*` runs `serve-ipi` as a standalone `i-PI` client force driver (`--builtin-potential morse-zbl` or `lj-zbl`) behind an `i-PI` or ASE integrator. Downstream proxy routing and pre-commit core-overlap escalation are CI-tested on every commit against stock `LAMMPS` (`fix ipi`); `CP2K`, `Quantum ESPRESSO`, and `VASP`/`ASE` downstream client snippets use the same standard `i-PI` wire protocol and `/tmp/ipi_<NAME>` socket convention, and are not yet CI-tested.
3. **POSIX `-pgid` MPI/SLURM process-group supervision.** Downstream engine sockets bind *before* any `--spawn` child starts. When supervising multi-rank jobs via `lupinectl exec` or `serve-ipi --spawn`, child simulators launch inside a dedicated POSIX process group (`CommandExt::process_group(0)`, zero `unsafe` blocks). On an unrecoverable physical breach or timeout, Lupine signals the entire `-pgid` tree (`SIGTERM`, followed by a configurable `--kill-grace-seconds` window before `SIGKILL`) and records `SLURM_JOB_ID` / `SLURM_STEP_ID` provenance so `mpirun` and `srun` launches leave zero orphaned ranks on cluster nodes.
4. **Loopback cockpit and fail-closed coordinate privacy.** Operators can attach the Lupine 1.0 observatory over a capability-gated `127.0.0.1` WebSocket (`--on-site-ws`) to watch live `LPT2` frames, pause or single-step the running session, adjust $\tau_{\mathrm{refuse}}$ in flight, force a certified `FP64` audit step, or export an `.extxyz` spherical pocket around any suspect atom. Proprietary atomic coordinates remain strictly on-site: every `.lupine.json` receipt (`dev.lupine.simulator-comparison/v1`) passes the `assert_no_raw_coordinates` check in `lupine-protocol` before serialization or cloud checkpointing, replacing raw $(x, y, z)$ positions with domain-separated `lupine-structure-v2` SHA-256 commitments.

![Lupine 1.0 Simulator Plugin workbench showing i-PI integrator to serve-ipi proxy to engine configuration, LAMMPS/CP2K/Quantum ESPRESSO/ASE snippets, and 4D transport controls](images/lupine-v100-fig01-serve-ipi-workbench.jpg)
*Figure 1 — The Simulator plugin workbench in Lupine 1.0 configured for lupinectl serve-ipi: i-PI integrator ↔ serve-ipi proxy ↔ engine topology, pre-commit CALM γ and ZBL split-routing thresholds, attach snippets for stock LAMMPS fix ipi (CI-tested) alongside CP2K, Quantum ESPRESSO, and VASP/ASE i-PI clients, and live loopback 4D steering controls.*

## 4. Closing the Hardware-to-Physics Proof Loop — `TensorLean` PTX Attestation, 4-Tier Paired-DFT & Honest Negatives

Checking an MLIP trajectory with a monitoring tool is only as trustworthy as the monitor's own arithmetic, its reference baselines, and its willingness to report when a learned rule fails to beat a simple baseline. Lupine 1.0 closes three loops in the desktop and WebAssembly workbench:

- **Runtime CUDA PTX SHA-256 attestation and Lean 4 `LPT2` bounds.** When running on NVIDIA GPUs, the durable worker hashes loaded `libcuda` PTX modules at runtime and attests their SHA-256 digests against the bundled `lupine.ptx_kernel_certificates.v1` registry of `30` `TensorLean`-audited PTX kernels (`20` formally verified production kernels across `sm_80`/`sm_90` — including `FP64` subtract-first energy accumulation, 64-bit neighbor-edge addressing, and `@!`-predicated Voigt/Born-cone guards — alongside `10` machine-refuted counterexample kernels that witness `FP32` ULP erasure, `int32` stride wraparound, and unpredicated tensor-core drift). In the same repository, `LPT2` binary trajectory quantization error bounds are verified in Lean 4 with `0` `sorry`, `0` `native_decide`, and standard axioms (`propext`, `Classical.choice`, `Quot.sound`). Keep the boundary of formal proof clear: Lean 4 checks the arithmetic and stated inequalities behind published numbers, `LPT2` quantization bounds, and lowered PTX kernel models; it does not check the physics, the reference data or the pipeline.
- **4-Tier First-Principles Paired-DFT Baseline Switcher and $6 \times 6$ Kelvin non-cubic elasticity.** In the `Error geometry` workbench, researchers can switch the elastic reference baseline live across four tiers — `300 K Ultrasonic` experimental measurements, `0 K GPAW PAW-PBE`, `0 K GPAW PAW-r²SCAN`, and all-electron `0 K Elk FP-LAPW` — immediately isolating functional reference bias (*Taxonomy T1*) from MLIP model-form error (*Taxonomy T2*) while inspecting a deformed 3D shear supercell. Beyond 3-constant cubic metals, Lupine 1.0 evaluates general anisotropic crystal stiffness via the $6 \times 6$ symmetric Kelvin tensor $K_{ij} = w_i w_j C_{ij}$, with weights $w_i = 1$ for $i \le 3$ and $w_i = \sqrt{2}$ for $i \ge 4$, checking exact Mouhat–Coudert Born mechanical stability (smallest Kelvin eigenvalue $\lambda_{\min}(K) > 0$) across non-cubic phases including `Ti` (hexagonal close-packed), `ZrO₂` (tetragonal), and `LiFePO₄` (orthorhombic olivine).
- **Pre-registered 3-Domain Ambiguity and Lean-Receipt Explorer (`0/3` promoted).** Following our house rule that failures sit beside passes, Lupine 1.0 ships an interactive verifier for our preregistered `547`-case held-out ambiguity-triage campaign spanning electronic `-TS`/spin occupation (`139` cases), JARVIS 7-model crystal elasticity (`224` cases), and $\mathrm{Li}^+$ migration-path NEB barriers (`184` cases) under `dev.lupine.ambiguity-campaign-master-receipt/v1`. Across all three domains, `0/3` learned triage policies cleared their preregistered promotion gates — every domain is recorded honestly as `ARCHIVE_NEGATIVE` because learned triage failed to beat matched-budget nearest-example and simple-scale baseline controls at the 95% cluster-bootstrap lower bound. The explorer verifies the SHA-256 ledger, confirms `0.00 CCU/hr` post-burst GPU teardown and zero held-out coordinate uploads, and executes negative-control checks proving that a forged `PROMOTED` verdict or budget-overflow receipt is deterministically rejected.

![Lupine 1.0 Error Geometry workbench showing the live 4-Tier First-Principles Paired-DFT baseline switcher and 3D Au shear supercell](images/lupine-v100-fig05-paired-dft-and-kelvin-6x6.jpg)
*Figure 5a — The Error geometry workbench in Lupine 1.0: live 4-Tier First-Principles Paired-DFT baseline switching (300 K Ultrasonic, 0 K GPAW PAW-PBE, 0 K GPAW PAW-r²SCAN, 0 K Elk FP-LAPW) with an interactive 3D sheared crystal supercell.*

![Lupine 1.0 general 6x6 Kelvin non-cubic crystal stiffness and Mouhat-Coudert Born mechanical stability screening across Ti HCP, ZrO2 tetragonal, and LiFePO4 orthorhombic](images/lupine-v100-fig05b-kelvin-6x6-noncubic.jpg)
*Figure 5b — General 6×6 Mouhat–Coudert Kelvin stiffness eigenvalue screening across non-cubic crystals: Ti (hexagonal close-packed), ZrO₂ (tetragonal), and LiFePO₄ (orthorhombic olivine), separating genuine Born mechanical instability from Taxonomy T4 finite-strain rounding noise.*

![Lupine 1.0 3-Domain Ambiguity and Lean-Receipt Explorer displaying 547 held-out cases, 95% cluster-bootstrap intervals against matched-budget controls, and 0/3 PROMOTED ARCHIVE_NEGATIVE verdicts](images/lupine-v100-fig06-ambiguity-lean-receipts.jpg)
*Figure 6 — The 3-Domain Ambiguity and Lean-Receipt Explorer auditing 547 held-out cases across electronic, elastic, and path-barrier domains: 95% cluster-bootstrap confidence intervals against matched-budget nearest-example and simple-scale controls, 0/3 PROMOTED · ARCHIVE_NEGATIVE preregistered verdicts, 0.00 CCU/hr GPU teardown receipt, and Lean 4 axiom footprint verification.*

## 5. Run Lupine 1.0 in Your Lab Today

Lupine 1.0.0 (`desktop-v1.0.0`, build 16) is available under the MIT License as native desktop installers, zero-dependency static Linux `musl` CLI tools for HPC login and compute nodes, and a self-contained offline HTML verification bundle. Every artifact is cross-checked against `SHA256SUMS` at build time. The installers carry no publisher certificate: the macOS disk image is ad hoc-signed and not notarized, and the Windows installer has no Authenticode signature, so macOS Gatekeeper and Windows SmartScreen may warn about an unidentified developer or unknown publisher. Verify the download against `SHA256SUMS` before opening it.

- **Linux x86_64 desktop, portable:** [Lupine-1.0.0-linux-x86_64.tar.gz](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-linux-x86_64.tar.gz)
- **Linux x86_64 desktop, Debian/Ubuntu package (build 16):** [lupine-desktop_1.0.0-16_amd64.deb](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/lupine-desktop_1.0.0-16_amd64.deb)
- **Linux x86_64 command-line tools, static musl** (lupinectl, durable_session_worker, lupine-lab): [Lupine-1.0.0-durable-tools-linux-x86_64-musl.tar.gz](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-durable-tools-linux-x86_64-musl.tar.gz)
- **macOS Universal (Apple Silicon and Intel), ad hoc-signed, not notarized:** [Lupine-1.0.0-macos-universal.dmg](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-macos-universal.dmg)
- **Windows x64, unsigned:** [Lupine-1.0.0-windows-x86_64-setup.exe](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-windows-x86_64-setup.exe) (installer) or [Lupine-1.0.0-windows-x86_64.zip](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-windows-x86_64.zip) (portable)
- **Self-hostable WebAssembly build and source:** [Lupine-1.0.0-cloudflare-wasm.tar.gz](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-cloudflare-wasm.tar.gz) and [Lupine-1.0.0-desktop-source.zip](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-desktop-source.zip)
- **Offline single-file replay and checksums:** [Lupine-1.0.0-replay.html](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-replay.html) and [SHA256SUMS](https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/SHA256SUMS)

### Three-line CLI quickstart (`lupinectl`)

Unpack the static `musl` archive on any Linux workstation or cluster node — no Python environment, Conda setup, or root access is required:

**1. Fit a `FP64` Cholesky `.calm.json` sidecar and qualify an existing trajectory (`.extxyz`, `.lammpstrj`, or VASP `OUTCAR`/`XDATCAR`):**

```bash
./lupinectl fit-calm --input ./ref_equilibrium.extxyz --output ./alloy.calm.json
./lupinectl qualify --input ./fe_cr_ni_vacancy_hop_lab.extxyz --calm-model ./alloy.calm.json \
  --on-site-traj ./vacancy_hop.lptraj --output ./vacancy_hop.lupine.json
```

**2. Tail a growing simulation trajectory live in $O(N)$/frame and stream `LPT2` to the local 4D observatory:**

```bash
./lupinectl watch --input ./run/dump.lammpstrj --thermo ./run/log.lammps \
  --calm-model ./alloy.calm.json --on-site-traj ./run/live.lptraj \
  --on-site-ws 127.0.0.1:7878 --halt-file ./run/breach.json
```

**3. Interpose `lupinectl serve-ipi` as a pre-commit UNIX `i-PI` proxy between an `i-PI` / ASE integrator (`ipi_md`) and a stock `LAMMPS` force engine (`lupine`):**

```bash
# 1. Start your upstream i-PI / ASE integrator listening on /tmp/ipi_ipi_md,
#    then attach the pure-Rust pre-commit proxy + loopback 4D WebSocket cockpit:
./lupinectl serve-ipi --integrator-unix ipi_md --fast-unix lupine --species Cu \
  --calm-model ./cu_bulk.calm.json --tau-refuse 2.5 --r-zbl-a 1.45 \
  --relabel-dir ./relabel_dft --on-site-traj ./ipi_session.lptraj \
  --output ./ipi_session.lupine.json --on-site-ws 127.0.0.1:7491

# 2. Connect stock LAMMPS as the downstream force engine (dials /tmp/ipi_lupine):
#    fix 1 all ipi lupine 31415 unix
lmp -in in.cu_ipi_engine
```

All source code, `#![forbid(unsafe_code)]` Rust crates (`lupine-protocol`, `lupine-atomistic`), `TensorLean` PTX certificate manifests, and preregistered negative-result ledgers live in [alexwelcing/lupine-rhizo](https://github.com/alexwelcing/lupine-rhizo); our broader record of passes, failures, and retractions is maintained on [/results/](/results/) and [/corrections/](/corrections/).
