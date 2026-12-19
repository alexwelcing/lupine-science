# Lupine 1.0: A Proof-Carrying 4D Atomistic Observatory and In-Flight Simulator Guard

> **Type:** Release note
> **Date:** 2026-12-18
> **Deck:** A pure-Rust desktop, browser, and CLI suite for inspecting 4D atomistic trajectories, interposing a pre-commit i-PI socket proxy between an integrator and force engines before a bad step commits, and keeping raw atomic coordinates inside the lab.
> **Summary:** Lupine 1.0 ships a zero-Python Rust and WebGL2 4D observatory (lupi-stage and native Painter), a pre-commit binary i-PI socket proxy and driver (lupinectl serve-ipi, CI-tested end-to-end against stock LAMMPS fix ipi behind an i-PI integrator) with POSIX process-group MPI/SLURM supervision and zero-coordinate telemetry, runtime CUDA PTX SHA-256 attestation against 30 TensorLean-audited kernels, a four-tier paired-DFT elastic baseline switcher with general 6×6 Kelvin non-cubic Born stability, and a 547-case three-domain ambiguity explorer reporting 0 of 3 learned triage policies promoted under preregistered falsification gates.
> **Status:** Published
> **Evidence Status:** Software release note for Lupine 1.0.0 (MIT code; CC BY 4.0 first-party text and data). Lean 4 checks the arithmetic and stated inequalities behind published numbers, LPT2 quantization bounds, and lowered PTX kernel models; it does not check the physics, the reference data or the pipeline. In-flight i-PI proxy routing is CI-tested against stock LAMMPS (fix ipi); CP2K, Quantum ESPRESSO, and VASP/ASE downstream snippets use the same standard i-PI wire protocol and are not yet CI-tested. In the bundled 547-case three-domain ambiguity evaluation, 0 of 3 learned triage policies cleared preregistered matched-budget controls at the 95% cluster-bootstrap lower bound (recorded as ARCHIVE_NEGATIVE). Not peer-reviewed.
> **OG Image:** /articles/lupine-1-0-proof-carrying-atomistic-observatory/hero.jpg
> **Ontology:** T1, T2, T3, T4, E4, MC3, MC4, MC7

<div class="mg-monograph">

<div class="mg-colophon">
  <div class="mg-colophon-bar">
    <span>+ MONOGRAPH EDITION · LUPINE 1.0.0 (DESKTOP-V1.0.0 · BUILD 16)</span>
    <span class="mg-bar-meta">PURE RUST · #![FORBID(UNSAFE_CODE)] · ZERO PYTHON +</span>
  </div>
  <div class="mg-colophon-grid">
    <div class="mg-colophon-seal">
      <img src="/lupine-science-mark.svg" alt="Lupine Science botanical bluebonnet mark with field-note registration ticks" width="86" height="86" loading="eager" decoding="async" class="mg-seal-img">
      <p class="mg-seal-caption"><span class="mg-metric-line">LUPINE SCIENCE</span><span class="mg-metric-line">BOTANICAL SEAL</span></p>
    </div>
    <div class="mg-colophon-thesis">
      <p>Modern atomistic discovery pipelines run foundation machine-learned interatomic potentials alongside classical and first-principles simulators across tens of thousands of GPU hours before a human ever inspects a trajectory. When a relaxation stalls, a barrier collapses, or a high-energy recoil unphysically overlaps two atomic cores, the simulator rarely crashes — it returns smooth numbers for the wrong calculation. <strong>Lupine 1.0</strong> is a pure-Rust, zero-Python observatory and in-flight execution guard built to measure, visualize, and intercept those failures before a lab commits synthesis time or DFT budget to an artifact.</p>
    </div>
    <div class="mg-colophon-specs">
      <div>
        <div class="mg-datum-cell">
          <span class="mg-datum-kicker">4D Observatory Engine</span>
          <span class="mg-datum-val">WebGL2 GLSL ES 3.00 + Rust Painter (LPT2 ≤ 250,000 atoms)</span>
        </div>
        <div class="mg-datum-cell">
          <span class="mg-datum-kicker">In-Flight Pre-Commit Guard</span>
          <span class="mg-datum-val">lupinectl serve-ipi (CI-tested vs stock LAMMPS fix ipi)</span>
        </div>
        <div class="mg-datum-cell">
          <span class="mg-datum-kicker">PTX &amp; Elastic Baselines</span>
          <span class="mg-datum-val">30 TensorLean PTX digests · 4-Tier DFT + 6×6 Kelvin</span>
        </div>
        <div class="mg-datum-cell">
          <span class="mg-datum-kicker">Preregistered Triage Audit</span>
          <span class="mg-datum-val mg-datum-val--vermilion">547 held-out cases · 0/3 promoted (ARCHIVE_NEGATIVE)</span>
        </div>
      </div>
      <div class="mg-colophon-cta">
        <a href="https://github.com/alexwelcing/lupine-rhizo/releases/tag/desktop-v1.0.0">Get Lupine 1.0.0 on GitHub Releases →</a>
      </div>
    </div>
  </div>
</div>

<div class="mg-section-head">

<span class="mg-section-num">Section 01 · Taxonomy</span>

## 1. Why Simulation Labs Need an Execution & Geometry Trust Layer

</div>

<div class="mg-prose-bay">

<div class="mg-margin-note">
  <span class="mg-margin-kicker">Ontology Scope</span>
  Axes T4, T2, T3, and T1 in the Lupine error atlas separate floating-point execution defects from manifold extrapolation and exchange-correlation shifts.
</div>

<div class="mg-prose-col">

Foundation machine-learned interatomic potentials (`GRACE`, `MACE`, `PET`, `eSEN`, `Orb`) and production simulation engines (`LAMMPS`, `VASP`, `CP2K`, `Quantum ESPRESSO`, `TorchSim`) fail silently across three distinct axes in the [Lupine error ontology](/atlas/). Treating every discrepancy between a predicted property and experiment as "model accuracy" conflates bugs in floating-point execution, extrapolation outside the training manifold, and shifts in the underlying quantum-mechanical reference.

