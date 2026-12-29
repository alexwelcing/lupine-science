# A smooth, environment-resolved error field behind uMLIP errors on fcc metals

> **Type:** Results note
> **Date:** 2026-07-02
> **Updated:** 2026-12-29
> **Deck:** Universal machine-learned interatomic potentials (uMLIPs) err systematically away from equilibrium; the test is whether those errors share a single, measurable shape.
> **Summary:** For nine fcc metals, a linear extrapolation from two surface errors plus a vacancy term predicted the never-fitted (110) surface-energy error of four foundation MLIPs at r = 0.906 across 36 model–material cells (material-clustered 95% CI 0.82–0.96; permutation null centred near 0.44; significant for three of the four models). In a separate experiment, a cubic energy correction beside CHGNet cut blind (110) surface-energy error from 9.7% to 1.5% on nickel and from 28.0% to 13.7% on copper: one model, two metals, one facet.
> **Status:** Published
> **Evidence Status:** Internally checked against the hashed records; not independently reproduced and not peer-reviewed. Lean checks the arithmetic and stated inequalities behind these numbers, not the physics, the reference data or the pipeline.
> **Featured:** 3
> **Ontology:** T2, E1, E5

<div class="callout claim">
  <strong>Claim (scoped).</strong> On fcc metals, the surface and vacancy errors we measured for four universal machine-learned interatomic potentials behave like projections of one smooth error field over local atomic environments, with coordination deficit as the leading coordinate. The blind test below holds for three of the four models.
</div>

<p class="lead">
Foundation machine-learned interatomic potentials (uMLIPs) match near-DFT accuracy on bulk properties but fail on the surfaces, vacancies, and planar faults that dominate real materials practice. On fcc metals, the evidence here shows that those failures are not independent: they follow a smooth field over local atomic environments. The field is measured from three standard observables and predicts a fourth, never-fitted observable with zero adjustable parameters. A separate test of a cubic energy correction alongside one model improved one blind facet on two metals.
</p>

---

## Evidence summary

