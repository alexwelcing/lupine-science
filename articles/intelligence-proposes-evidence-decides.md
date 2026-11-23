# Intelligence Proposes, Evidence Decides

> **Where we stand on AI, and how we choose what to measure**
> **Type:** Position
> **Date:** 2026-11-23
> **Deck:** Our stance on AI and innovation: general models make proposing cheap, but problems that bear on the planet's condition are decided by specific evidence, gathered one problem at a time. That is where we choose to work.
> **Summary:** Our stance, November 2026. Smarter general models make it cheaper to propose answers, not faster to check them against the physical world. In our own tests the hardest failures were specific and did not transfer. We choose what to measure by asking where a wrong prediction would cost the planet most. A direction, not a result.
> **Status:** Direction
> **Evidence Status:** Direction: a statement of where we stand and how we choose problems, not a result. The Lupine results cited below are quoted from our results page with their scope. Our evidence is about machine-learned models of atoms; the wider lesson about general AI is our view, not something we have tested. We make no climate, environmental or risk-reduction claim of our own; literature figures are attributed to their sources. Drafted with AI assistance; the founder is responsible for every claim.

---

<p class="lead">Much of the money and attention in AI is going into general intelligence: models that can do a little of everything. We use those models every day, and they are remarkable. But they are not the unit in which the problems we care about get solved. A solid electrolyte, a carbon-capture sorbent and a catalyst that breaks down a forever chemical are each decided by a specific number at a specific atomic site, and the evidence for that number has to be gathered one problem at a time. This piece says where we stand, what our own record says about it, and how it shapes what we choose to measure.</p>

## What general intelligence changes, and what it does not

Science runs on one loop: propose how the world might be, test the proposal against the world, keep what survives.