Separating these three failure modes requires an instrument that couples directly to live simulators without invading their software stack, inspects local 3D geometry in $O(N)$ time per frame, and verifies its own numerical pipeline down to lowered GPU assembly.

</div>

</div>

<div class="mg-strata">

<div class="mg-plate-bar">
  <span>DIAGRAM I · HORIZONTAL ERROR &amp; PRE-COMMIT INTERCEPTION STRATA</span>
  <span class="mg-bar-meta">ONTOLOGY AXES T4 · T2/T3 · T1</span>
</div>

<div class="mg-stratum mg-stratum--t4">

<div class="mg-stratum-id">
  <span class="mg-stratum-tag">Stratum 01 · Taxonomy T4</span>
  <span class="mg-stratum-sub">Numerical &amp; GPU PTX Execution</span>
</div>

<div class="mg-stratum-body">

Single-ULP `FP32` subtraction erases small energy barriers at routine supercell scale; default `TF32` (10-bit mantissa) tensor-core rounding stalls saddle searches; signed `int32` GPU edge strides wrap silently without raising `NaN` or CUDA runtime exceptions.

</div>

<div class="mg-stratum-metric">

`65.6 meV` ULP @ $10^5$ atoms · `int32` wrap: `4,279` (`eSEN`), `34,952` (`Orb-v3`), `46,603` (`MACE`), `83,886` (`PET`)

</div>

</div>

<div class="mg-stratum mg-stratum--t2">

<div class="mg-stratum-id">
  <span class="mg-stratum-tag">Stratum 02 · Taxonomy T2 &amp; T3</span>
  <span class="mg-stratum-sub">Out-of-Distribution Extrapolation</span>
</div>

<div class="mg-stratum-body">

Equivariant graph potentials stay smooth and differentiable far outside training coordination shells (`PKA` recoils, grain-boundary shear, battery interphase hops), softening short-range repulsion instead of stiffening or violating Born shear stability.

</div>

<div class="mg-stratum-metric">

$r_{\min} < 1.45\text{ \AA}$ core overlap · $\lambda_{\min}(K) \le 0$ Born shear breach

</div>

</div>

<div class="mg-stratum mg-stratum--t1">

<div class="mg-stratum-id">
  <span class="mg-stratum-tag">Stratum 03 · Taxonomy T1</span>
  <span class="mg-stratum-sub">DFT XC Reference Offset</span>
</div>

<div class="mg-stratum-body">

Even an exact emulator reproduces the bias of its training functional. Comparing a `PAW-PBE` potential directly against `300 K` ultrasonic elasticity or `PAW-r²SCAN` mixes GGA underbinding and thermal/ZPE softening with true model-form error.

</div>

<div class="mg-stratum-metric">

`0 K PAW-PBE` ↔ `PAW-r²SCAN` · `0 K Elk FP-LAPW` ↔ `300 K Exp`

</div>

</div>

<div class="mg-stratum mg-stratum--focal">

<div class="mg-stratum-id">
  <span class="mg-stratum-tag">Focal Datum · Lupine 1.0</span>
  <span class="mg-stratum-sub">Pre-Commit Guard &amp; Attestation</span>
</div>

<div class="mg-stratum-body">

Interposes `lupinectl serve-ipi` in the binary `i-PI` force loop ($O(N)$ skewed triclinic MIC $r_{\min}$ + `FP64`-prewhitened Cholesky `CALM γ`), switches paired-DFT elastic anchors live, and attests loaded `libcuda` PTX digests against `30` `TensorLean`-audited kernels.

</div>

<div class="mg-stratum-metric">

`0` raw cloud coordinates · `#![forbid(unsafe_code)]` Rust

</div>

</div>

</div>

<div class="mg-triad">

<div class="mg-triad-bay">

<span class="mg-bay-kicker">Axis A · Taxonomy T4 Execution</span>

At $10^5$ atoms (a total cohesive energy near $-5.5 \times 10^5\text{ eV}$), subtracting two `FP32` total energies suffers a single-ULP cancellation floor of `65.6 meV` — wider than an entire `40 meV` solid-state battery $\mathrm{Li}^+$ migration-barrier tolerance, erasing transition-state energetics before the potential's physics is even tested. On NVIDIA tensor cores, default TensorFloat-32 (`TF32`, 10-bit mantissa) rounding introduces directional force noise that stalls alloy vacancy relaxations and climbing-image saddle searches well above their true force tolerances. Worse, 32-bit signed (`int32`) GPU neighbor-list and message-passing edge strides wrap silently at routine supercell sizes across current foundation architectures: `4,279` atoms for `eSEN / UMA-L` ($L_{\max} = 6$), `34,952` atoms for `Orb-v3`, `46,603` atoms for `MACE-MP-0-L`, and `83,886` atoms for `PET-OAM-XL`. None of these failures necessarily raises a NaN or a CUDA runtime exception.

</div>

<div class="mg-triad-bay">

<span class="mg-bay-kicker">Axis B · Taxonomy T2 &amp; T3 Manifold</span>

Equivariant graph potentials remain smooth and differentiable far outside the coordination shells and bond lengths present in their training corpora. During primary knock-on atom (`PKA`) radiation cascades, grain-boundary shear, or disordered battery interphase hops, interatomic separations below $1.45\text{ \AA}$ or rare coordination topologies can enter unvisited regions where learned repulsion softens instead of stiffening, or where crystal shear modes quietly violate Born mechanical stability.

</div>

<div class="mg-triad-bay">

<span class="mg-bay-kicker">Axis C · Taxonomy T1 Reference</span>

Even an exact emulator reproduces the bias of the functional it was trained on. Comparing a `PAW-PBE`-trained potential against a `300 K` ultrasonic elastic constant or a `PAW-r²SCAN` benchmark mixes GGA underbinding and zero-point/thermal softening with true emulator error unless every evaluation is anchored to a matched first-principles baseline.

</div>

</div>

<div class="mg-section-head">

<span class="mg-section-num">Section 02 · 4D Observatory</span>

## 2. Live Walkthrough — The 4D Proof-Carrying Atomistic Observatory

