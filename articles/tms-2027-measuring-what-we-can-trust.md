# Lupine Science is heading to TMS2027

> **Type:** Conference announcement
> **Date:** 2026-09-05
> **Updated:** 2026-12-28
> **Deck:** How measuring simulation error can help us choose the next experiment.
> **Summary:** A poster abstract was accepted for TMS2027 (Orlando, 14–18 March 2027). It is a conference presentation, not a paper. The accepted abstract described a universal error "hyper-ribbon"; our record no longer supports that, and the proceedings manuscript replaces it with narrower measurement claims.
> **Status:** Published
> **OG Image:** /articles/tms-2027-measuring-what-we-can-trust/hero.jpg

<div class="conference-facts">
  <p><span class="conference-label">When</span><strong>14–18 March 2027</strong></p>
  <p><span class="conference-label">Where</span><strong>Orlando, Florida</strong></p>
  <p><span class="conference-label">Contribution</span><strong>Poster presentation</strong></p>
</div>

<p class="lead">Before a researcher commits to the next experiment, a simulation can help them decide where to look. But how do we know when its answer is reliable enough to guide that choice?</p>

That question is taking Lupine Science to the **TMS 2027 Annual Meeting & Exhibition**, held March 14–18 at the Orlando World Center Marriott in Orlando, Florida. Alex Welcing will present a poster in **Accelerating Innovation in Materials and Manufacturing**. The abstract received acceptance on August 31, 2026. [Conference details](https://www.tms.org/TMS2027).

## A convincing simulation still needs a reference

Materials researchers use computer models to explore how atoms interact: how a crystal responds to pressure, how strongly its atoms bind, or what happens around a defect. An *interatomic potential* is the mathematical model that makes these calculations practical.

Every such model is an approximation. A model that reproduces one property well can miss another. If a simulation guides the choice of an alloy or a battery material, that gap can matter to the next experiment. This is why resources such as the [NIST Interatomic Potentials Repository](https://www.ctcms.nist.gov/potentials/) provide both models and tools for judging where they apply.

Measuring error means comparing a prediction with a clearly specified reference. That reference might be an experiment or a calculation made at another level of approximation. Its physical conditions matter. So does the property being measured.

## Would you run the larger cell?

In a separate TensorNet/PBE benchmark, we repeated a single unit cell three times along each axis. Across 16 cubic metals, that barely changed the average error in three elastic constants against a 0 K calculation. Nickel and iron moved in opposite directions.

<div class="conference-cells">
  <p>Mean absolute error (GPa) <span>1×1×1 → 3×3×3</span></p>
  <a href="/results/#elastic-nickel"><strong>Nickel</strong> <span>{{ELASTIC_NI}}</span></a>
  <a href="/results/#elastic-iron"><strong>Iron</strong> <span>{{ELASTIC_FE}}</span></a>
  <a href="/results/#cell-size"><strong>All 16 metals</strong> <span>{{ELASTIC_MEAN}}</span></a>
</div>

Choose a metal to inspect its predicted shear stiffness (C₄₄). Could you resolve the difference between the two cell sizes? Match the crystal structure and temperature, then consider measurement uncertainty and repeatability.

Each comparison also opens the free Lupi catalog. Its demos illustrate other interatomic potentials in 3D, separate from the TensorNet calculations above.

## Learn from the pattern of mistakes

Our poster asks whether errors across existing potentials contain patterns that can help us anticipate where another prediction may need closer examination.

The research starts with archived material-property predictions and their reference values. It examines how errors vary together, then tests prediction on held-out materials while excluding related publication groups from the fitting data. The immediate focus is equilibrium properties of cubic metals, especially their elastic response: how they resist small deformations.

The practical question is simple: **can an error we already know help us decide what to measure next?** Answering it requires checking the reference, comparing with simple baselines, and keeping unsuccessful tests in view. A pattern is useful only within the conditions where it has been tested.

<div class="conference-question">
  <span class="conference-label">The question we are bringing</span>
  <p>What would we need to measure before we could trust the next prediction?</p>
</div>

## What this milestone means

The accepted poster is titled **“From Transferability to Prediction: The Error Geometry of Interatomic Potentials.”** It gives us a place to discuss error measurement with the materials and manufacturing community, share the boundaries of the evidence, and sharpen the next validation experiment.

<div class="callout warning">
  <strong>What the accepted abstract said, and what we will present.</strong> The accepted abstract described a universal error “hyper-ribbon” that carries over from classical potentials to machine-learned ones and makes transferability predictable. Our record no longer supports that. Registered stress tests did not support it, and the proceedings manuscript replaces it with narrower measurement claims: error geometry is measurable only relative to a stated model family, property, material class and reference convention. The poster will present the narrower claims. The retired wording is listed in our <a href="/corrections/">corrections log</a>.
</div>

Our longer-term goal is to help researchers spend their experimental and computational effort on better-informed choices. Establishing whether this approach saves work in a prospective materials campaign is a next test. The announcement marks acceptance of a poster abstract. It is a conference presentation, not a paper, and no Lupine paper has been peer-reviewed or accepted yet.

The animation above expresses that journey as a survey: scattered traces, reference landmarks, and a path that reaches toward an unfinished landscape. It is an original conceptual illustration. Its shapes do not encode measurements or imply that uncertainty has disappeared.

## Meet us in Orlando

If you build atomistic models, measure material properties, or use simulations to choose experiments, we would welcome a conversation at TMS2027. We are especially interested in the measurements you rely on when a simulation gives a plausible answer and the next decision matters.

**Presenter:** Alex Welcing, Lupine Science. **Poster session time and location:** to be announced by TMS. We will add the session details here when they are assigned.

[Explore the conference](https://www.tms.org/TMS2027) · [Read the Lupine research collection](https://library.lupine.science) · [Explore LUPI](https://lupi.live)