[Method correction · 29 December 2026](/corrections/#figure-4-forecast). We previously attributed the Figure 4 forecast to the cubic used in Figure 5. The plotted values and reported results are unchanged.

Read the four forecasts for [silver](/studies/copper-110/#silver) and [platinum](/studies/copper-110/#platinum) side by side with the computed errors. Then see [the separate energy correction](/studies/copper-110/#correction) tested on copper and nickel.

- **Data.** 21 materials × 4 uMLIPs × up to 9 properties = 228 provenance-annotated reference values. Four models: CHGNet 0.4.2, MACE-MP-0 small, MACE-MP-0 medium, MACE-MPA-0.
- **Figure 4 forecast.** For each model and metal, we used the (100) and (111) surface errors to [extrapolate a straight line](https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/paper/figures/envfield/common.py#L354-L394) to seven neighbors. We added the contribution of the eleven-neighbor layer beneath the surface, estimated from the vacancy formation error. We held out (110) for the comparison.
- **Result.** Across 36 (model, material) cells — nine fcc metals × four models — the blind prediction attains **r = 0.906** (material-clustered 95 % CI [0.82, 0.96]), exceeding all 10,000 within-model material permutations (**p = 10⁻⁴**). That null is centred at r = 0.44, not zero, because pooling across models shares error scales. Per model the result is significant for CHGNet, MACE-MP-0 small and MACE-MPA-0, but not for MACE-MP-0 medium (r = 0.47, p = 0.10, n = 9). Subtracting the forecast from the computed error leaves a median absolute residual of 0.066 J/m², compared with 0.104 J/m² without subtraction (p = 0.036).
- **Figure 5 energy correction.** In a [separate CHGNet run](https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/data/y_matrix_runs/envfield_experiment/report.json#L4-L87), a cubic correction reduced the absolute relative error on the held-out (110) facet from 9.7 % to 1.5 % for nickel and from 28.0 % to 13.7 % for copper. This test covers one model, two metals and one facet. The bulk lattice constants agreed to four decimal places before and after correction. The reported MD run was stable with 15.6 % overhead. Force error against a MACE-MPA-0 proxy on rattled Ni(110) slabs is unchanged.
- **Verdict.** Supported for fcc first-shell environments on three of four models; open beyond fcc metals. Where rankings invert, a Lean-checked inequality shows that no monotone correction can recover both orders.

## The error landscape

![Figure 1: Bulk observables are accurate, but defect-family observables err 15–60× worse per model.](fig1.png)

![Two parallel rows of four unmarked engineering coupons on stepped mechanical pedestals, both rows preserve the same order while the pedestal heights differ — The pedestal ordering shows rank agreement despite mismatched measured magnitude](images/a-smooth-environment-resolved-error-field-inline-01.jpg)

Bulk observables (lattice constants, formation enthalpies) are accurate: median relative errors < 0.5 % and ≈ 3 % respectively. Defect-family observables — surface energies, vacancy energies, stacking-fault energies — err 15–60× worse. This defect/bulk asymmetry is the signature the field explains.

## Rankings survive where magnitudes fail

Across materials, predicted rankings track reference rankings closely for surfaces (Spearman ρ = 0.88–1.00), vacancies (0.84–0.93), and bulk moduli (0.82–0.85), even while magnitude errors reach tens of percent. Ordinal faithfulness is the invertibility condition for any monotone error model; its selective failure marks where no such model can apply.

## The field and its blind test

![Figure 4: The environment error field predicts the never-fitted γ₁₁₀ observable with r = 0.906.](fig4.png)

![A sealed prediction cartridge locked in a cradle outside an independent compression-test chamber, with the specimen entering through a separate hatch — The sealed prediction remains untouched until the independent measurement is complete](images/a-smooth-environment-resolved-error-field-inline-02.jpg)

The core hypothesis is simple: the model's energy error is a smooth function of local coordination, accumulated per atom.

> E_model(config) − E_ref(config) ≈ Σᵢ Δε(cᵢ), with Δε(12) ≡ 0 for fcc bulk.

In Figure 4, Δε(*c*) is the signed energy error per atom with *c* nearest neighbors. The (100) and (111) surfaces give Δε(8) and Δε(9). Extending the line one step gives the top-layer estimate Δε(7) = 2Δε(8) − Δε(9). Dividing the vacancy formation error by twelve gives Δε(11) for the layer below.

We added Δε(7) and Δε(11), then converted the sum to energy per surface area. We compared that forecast with the computed (110) error, model minus DFT. Across the [36 forecast and error pairs](https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/data/y_matrix_runs/analysis/statistical_hardening.json#L12-L237), r = 0.906. The permutation null is centred at 0.44. Three of the four models were individually significant.

## From field to run time

![Figure 5: The correction recovers fitted observables and improves the blind facet.](fig5.png)

Figure 5 asks whether changing the calculator improves its output. For nickel and copper separately, we fit a [cubic through four points](https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/python/lupine_distill/statics/envfield.py#L1-L12) at 8, 9, 11 and 12 neighbors, with zero error at 12. The [CHGNet experiment](https://github.com/alexwelcing/lupine-rhizo/blob/f8a8445aced9b43439cf0b135b6a23dcb5cd9b5e/archive/2026-07-01/python/scripts/envfield_experiment.py#L78-L116) subtracted this energy contribution over all atoms and recomputed the surface energies. The (110) values stayed out of the fit.

- **Statics.** The fitted observables agree with the references to the reported precision. The blind γ₁₁₀ error falls from 9.7 % to 1.5 % on nickel and from 28.0 % to 13.7 % on copper.
- **Forces (null result).** Force RMSE against a MACE-MPA-0 proxy (not DFT) on twenty rattled Ni(110) slabs is unchanged — the v1 field is an energy-level correction; correcting forces requires a continuous-coordinate extension.
- **Dynamics.** 1,000 steps of 300 K Langevin NVT on Ni(110) run stably with 15.6 % wall-time overhead.

## Provable boundaries

Correction has jurisdiction only where order survives. Where rankings invert — for example, MACE-MP-small ordering SFE(Ni) ≤ SFE(Al) while references order the reverse — a machine-checked proof shows that no monotone correction can recover both. Lean 4 checks the arithmetic and stated inequalities behind these numbers, over SHA-256-pinned data; it does not check the physics, the reference data or the pipeline. At the 10⁻⁴ J/m² precision used for checking, one cell's improvement rounds to zero, so we report 26 of 36 cells improved (27 of 36 at float64).

![A compact correction plate inserted between an interatomic-model cartridge and a finite-element fatigue-test fixture for one turbine-blade coupon — The plate applies a bounded local correction before the coupon simulation reaches the fatigue fixture](images/a-smooth-environment-resolved-error-field-inline-03.jpg)

## Conclusion

<div class="callout proof">
  <strong>Conclusion.</strong> For fcc metals, the uMLIP errors we measured away from equilibrium are not a collection of independent failures. They behave like the projection of a smooth, environment-resolved error field that can be measured from three observables and predicts a fourth for three of four models. In a separate test, a cubic energy correction beside one model improved one blind facet on two metals. Lean-checked inequalities mark where a monotone correction cannot apply.
</div>

Whether the field extends beyond fcc metals, and whether a correction built on it holds elsewhere, is open. In Round 4 (July 2026) the raw models missed our barrier gate and our adsorption and lattice/elastic correction tests failed; in Round 5 our barrier correction abstained for all four models. See [Round 4](/articles/four-gates-three-honest-failures-one-live-experiment/) and [the Z1 barrier panel](/articles/the-materials-we-test-against/).

## Audit links

- [Manuscript source (lupine-rhizo)](https://github.com/alexwelcing/lupine-rhizo/blob/main/paper/environment-error-field-2026-07-02.md)
- [Figures and SHA-256 manifest](https://github.com/alexwelcing/lupine-rhizo/tree/main/paper/figures/envfield)
- [Y-matrix evidence corpus](https://github.com/alexwelcing/lupine-rhizo/tree/main/data/y_matrix_runs)
- [Lean 4 proof modules](https://github.com/alexwelcing/lupine-rhizo/tree/main/lean-spec/LupineEvidence)
- [Hypothesis ledger, including our self-corrections](https://github.com/alexwelcing/lupine-rhizo/blob/main/docs/conjectures/ledger.md)