</div>

<div class="mg-prose-bay">

<div class="mg-margin-note">
  <span class="mg-margin-kicker">Shared Kernel</span>
  229 KiB GLSL ES 3.00 WebGL2 stage + native Rust Painter over LPT2 delta-quantized trajectories up to 250,000 atoms.
</div>

<div class="mg-prose-col">

Lupine 1.0 unifies trajectory qualification and interactive 3D/4D structural analysis across desktop and browser targets. The WebGL2 stage (`lupi-stage`, a zero-dependency `229 KiB` ES-module engine written in GLSL ES 3.00) and the native Rust desktop `Painter` share the exact `#![forbid(unsafe_code)]` analysis kernel (`lupine-atomistic`) and the `LPT2` binary trajectory codec (`lupine-protocol::lptraj`). `LPT2` streams and seeks trajectories up to `250,000` atoms using delta-quantized keyframes with automatic periodic re-anchors, triclinic cell-deformation tracking, per-atom force magnitudes, and `T4` precision-divergence vectors.

Every sphere and bond in `lupi-stage` is ray-cast analytically per pixel from compact point and oriented-quad impostors rather than tessellated triangle meshes, preserving crisp silhouettes at arbitrary zoom while maintaining exact `gl_FragDepth` depth compositing.

</div>

</div>

<figure class="mg-film-plate" aria-labelledby="rec-observatory-caption">
  <div class="mg-plate-bar">
    <span>FILM 01 · THREE-ACT 4D ATOMISTIC OBSERVATORY WALKTHROUGH</span>
    <span class="mg-bar-meta">1600 × 1000 · 30 FPS · WEBGL2 GLSL ES 3.00</span>
  </div>
  <video controls muted loop playsinline preload="metadata" width="1600" height="1000" poster="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour-poster.jpg?v=4" aria-label="Lupine 1.0 4D Atomistic Observatory three-act WebGL2 walkthrough">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.webm?v=4" type="video/webm">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.mp4?v=4" type="video/mp4">
    <p>Your browser does not support HTML5 video. <a href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-4d-observatory-tour.mp4" download>Download the MP4 screen recording</a>.</p>
  </video>
  <figcaption id="rec-observatory-caption"><strong>FILM 01 — Three-act WebGL2 walkthrough of the Lupine 1.0 4D Atomistic Observatory:</strong> (Act I) Cu256 primary knock-on recoil with a live (111) crystallographic cross-section plane and CALM γ histogram colorbar; (Act II) 623-atom Li₆PS₅Cl argyrodite solid electrolyte in X-Ray Bulk mode with Marching-Tetrahedra 3D Li⁺ percolation channels; (Act III) 251-atom BCC-Fe ⟨110⟩ split-interstitial dumbbell colored by adaptive CNA crystal phase with 3-atom triclinic MIC angle metrology (θ = 132.4°) and live g(r) RDF.</figcaption>
</figure>

<div class="mg-checkerboard">

<div class="mg-spread">
  <figure class="mg-plate" aria-labelledby="plate-01-caption">
    <div class="mg-plate-bar">
      <span>PLATE I · ANALYTIC (111) CRYSTALLOGRAPHIC CROSS-SECTION</span>
      <span class="mg-bar-meta">CU256 NVE · CALM γ HISTOGRAM</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig02-hkl-slice-calm-colorbar.jpg" alt="Cu256 primary knock-on recoil sliced along the (111) crystallographic plane with solid lit mineral disc caps and live CALM gamma histogram colorbar" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-01-caption"><strong>PLATE I —</strong> Analytic (111) crystallographic cross-section through a 256-atom copper knock-on recoil cascade (Cu256 NVE). Sliced ray-cast sphere impostors render with solid diffuse-lit mineral disc caps and exact gl_FragDepth occlusion, colored by per-atom CALM γ Mahalanobis distance.</figcaption>
  </figure>
  <div class="mg-void-bay">

<div class="mg-void-top">
  <span class="mg-void-index">Specimen Bay I · [hkl] Slicing</span>
  <span class="mg-void-title">Analytic Crystallographic Cross-Sections &amp; 27-Image Skewed MIC</span>

Slicing along `(100)`, `(110)`, `(111)`, or arbitrary Miller planes intersects the analytic ray-sphere equation directly in the fragment shader, capping bisected atoms with solid, diffuse-lit mineral cross-section discs at exact depth rather than hollow back-culled shells. Periodic bonds and supercell replicas (`1×1×1` up to multi-cell tilings) resolve across all 27 periodic images of arbitrarily skewed triclinic lattice matrices.

</div>

<div class="mg-void-ledger">
  <div class="mg-void-stat"><strong>SYSTEM:</strong> 256-atom FCC Cu PKA recoil</div>
  <div class="mg-void-stat"><strong>SHADER:</strong> Analytic ray-sphere disc cap</div>
  <div class="mg-void-stat"><strong>FIELD:</strong> Per-atom CALM γ (Turbo 16-bin HUD)</div>
</div>

  </div>
</div>

<div class="mg-spread mg-spread--reverse">
  <div class="mg-void-bay">

<div class="mg-void-top">
  <span class="mg-void-index">Specimen Bay II · Volumetric Topology</span>
  <span class="mg-void-title">Real-Time O(N) Defect Isolation &amp; Sub-3 ms Marching-Tetrahedra Tubes</span>

On every frame or fractional scrub position, `lupine-atomistic::topology` computes parameter-free Wigner–Seitz reference-lattice occupancy (flagging empty vacancy cages and multi-atom split-interstitial crowdions or dumbbells) alongside Stukowski adaptive Common Neighbor Analysis (`a-CNA`) local crystal-phase labels (`FCC`, `BCC`, `HCP`, `ICO`, and disordered defect cores). Toggling **X-Ray Bulk** ghosts equilibrium host-lattice atoms to translucent silhouettes so buried reaction cores stand out immediately, while a pure-Rust $24^3$ Marching-Tetrahedra extractor (`lupine-atomistic::isosurface`) builds watertight translucent 3D envelopes in under `3 ms` for `CALM γ` shells or time-integrated $\mathrm{Li}^+$ percolation channels.