General models have made the first step cheap. They propose structures, read literature, write analysis code and draft arguments faster than any team. We use them for all of that, and we [say how](https://github.com/alexwelcing/lupine-rhizo/blob/main/docs/ai-and-data.md).

They have not made the second step faster. The physical world answers at the speed of synthesis, measurement and reference calculation. A model can be fluent about a material that has never been tested, and nothing in its fluency tells you whether it is right.

So as general models get better at proposing, the share of proposals anyone can check goes down, and evidence about a specific prediction becomes worth more. We think this is the most important consequence of general AI for physical science: the cheaper an answer gets, the more a checked one is worth.

Our own rule for the AI agents that work inside Lupine Science says the same thing in operational terms: a model score is a recommendation, not evidence, and a successful model call is not a successful experiment.

## What our own record says

We did not start here. Our early work bet on generality: that different models share one error direction, and that one correction could carry across many materials. Our own tests did not support either idea, and the public claims we built on them are retired in our [corrections log](/corrections/).

The models we study are machine-learned interatomic potentials (MLIPs): fast AI models that stand in for quantum-mechanical calculations of how atoms push and pull on each other. The newest are "foundation" or "universal" models, trained to cover most of the periodic table. They are the general-purpose intelligence of atomistic simulation, and our record on them is a small, measured version of the argument above.

- **The order is right, the size is wrong.** Across 21 materials and 228 published reference values, four foundation MLIPs ranked surface energies almost correctly (Spearman 0.88–1.00) while missing magnitudes by tens of percent ([details](/articles/the-order-is-right-the-size-is-wrong/)). A lab deciding whether a material is worth making needs the size, not just the order.
- **The useful chemistry is where the models miss.** On a 30-path Li-ion migration-barrier panel, MACE-MP-0 small and medium, MACE-MPA-0 medium and CHGNet missed a 40 meV gate (MAE 135.0–242.5 meV on completed paths) ([Round 4](/articles/four-gates-three-honest-failures-one-live-experiment/)). Migration barriers govern how fast ions move through a solid electrolyte. Others have documented a systematic softening of universal MLIPs away from equilibrium, where surfaces, defects and reactions live[^1].
- **Some physics is not in the model at all.** Our Round 4 magnetism campaign abstained: no available model had the spin physics it needed. A model with no way to represent spin cannot be reasoned into getting magnetism right; that gap closes only with new physics and new data.
- **Corrections we carried further made things worse.** On CoCrNi and CoCrFeNi, a correction learned on elemental fcc metals made median bulk-modulus error worse: 9.1% to 16.9% ([details](/articles/the-correction-that-hurt-and-the-theorem-that-stopped-it/)). In Round 4, every selected correction made catalyst-adsorption holdout error worse.
- **What held was narrow.** For nine fcc metals, an error field fitted to three other properties predicted the never-fitted (110) surface-energy error of four foundation MLIPs, significantly for three of the four. Used as an energy-only correction beside CHGNet, it cut blind (110) surface-energy error from 9.7% to 1.5% on nickel and from 28.0% to 13.7% on copper: one model, two metals, one facet ([details](/articles/a-smooth-environment-resolved-error-field/)).

None of this says these models are bad. It says that generality is a claim to be tested property by property and material class by material class, and that the failures that matter most are the ones an average hides. Every one of those results is on [/results/](/results/), failures included.

Our evidence is about one kind of general model, in one field. We think the pattern is wider, but we have not tested it elsewhere, and we mark it as a belief.

## Where advances on specific problems come from

If general intelligence is not the bottleneck, what is? On the problems we work on, we see three things that a more capable general model cannot supply by itself.

1. **Reference data from the regime that matters.** Models learn mostly from atoms sitting comfortably in bulk crystals. The chemistry that stores energy, binds carbon or breaks a carbon–fluorine bond happens at surfaces, defects, pore windows and transition states. Where good reference data for those environments is missing, it has to be calculated or measured, one system at a time.
2. **Measurement of where models fail, inside the average.** A pooled error can hide exactly the case a lab cares about. We learned this on ourselves: a pooled result we once reported was a class-composition artifact, and we withdrew it. Leaderboards average; decisions are made about one material.
3. **Tests that are allowed to fail.** Pass lines written down before the test runs, records locked, and the verdict published whether it passes, fails or abstains. A field that publishes only what works will spend its intelligence, general or otherwise, rediscovering what does not.

This is unglamorous work. We think it is where the next real gains on physical problems will come from, and it is what we build.

## How we choose what to measure

Models of atoms are unreliable in many places. We cannot measure all of them, so we need a rule for choosing. Ours is this: **we measure where a wrong prediction would cost the planet most.**

The stakes behind that rule are documented by others. The planetary boundaries framework tracks nine Earth-system processes that have kept conditions within the stable range in which human societies developed. Richardson and colleagues found six of its nine boundaries transgressed in 2023[^2], and the 2025 Planetary Health Check from the Potsdam Institute for Climate Impact Research and the Stockholm Resilience Centre assessed seven of nine, adding ocean acidification[^3]. The IPBES global assessment estimated that around a million animal and plant species are threatened with extinction[^4]. When we say *planetary risk*, we mean this: the long-run risk that degraded planetary conditions push ecosystems, and the societies that depend on them, toward losses that cannot be undone.

Materials are not the whole answer to any of these problems. Policy, economics and behaviour carry much of the weight. But several of them have a materials step that nothing else can skip, and in each the deciding property lies away from the bulk, near-equilibrium configurations most models learn from, which is where our tests found the largest errors:

- storing clean electricity: [solid electrolytes and cathodes](/articles/from-predicted-crystal-to-commercial-cell/), decided by migration barriers and defects
- capturing carbon and making fertiliser without fossil heat: [sorbents and ammonia catalysts](/articles/five-materials-for-5-to-12-gtco2-year/), decided by binding and reaction barriers
- building with less carbon: [cement chemistry](/articles/cement-concrete-and-the-weight-of-the-built-world/), decided by metastable and hydrated phases
- cutting [methane and refrigerant](/articles/methane-and-refrigerants-cutting-the-non-co2-climate-forcers/) emissions, decided by catalyst barriers and the behaviour of new fluids and caloric solids
- cleaning [water and air](/articles/water-and-air-correcting-the-molecules-we-drink-and-breathe/), decided by pore windows and surface sites
- destroying [forever chemicals and recovering critical minerals](/articles/critical-minerals-pfas-and-the-remediation-imperative/), decided by selective binding and bond-breaking

Before a problem becomes a campaign, it has to pass three questions:

1. **Stakes.** Does it bear on a planetary boundary, by published estimates? Those estimates stay attributed to their sources; they are never our outcome.
2. **Exposure.** Is the deciding property one where models are least reliable, so that a wrong ranking could send labs, money and years the wrong way?
3. **Testability.** Can we measure it against published references, with a pass line written before the test runs?

When the answer to the third question is no, we say so, abstain, and publish what reference data or missing physics would be needed. An honest map of where no model can yet be trusted is useful to model builders and labs, and it is part of the work.

Planetary risk is how we choose where to look. It is not a claim about what we have achieved. We have not measured or enabled any climate or environmental outcome.

## Why high stakes raise the bar

When the stakes are this high, it is tempting to let urgency stand in for evidence. We have done it: an early title of ours put a climate figure on materials we had not tested, by adding up literature estimates. We retired it, and the retirement is in the [corrections log](/corrections/).

A wrong prediction on a planetary problem costs more than a wrong prediction elsewhere, because it spends lab years, capital and time that the problem does not have. That is why the stakes make us stricter, not louder: gates set in advance, failures published beside passes, and no outcome claimed that we have not measured.

## What this commits us to

1. **Test generality, do not assume it.** When a general model is said to work across a domain, we test it property by property and report where it holds and where it does not.
2. **Choose lanes by stakes, in the open.** We use the three questions above, and when we drop a lane we say which question it failed.
3. **Never claim the planet's outcome as ours.** Literature estimates of impact appear attributed, in the body, never in a headline.
4. **Publish failures and abstentions,** including where the physics a problem needs is missing from every available model.
5. **Use AI, disclose it, and keep a person responsible.** We work with AI agents, we say how, and the founder is responsible for every public claim.

## The invitation

If you build models, and yours carries physics others lack, such as spin, charge transfer or long-range interactions, we would like to test it where it matters. If you hold reference data or synthesis results for surfaces, defects, barriers or binding sites in any of the lanes above, that data is the yardstick this work depends on, and we would like to hear from you.

General intelligence will keep getting better at proposing. The planet will keep answering only to what works. Our work is the part in between.

**Check the record: [every result, failures included](/results/).**

[^1]: B. Deng *et al.*, "Systematic softening in universal machine learning interatomic potentials," *npj Computational Materials* **11**, 9 (2025). https://doi.org/10.1038/s41524-024-01500-6

[^2]: K. Richardson *et al.*, "Earth beyond six of nine planetary boundaries," *Science Advances* **9**, eadh2458 (2023). https://doi.org/10.1126/sciadv.adh2458

[^3]: Potsdam Institute for Climate Impact Research and Stockholm Resilience Centre, *Planetary Health Check 2025* (September 2025). https://www.planetaryhealthcheck.org/

[^4]: IPBES, *Summary for Policymakers of the Global Assessment Report on Biodiversity and Ecosystem Services* (2019). https://www.ipbes.net/global-assessment