</div>

<div class="mg-void-ledger">
  <div class="mg-void-stat"><strong>SYSTEM:</strong> 623-atom Li₆PS₅Cl argyrodite</div>
  <div class="mg-void-stat"><strong>FILTER:</strong> X-Ray Bulk (0.09 host alpha)</div>
  <div class="mg-void-stat"><strong>ISOSURFACE:</strong> 24³ Marching-Tetrahedra (&lt; 3 ms)</div>
</div>

  </div>
  <figure class="mg-plate" aria-labelledby="plate-02-caption">
    <div class="mg-plate-bar">
      <span>PLATE II · X-RAY BULK &amp; 3D Li⁺ PERCOLATION ISOSURFACE</span>
      <span class="mg-bar-meta">LI6PS5CL · 623 ATOMS</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig03-xray-li-percolation-isosurface.jpg" alt="623-atom Li6PS5Cl solid-state electrolyte in X-Ray Bulk mode showing Wigner-Seitz occupancy and translucent 3D Marching-Tetrahedra Li+ percolation channels" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-02-caption"><strong>PLATE II —</strong> 623-atom Li₆PS₅Cl argyrodite solid-state battery saddle trajectory in X-Ray Bulk mode. Equilibrium framework atoms recede into ghosted silhouettes while Wigner–Seitz defect occupancy and sub-3 ms 24³ Marching-Tetrahedra glass tubes trace connected Li⁺ migration channels.</figcaption>
  </figure>
</div>

<div class="mg-spread">
  <figure class="mg-plate" aria-labelledby="plate-03-caption">
    <div class="mg-plate-bar">
      <span>PLATE III · ADAPTIVE CNA PHASE &amp; TRICLINIC MIC METROLOGY</span>
      <span class="mg-bar-meta">BCC-FE ⟨110⟩ · θ = 132.4°</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig04-cna-metrology-rdf.jpg" alt="251-atom BCC-Fe <110> split-interstitial dumbbell colored by adaptive CNA crystal phase with 3-atom triclinic MIC angle metrology and live g(r) radial distribution function" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-03-caption"><strong>PLATE III —</strong> 251-atom BCC-Fe ⟨110⟩ split-interstitial dumbbell colored by Stukowski adaptive CNA phase (bulk BCC host lattice vs. disordered dumbbell core), paired with interactive 3-atom skewed triclinic MIC bond-angle metrology (θ = 132.4°) and live g(r) radial distribution overlay.</figcaption>
  </figure>
  <div class="mg-void-bay">

<div class="mg-void-top">
  <span class="mg-void-index">Specimen Bay III · Metrology &amp; Export</span>
  <span class="mg-void-title">Triclinic MIC Metrology, Live Partial g(r) &amp; 120 Hz Hermite Playback</span>

Clicking two, three, or four atoms measures exact minimum-image pair distances, bond angles, and dihedral torsions across periodic boundaries, overlaid beside a live partial and total radial distribution function $g_{\alpha\beta}(r)$. Trajectory playback runs at up to `120 Hz` using MIC-unwrapped cubic Hermite velocity interpolation across synchronized `Passive` (unassisted) and `Active` (Lupine-guarded) simulation arms, with one-click export to `4× MSAA` publication PNGs, `60 fps WebM` clips, or local `.extxyz` and VASP `POSCAR` spherical defect pockets.

</div>

<div class="mg-void-ledger">
  <div class="mg-void-stat"><strong>SYSTEM:</strong> 251-atom BCC-Fe ⟨110⟩ dumbbell</div>
  <div class="mg-void-stat"><strong>TUPLE:</strong> 3-atom triclinic MIC (θ = 132.4°)</div>
  <div class="mg-void-stat"><strong>EXPORT:</strong> 4× PNG · 60 fps WebM · POSCAR</div>
</div>

  </div>
</div>

</div>

<div class="mg-section-head">

<span class="mg-section-num">Section 03 · Pre-Commit Proxy</span>

## 3. How Pre-Commit Steering Works — Zero-Python `lupinectl serve-ipi` & Coordinate Privacy

</div>

<div class="mg-prose-bay">

<div class="mg-margin-note">
  <span class="mg-margin-kicker">Wire Protocol</span>
  12-byte ASCII i-PI headers with exact Bohr, Hartree, and Ha/Bohr ↔ eV/Å conversions; CI-tested against stock LAMMPS fix ipi.
</div>

<div class="mg-prose-col">

Post-mortem trajectory auditing catches failures after compute has been spent; preventing an integrator from taking a corrupted step requires sitting inside the force-evaluation loop without demanding custom C++ patches or brittle Python wrappers inside an HPC job's MPI environment.

Lupine 1.0 introduces `lupinectl serve-ipi`, a single static `#![forbid(unsafe_code)]` Rust binary that acts as a **pre-commit proxy** (or standalone client driver) speaking the standard binary `i-PI` socket wire protocol (`12`-byte ASCII headers `STATUS`, `NEEDINIT`, `READY`, `HAVEDATA`, `INIT`, `POSDATA`, `GETFORCE`, `FORCEREADY`, `EXIT`, with exact Bohr, Hartree, and $\text{Ha}/\text{Bohr} \leftrightarrow \text{eV}/\text{\AA}$ conversions).

In the `i-PI` architecture, the **integrator is the socket server** (`i-PI` `ffsocket` or ASE `SocketIOCalculator`, which listens and sends `POSDATA` and `GETFORCE`), while **force engines are socket clients** (`LAMMPS` `fix ipi`, `CP2K` `RUN_TYPE DRIVER`, `Quantum ESPRESSO` `pw.x --ipi`, or ASE `SocketClient` / `VASP`, which connect and return `FORCEREADY`). `lupinectl serve-ipi` sits cleanly between them — connecting upstream as an `i-PI` client (`--integrator-unix` or `--integrator-tcp`) and listening downstream as an `i-PI` server (`--fast-unix` / `--fast-tcp` and optional `--certified-unix` / `--certified-tcp`), where any bare `<NAME>` resolves automatically to `/tmp/ipi_<NAME>`.

</div>

</div>

<div class="mg-rail">

<div class="mg-plate-bar">
  <span>DIAGRAM II · PRE-COMMIT BINARY i-PI SOCKET INTERPOSITION RAIL</span>
  <span class="mg-bar-meta">UPSTREAM SERVER ↔ SERVE-IPI PROXY ↔ DOWNSTREAM ENGINES</span>
</div>

<div class="mg-rail-grid">

<div class="mg-rail-node">

<span class="mg-bay-kicker">01 · Upstream Integrator (Server)</span>

`i-PI ffsocket` or ASE `SocketIOCalculator` binds `/tmp/ipi_<NAME>` (or TCP) and dispatches trial `POSDATA` coordinates and `GETFORCE` requests before advancing velocities or positions.

</div>

<div class="mg-rail-node mg-rail-node--proxy">

<span class="mg-bay-kicker">02 · lupinectl serve-ipi (Pre-Commit Guard)</span>

Dials upstream `--integrator-unix`, binds downstream `--fast-unix` / `--certified-unix` *before* `--spawn`, and evaluates $O(N)$ skewed triclinic MIC $r_{\min}$ plus `FP64`-prewhitened Cholesky `CALM γ` ($\kappa \approx 4 \times 10^8$) on every trial frame.

</div>

<div class="mg-rail-node">

<div class="mg-rail-branch">

<span class="mg-bay-kicker">03A · Peaceful Step ($\gamma < \tau_{\mathrm{refuse}}$, $r_{\min} \ge r_{\mathrm{ZBL}}$)</span>

Dispatches at native speed to downstream fast engine (`LAMMPS fix ipi` CI-tested; `CP2K`, `QE pw.x --ipi`, `VASP/ASE` wire-compatible, not yet CI-tested).

</div>

<div class="mg-rail-branch">

<span class="mg-bay-kicker mg-bay-kicker--vermilion">03B · Breach Escalation ($\gamma \ge \tau_{\mathrm{refuse}}$ or $r_{\min} < r_{\mathrm{ZBL}}$)</span>

Routes pre-commit to `--certified-*` `FP64`/DFT socket or $C^2$-quintic ZBL core shield + writes `0600` `.extxyz` active-learning relabels (`--relabel-dir`).

</div>

</div>

</div>

</div>

<figure class="mg-film-plate" aria-labelledby="rec-workflow-caption">
  <div class="mg-plate-bar">
    <span>FILM 02 · LAB WORKFLOW, IN-FLIGHT i-PI STEERING &amp; EPISTEMIC BASELINES</span>
    <span class="mg-bar-meta">1600 × 1000 · 30 FPS · BYOE &amp; ERROR GEOMETRY</span>
  </div>
  <video controls muted loop playsinline preload="metadata" width="1600" height="1000" poster="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry-poster.jpg?v=4" aria-label="Lupine 1.0 lab workflow, in-flight i-PI steering, paired-DFT baselines, and ambiguity explorer walkthrough">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.webm?v=4" type="video/webm">
    <source src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.mp4?v=4" type="video/mp4">
    <p>Your browser does not support HTML5 video. <a href="/articles/lupine-1-0-proof-carrying-atomistic-observatory/media/lupine-v100-lab-workflow-and-error-geometry.mp4" download>Download the MP4 screen recording</a>.</p>
  </video>
  <figcaption id="rec-workflow-caption"><strong>FILM 02 — Real-lab workflow tour in Lupine 1.0:</strong> (Act I) zero-Python trajectory qualification on Fe–Cr–Ni alloy vacancy migration and i-PI integrator ↔ serve-ipi proxy ↔ engine snippets; (Act II) live 4-Tier First-Principles Paired-DFT baseline switching and 6×6 Kelvin non-cubic Born stability screening on Ti, ZrO₂, and LiFePO₄; (Act III) the 547-case 3-Domain Ambiguity and Lean-Receipt Explorer.</figcaption>
</figure>

<figure class="mg-plate" aria-labelledby="plate-04-caption">
  <div class="mg-plate-bar">
    <span>PLATE IV · SIMULATOR PLUGIN WORKBENCH &amp; SERVE-IPI ATTACH SNIPPETS</span>
    <span class="mg-bar-meta">FE14CR5NI5 BYOE · LAMMPS FIX IPI (CI-TESTED)</span>
  </div>
  <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig01-serve-ipi-workbench.jpg" alt="Lupine 1.0 Simulator Plugin workbench showing i-PI integrator to serve-ipi proxy to engine configuration, LAMMPS/CP2K/Quantum ESPRESSO/ASE snippets, and 4D transport controls" width="1600" height="1000" loading="lazy" decoding="async">
  <figcaption id="plate-04-caption"><strong>PLATE IV —</strong> The Simulator plugin workbench in Lupine 1.0 configured for lupinectl serve-ipi: i-PI integrator ↔ serve-ipi proxy ↔ engine topology, pre-commit CALM γ and ZBL split-routing thresholds, attach snippets for stock LAMMPS fix ipi (CI-tested) alongside CP2K, Quantum ESPRESSO, and VASP/ASE i-PI clients, and live loopback 4D steering controls.</figcaption>
</figure>

<div class="mg-protocol-grid">

<div class="mg-protocol-cell">

<span class="mg-bay-kicker">01 · Sub-Millisecond FP64 Cholesky CALM γ</span>

Each time the upstream integrator proposes trial coordinates via `POSDATA`, `lupinectl serve-ipi` evaluates $O(N)$ skewed triclinic MIC minimum pair separation $r_{\min}$ and per-atom Mahalanobis distance $\gamma$ against a fitted `.calm.json` sidecar *before* choosing which downstream force engine evaluates the step. Because radial Gaussian shell covariances in dense crystals are severely ill-conditioned ($\kappa \approx 4 \times 10^8$), `lupinectl fit-calm` and `serve-ipi` operate on `FP64`-prewhitened Cholesky factors rather than single-precision matrix inverses.

</div>

<div class="mg-protocol-cell">

<span class="mg-bay-kicker">02 · Split Force Routing &amp; Standalone Driver</span>

Peaceful trial steps ($\gamma < \tau_{\mathrm{refuse}}$ and $r_{\min} \ge r_{\mathrm{ZBL}}$) dispatch to the downstream fast engine socket at native speed. Whenever a trial frame breaches $\gamma \ge \tau_{\mathrm{refuse}}$ or approaches core overlap ($r_{\min} < r_{\mathrm{ZBL}}$), `serve-ipi` routes *pre-commit* to the certified `FP64`/DFT socket — or engages its built-in $C^2$-quintic-switched Ziegler–Biersack–Littmark (ZBL) repulsive core shield — before returning `FORCEREADY`, writing `0600` `.extxyz` active-learning snapshots (`--relabel-dir`). Omitting `--fast-*` and `--certified-*` runs `serve-ipi` as a standalone client driver (`--builtin-potential morse-zbl` or `lj-zbl`). Downstream proxy routing is CI-tested on every commit against stock `LAMMPS` (`fix ipi`); `CP2K`, `Quantum ESPRESSO`, and `VASP`/`ASE` snippets use the same `i-PI` wire protocol and `/tmp/ipi_<NAME>` convention, and are not yet CI-tested.

</div>

<div class="mg-protocol-cell">

<span class="mg-bay-kicker">03 · POSIX -pgid MPI/SLURM Supervision</span>

Downstream engine sockets bind *before* any `--spawn` child starts. When supervising multi-rank jobs via `lupinectl exec` or `serve-ipi --spawn`, child simulators launch inside a dedicated POSIX process group (`CommandExt::process_group(0)`, zero `unsafe` blocks). On an unrecoverable physical breach or timeout, Lupine signals the entire `-pgid` tree (`SIGTERM`, followed by a configurable `--kill-grace-seconds` window before `SIGKILL`) and records `SLURM_JOB_ID` / `SLURM_STEP_ID` provenance so `mpirun` and `srun` launches leave zero orphaned ranks on cluster nodes.

</div>

<div class="mg-protocol-cell">

<span class="mg-bay-kicker">04 · Loopback Cockpit &amp; Fail-Closed Privacy</span>

Operators can attach the Lupine 1.0 observatory over a capability-gated `127.0.0.1` WebSocket (`--on-site-ws`) to watch live `LPT2` frames, pause or single-step the running session, adjust $\tau_{\mathrm{refuse}}$ in flight, force a certified `FP64` audit step, or export an `.extxyz` spherical pocket around any suspect atom. Proprietary atomic coordinates remain strictly on-site: every `.lupine.json` receipt (`dev.lupine.simulator-comparison/v1`) passes the `assert_no_raw_coordinates` check in `lupine-protocol` before serialization or cloud checkpointing, replacing raw $(x, y, z)$ positions with domain-separated `lupine-structure-v2` SHA-256 commitments.

</div>

</div>

<div class="mg-section-head">

<span class="mg-section-num">Section 04 · Proof &amp; Negatives</span>

## 4. Closing the Hardware-to-Physics Proof Loop — `TensorLean` PTX Attestation, 4-Tier Paired-DFT & Honest Negatives

</div>

<div class="mg-prose-bay">

<div class="mg-margin-note">
  <span class="mg-margin-kicker">Formal Proof Boundary</span>
  Lean 4 checks arithmetic, stated inequalities, LPT2 quantization bounds, and lowered PTX kernel models (0 sorry, 0 native_decide); it does not check physics, reference data, or pipeline execution.
</div>

<div class="mg-prose-col">

Checking an MLIP trajectory with a monitoring tool is only as trustworthy as the monitor's own arithmetic, its reference baselines, and its willingness to report when a learned rule fails to beat a simple baseline. Lupine 1.0 closes three loops in the desktop and WebAssembly workbench: runtime CUDA PTX SHA-256 attestation, live 4-Tier First-Principles Paired-DFT &amp; $6 \times 6$ Kelvin elasticity, and our preregistered `547`-case 3-Domain Ambiguity Explorer (`0/3` promoted).

</div>

</div>

<div class="mg-triad">

<div class="mg-triad-bay">

<span class="mg-bay-kicker">Loop A · CUDA PTX SHA-256 &amp; LPT2 Bounds</span>

When running on NVIDIA GPUs, the durable worker hashes loaded `libcuda` PTX modules at runtime and attests their SHA-256 digests against the bundled `lupine.ptx_kernel_certificates.v1` registry of `30` `TensorLean`-audited PTX kernels (`20` formally verified production kernels across `sm_80`/`sm_90` — including `FP64` subtract-first energy accumulation, 64-bit neighbor-edge addressing, and `@!`-predicated Voigt/Born-cone guards — alongside `10` machine-refuted counterexample kernels that witness `FP32` ULP erasure, `int32` stride wraparound, and unpredicated tensor-core drift). In the same repository, `LPT2` binary trajectory quantization error bounds are verified in Lean 4 with `0` `sorry`, `0` `native_decide`, and standard axioms (`propext`, `Classical.choice`, `Quot.sound`). Keep the boundary of formal proof clear: Lean 4 checks the arithmetic and stated inequalities behind published numbers, `LPT2` quantization bounds, and lowered PTX kernel models; it does not check the physics, the reference data or the pipeline.

</div>

<div class="mg-triad-bay">

<span class="mg-bay-kicker">Loop B · 4-Tier Paired-DFT &amp; 6×6 Kelvin</span>

In the `Error geometry` workbench, researchers can switch the elastic reference baseline live across four tiers — `300 K Ultrasonic` experimental measurements, `0 K GPAW PAW-PBE`, `0 K GPAW PAW-r²SCAN`, and all-electron `0 K Elk FP-LAPW` — immediately isolating functional reference bias (*Taxonomy T1*) from MLIP model-form error (*Taxonomy T2*) while inspecting a deformed 3D shear supercell. Beyond 3-constant cubic metals, Lupine 1.0 evaluates general anisotropic crystal stiffness via the $6 \times 6$ symmetric Kelvin tensor $K_{ij} = w_i w_j C_{ij}$, with weights $w_i = 1$ for $i \le 3$ and $w_i = \sqrt{2}$ for $i \ge 4$, checking exact Mouhat–Coudert Born mechanical stability (smallest Kelvin eigenvalue $\lambda_{\min}(K) > 0$) across non-cubic phases including `Ti` (hexagonal close-packed), `ZrO₂` (tetragonal), and `LiFePO₄` (orthorhombic olivine).

</div>

<div class="mg-triad-bay">

<span class="mg-bay-kicker mg-bay-kicker--vermilion">Loop C · 547-Case Ambiguity (0/3 Promoted)</span>

Following our house rule that failures sit beside passes, Lupine 1.0 ships an interactive verifier for our preregistered `547`-case held-out ambiguity-triage campaign spanning electronic `-TS`/spin occupation (`139` cases), JARVIS 7-model crystal elasticity (`224` cases), and $\mathrm{Li}^+$ migration-path NEB barriers (`184` cases) under `dev.lupine.ambiguity-campaign-master-receipt/v1`. Across all three domains, `0/3` learned triage policies cleared their preregistered promotion gates — every domain is recorded honestly as `ARCHIVE_NEGATIVE` because learned triage failed to beat matched-budget nearest-example and simple-scale baseline controls at the 95% cluster-bootstrap lower bound.

</div>

</div>

<div class="mg-diptych">
  <figure class="mg-plate" aria-labelledby="plate-05a-caption">
    <div class="mg-plate-bar">
      <span>PLATE V-A · 4-TIER PAIRED-DFT REFERENCE SWITCHER</span>
      <span class="mg-bar-meta">AU FCC SHEAR · T1 VS T2</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig05-paired-dft-and-kelvin-6x6.jpg" alt="Lupine 1.0 Error Geometry workbench showing the live 4-Tier First-Principles Paired-DFT baseline switcher and 3D Au shear supercell" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-05a-caption"><strong>PLATE V-A —</strong> Live 4-Tier First-Principles Paired-DFT baseline switching (300 K Ultrasonic, 0 K GPAW PAW-PBE, 0 K GPAW PAW-r²SCAN, 0 K Elk FP-LAPW) with an interactive 3D sheared crystal supercell.</figcaption>
  </figure>
  <figure class="mg-plate" aria-labelledby="plate-05b-caption">
    <div class="mg-plate-bar">
      <span>PLATE V-B · 6×6 KELVIN NON-CUBIC BORN STABILITY</span>
      <span class="mg-bar-meta">TI HCP · ZRO2 · LIFEPO4</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig05b-kelvin-6x6-noncubic.jpg" alt="Lupine 1.0 general 6x6 Kelvin non-cubic crystal stiffness and Mouhat-Coudert Born mechanical stability screening across Ti HCP, ZrO2 tetragonal, and LiFePO4 orthorhombic" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-05b-caption"><strong>PLATE V-B —</strong> General 6×6 Mouhat–Coudert Kelvin stiffness eigenvalue screening across non-cubic crystals (Ti HCP, ZrO₂ tetragonal, LiFePO₄ orthorhombic), separating Born instability from Taxonomy T4 rounding noise.</figcaption>
  </figure>
</div>

<div class="mg-spread mg-spread--reverse">
  <div class="mg-void-bay">

<div class="mg-void-top">
  <span class="mg-void-index mg-void-index--vermilion">Specimen Bay VI · ARCHIVE_NEGATIVE</span>
  <span class="mg-void-title">Honest Negative Ledger &amp; Deterministic Tamper Refusal</span>

The Ambiguity and Lean-Receipt Explorer verifies the SHA-256 ledger across all `547` held-out cases, confirms `0.00 CCU/hr` post-burst GPU teardown and zero held-out coordinate uploads, and executes live negative-control checks proving that a forged `PROMOTED` verdict or budget-overflow receipt is deterministically rejected.

</div>

<div class="mg-void-ledger">
  <div class="mg-void-stat"><strong>VERDICT:</strong> 0 / 3 promoted (ARCHIVE_NEGATIVE)</div>
  <div class="mg-void-stat"><strong>TEARDOWN:</strong> 0.00 CCU/hr · 0 raw coordinates</div>
  <div class="mg-void-stat"><strong>AXIOMS:</strong> propext · Classical.choice · Quot.sound</div>
</div>

  </div>
  <figure class="mg-plate" aria-labelledby="plate-06-caption">
    <div class="mg-plate-bar">
      <span>PLATE VI · 3-DOMAIN AMBIGUITY &amp; LEAN-RECEIPT EXPLORER</span>
      <span class="mg-bar-meta">547 HELD-OUT CASES · 0/3 PROMOTED</span>
    </div>
    <img src="/articles/lupine-1-0-proof-carrying-atomistic-observatory/images/lupine-v100-fig06-ambiguity-lean-receipts.jpg" alt="Lupine 1.0 3-Domain Ambiguity and Lean-Receipt Explorer displaying 547 held-out cases, 95% cluster-bootstrap intervals against matched-budget controls, and 0/3 PROMOTED ARCHIVE_NEGATIVE verdicts" width="1600" height="1000" loading="lazy" decoding="async">
    <figcaption id="plate-06-caption"><strong>PLATE VI —</strong> The 3-Domain Ambiguity and Lean-Receipt Explorer auditing 547 held-out cases across electronic, elastic, and path-barrier domains: 95% cluster-bootstrap intervals against matched-budget controls, 0/3 PROMOTED · ARCHIVE_NEGATIVE verdicts, 0.00 CCU/hr GPU teardown receipt, and Lean 4 axiom footprint verification.</figcaption>
  </figure>
</div>

<div class="mg-section-head">

<span class="mg-section-num">Section 05 · Release Index</span>

## 5. Run Lupine 1.0 in Your Lab Today

</div>

<div class="mg-prose-bay">

<div class="mg-margin-note">
  <span class="mg-margin-kicker">Checksum Gate</span>
  Verify every installer or archive against SHA256SUMS before execution; installers carry no commercial publisher certificate.
</div>

<div class="mg-prose-col">

Lupine 1.0.0 (`desktop-v1.0.0`, build 16) is available under the MIT License as native desktop installers, zero-dependency static Linux `musl` CLI tools for HPC login and compute nodes, and a self-contained offline HTML verification bundle. Every artifact is cross-checked against `SHA256SUMS` at build time. The installers carry no publisher certificate: the macOS disk image is ad hoc-signed and not notarized, and the Windows installer has no Authenticode signature, so macOS Gatekeeper and Windows SmartScreen may warn about an unidentified developer or unknown publisher. Verify the download against `SHA256SUMS` before opening it.

</div>

</div>

<div class="mg-ledger">

<div class="mg-plate-bar">
  <span>LEDGER I · OFFICIAL DESKTOP-V1.0.0 RELEASE ARTIFACTS (BUILD 16)</span>
  <span class="mg-bar-meta">MIT LICENSE · SHA-256 VERIFIED</span>
</div>

<div class="mg-ledger-row mg-ledger-row--head">
  <span>Target Platform</span>
  <span>Package Scope &amp; Signing Note</span>
  <span>Direct Release Artifact</span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Linux x86_64 · Portable</span>
  <span class="mg-ledger-desc">Native pure-Rust desktop observatory archive</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-linux-x86_64.tar.gz">Lupine-1.0.0-linux-x86_64.tar.gz</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Linux x86_64 · Debian/Ubuntu</span>
  <span class="mg-ledger-desc">System .deb desktop package (build 16)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/lupine-desktop_1.0.0-16_amd64.deb">lupine-desktop_1.0.0-16_amd64.deb</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Linux x86_64 · Static musl CLI</span>
  <span class="mg-ledger-desc">Zero-dependency HPC tools (lupinectl, durable_session_worker, lupine-lab)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-durable-tools-linux-x86_64-musl.tar.gz">Lupine-1.0.0-durable-tools-linux-x86_64-musl.tar.gz</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">macOS Universal</span>
  <span class="mg-ledger-desc">Apple Silicon &amp; Intel disk image (ad hoc-signed, not notarized)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-macos-universal.dmg">Lupine-1.0.0-macos-universal.dmg</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Windows x64 · Installer</span>
  <span class="mg-ledger-desc">Native x64 setup executable (unsigned, no Authenticode)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-windows-x86_64-setup.exe">Lupine-1.0.0-windows-x86_64-setup.exe</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Windows x64 · Portable</span>
  <span class="mg-ledger-desc">Standalone portable .zip archive (unsigned)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-windows-x86_64.zip">Lupine-1.0.0-windows-x86_64.zip</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">WebAssembly · Self-Hosted</span>
  <span class="mg-ledger-desc">Cloudflare / static HTTP WebAssembly + WebGL2 lupi-stage bundle</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-cloudflare-wasm.tar.gz">Lupine-1.0.0-cloudflare-wasm.tar.gz</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Desktop Source Archive</span>
  <span class="mg-ledger-desc">Auditable Rust &amp; GLSL ES 3.00 source snapshot</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-desktop-source.zip">Lupine-1.0.0-desktop-source.zip</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Offline HTML Replay</span>
  <span class="mg-ledger-desc">Self-contained single-file study verifier (zero network calls)</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/Lupine-1.0.0-replay.html">Lupine-1.0.0-replay.html</a></span>
</div>

<div class="mg-ledger-row">
  <span class="mg-ledger-target">Cryptographic Manifest</span>
  <span class="mg-ledger-desc">Build-locked SHA-256 digests across all release binaries</span>
  <span class="mg-ledger-asset"><a href="https://github.com/alexwelcing/lupine-rhizo/releases/download/desktop-v1.0.0/SHA256SUMS">SHA256SUMS</a></span>
</div>

</div>

### Three-line CLI quickstart (`lupinectl`)

Unpack the static `musl` archive on any Linux workstation or cluster node — no Python environment, Conda setup, or root access is required:

<div class="mg-cli-stack">

<div class="mg-cli-plate">
  <div class="mg-cli-bar">
    <span class="mg-cli-step">Protocol 01 · Fit &amp; Qualify</span>
    <span>FP64 Cholesky .calm.json sidecar + local .extxyz / .lammpstrj / VASP qualification</span>
  </div>

```bash
./lupinectl fit-calm --input ./ref_equilibrium.extxyz --output ./alloy.calm.json
./lupinectl qualify --input ./fe_cr_ni_vacancy_hop_lab.extxyz --calm-model ./alloy.calm.json \
  --on-site-traj ./vacancy_hop.lptraj --output ./vacancy_hop.lupine.json
```

</div>

<div class="mg-cli-plate">
  <div class="mg-cli-bar">
    <span class="mg-cli-step">Protocol 02 · Live O(N) Tail</span>
    <span>Stream growing LPT2 frames over 127.0.0.1 WebSocket to the 4D observatory</span>
  </div>

```bash
./lupinectl watch --input ./run/dump.lammpstrj --thermo ./run/log.lammps \
  --calm-model ./alloy.calm.json --on-site-traj ./run/live.lptraj \
  --on-site-ws 127.0.0.1:7878 --halt-file ./run/breach.json
```

</div>

<div class="mg-cli-plate">
  <div class="mg-cli-bar">
    <span class="mg-cli-step">Protocol 03 · Pre-Commit i-PI Proxy</span>
    <span>Interpose serve-ipi between an i-PI / ASE integrator (ipi_md) and stock LAMMPS (lupine)</span>
  </div>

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

</div>

</div>

<div class="mg-colophon-foot">

All source code, `#![forbid(unsafe_code)]` Rust crates (`lupine-protocol`, `lupine-atomistic`), `TensorLean` PTX certificate manifests, and preregistered negative-result ledgers live in [alexwelcing/lupine-rhizo](https://github.com/alexwelcing/lupine-rhizo); our broader record of passes, failures, and retractions is maintained on [/results/](/results/) and [/corrections/](/corrections/).

</div>

</div>
