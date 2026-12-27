// Programme, operating approach, software remit and contact routes. These are
// marketing pages, not publication indexes or additional scientific verdicts.
// Both the full article build and the dependency-free focused build use these
// renderers, so the public story and the scope boundaries cannot drift.
import { SITE, escapeHtml, testedRows } from './discovery.mjs';

const RESEARCH_REPO = 'https://github.com/alexwelcing/lupine-rhizo';
const RELEASE_NOTE = '/articles/lupine-1-0-proof-carrying-atomistic-observatory/';
const AI_ACCOUNT = `${RESEARCH_REPO}/blob/main/docs/ai-and-data.md`;

function evidenceRow(company, id) {
  const row = testedRows(company).find((item) => item.id === id);
  if (!row) throw new Error(`marketing page requires evidence row "${id}"`);
  return row;
}

function evidenceExample(company, id, question, ...explanation) {
  const row = evidenceRow(company, id);
  const statusClass = row.status.toLowerCase().replace(/[^a-z]+/g, '-');
  return `      <article class="programme-item" id="${escapeHtml(row.id)}">
        <p class="page-label"><span class="result result-${statusClass}">${escapeHtml(row.status)}</span></p>
        <h3>${escapeHtml(question)}</h3>
        ${explanation.map((paragraph) => `<p>${escapeHtml(paragraph)}</p>`).join('\n        ')}
        <p><strong>${escapeHtml(row.what)}</strong></p>
        <p>${escapeHtml(row.scope)}</p>
        <p><a href="${escapeHtml(row.href)}">Read the source →</a> · <a href="/results/#${escapeHtml(row.id)}">Scope and verdict →</a></p>
      </article>`;
}

function emailLink(company, subject, label) {
  const { user, domain } = company.email;
  return `<a class="mail" href="#contact-details" data-u="${escapeHtml(user)}" data-d="${escapeHtml(domain)}" data-subject="${escapeHtml(subject)}"${label ? ' data-keep-text' : ''}>${escapeHtml(label || `${user} [at] ${domain}`)}</a>`;
}

export function renderApproachMain(company) {
  const approach = company.operatingApproach;
  const steps = [
    { title: 'Choose a reference', text: 'A reference is the value we compare a prediction with. It might come from a lab experiment or another calculation. Record the material, the property and the conditions for both.' },
    { title: 'Consider other explanations', text: 'Temperature can change stiffness. Two calculations can also treat electrons differently. We investigate how much the comparison, the model and even rounding by the computer might matter.' },
    { title: 'Set a test before looking', text: 'Spell out a prediction and what would count as a failure. Set aside part of the evidence. If a pattern appears in the rest, can it predict what we held back?' },
    { title: 'Keep the record', text: 'Publish the data, code and outcome. Report failures, explain when we had to abstain and label any changes made after seeing the results. Keep the original decision visible.' },
  ];
  const stepsHtml = steps.map((step) => `      <article class="programme-item">
        <h3>${escapeHtml(step.title)}</h3>
        <p>${escapeHtml(step.text)}</p>
      </article>`).join('\n');
  return `  <main id="content" class="marketing-content approach-page">
    <header class="page-intro">
      <p class="page-label">Approach</p>
      <h1>What would explain the gap?</h1>
      <p class="page-lead">Imagine a simulation says a metal is stiffer than a lab test suggests. Before changing the model, we’d ask a simpler question. Did the simulation use the same temperature as the lab?</p>
      <figure class="page-figure concept"><img src="/media/reference.svg" width="360" height="172" alt="Corresponding sites in two offset lattices."><figcaption>Conceptual illustration of a comparison between two lattices.</figcaption></figure>
    </header>
    <section class="programme-list" aria-labelledby="operating-loop">
      <h2 id="operating-loop">How we investigate an error</h2>
${stepsHtml}
    </section>
    <section class="page-callout" aria-labelledby="ai-assisted-work">
      <p class="page-label">How we carry out the work</p>
      <h2 id="ai-assisted-work">AI-operated research, directed by a founder.</h2>
      <p>We organize questions, data and test results so AI agents can work with them directly. Agents help investigate questions, write code and run calculations. Some steps still need human judgment.</p>
      <p>${escapeHtml(approach.humanResponsibility)}</p>
      <p><a href="${escapeHtml(approach.sourceHref)}">Research-system documentation (first-party) →</a> · <a href="${AI_ACCOUNT}">AI assistance and data handling →</a></p>
    </section>
    <section class="page-callout" aria-labelledby="operating-belief">
      <h2 id="operating-belief">Our operating belief</h2>
      <p>${escapeHtml(approach.belief)}</p>
      <p class="scope-note">${escapeHtml(approach.limitation)}</p>
    </section>
    <p class="page-callout"><a href="/research/">Explore the research →</a> · <a href="/contact/#research">Discuss a research question →</a></p>
  </main>`;
}

export function renderResearchMain(company) {
  const programmeSource = company.resultProvenance?.href || `${RESEARCH_REPO}/blob/main/README.md`;
  const round4 = evidenceRow(company, 'round-4-barriers');
  return `  <main id="content" class="marketing-content research-page">
    <header class="page-intro">
      <p class="page-label">Research</p>
      <h1>Errors in atomic simulations.</h1>
      <div>
        <p class="page-lead">Picture an atom deep inside a copper crystal. It has neighbors on every side. Cut the crystal and some atoms lose neighbors. How much energy does creating that surface take?</p>
        <p>We simulate how atoms interact to estimate the energy per unit area, called <strong>surface energy</strong>. Four models <a href="/articles/the-order-is-right-the-size-is-wrong/">ranked metals in nearly the same order</a> as published reference values, yet individual estimates could differ by tens of percent.</p>
        <p>We call the gap between a prediction and its reference an <strong>error</strong>. That reference can be a measurement or another calculation. Both have limits.</p>
        <a href="#fcc-110-blind">Can one error help predict another? →</a>
      </div>
      <figure class="page-figure">
        <a href="/articles/a-smooth-environment-resolved-error-field/"><img src="/articles/a-smooth-environment-resolved-error-field/fig1.png" alt="Signed-error heatmaps for four foundation models, with a lower chart comparing median bulk- and defect-property errors." width="2100" height="1620" loading="eager" decoding="async"></a>
        <figcaption>Figure 1. Colors show where estimates fall above or below published values. The full study covers 21 materials, four models, up to nine properties and 228 published reference values. Not peer-reviewed. <a href="/articles/a-smooth-environment-resolved-error-field/">Study and scope →</a></figcaption>
      </figure>
    </header>
    <section class="programme-list" aria-labelledby="programme">
      <h2 id="programme">Where could the difference come from?</h2>
      <article class="programme-item">
        <h3>Are we comparing like with like?</h3>
        <p>Stiffness can change with temperature. Compare a calculation at absolute zero with a room-temperature measurement and that change can look like a model error.</p>
        <p><a href="/results/#reference-tests">Benchmark and reference studies →</a></p>
      </article>
      <article class="programme-item">
        <h3>Do the neighbors matter?</h3>
        <p>A model can do well inside a crystal and struggle at its surface. We test whether errors change with the number of nearby atoms.</p>
        <p><a href="/results/#error-patterns">Patterns and exceptions →</a></p>
      </article>
      <article class="programme-item">
        <h3 id="execution">What can rounding hide?</h3>
        <p>Round 10.04 and 10.03 to one decimal place. Both become 10.0. Subtract them now and the difference disappears. We study this loss of precision in energy calculations.</p>
        <p><a href="${escapeHtml(programmeSource)}">Read the research programme →</a></p>
      </article>
    </section>
    <section class="programme-list" aria-labelledby="selected-studies">
      <h2 id="selected-studies">Selected studies and their limits</h2>
${evidenceExample(company, 'fcc-110-blind', 'Can we predict the error on another face?',
    'The metals share an atomic arrangement called face-centered cubic (fcc). The models (MLIPs) learn how atoms interact from data. We subtracted reference calculations from three predictions. Two differences were surface energy errors on faces (100) and (111). The third was the error in the energy needed to remove one atom.',
    'For each metal and model, we fitted a pattern based on neighbor counts, leaving face (110) out. Here r measures how closely predicted errors track the differences we found. Shuffling the metals preserves differences between models, so even shuffled errors correlate. The reference calculations (DFT-PBE) are themselves estimates. Agreement alone cannot tell us what a lab would measure.')}
${evidenceExample(company, 'small-cell-elastic', 'Does simulating more atoms help?', 'Crystals repeat a small block of atoms. On 16 elemental cubic metals, a larger block barely changed average stiffness errors. A separate correction made them worse.')}
${evidenceExample(company, 'ambiguity-triage-547', 'Which cases deserve a closer look?', 'With a fixed budget for extra calculations, could a model pick cases to check better than simple rules or chance? All three methods missed our preset standard.')}
      <article class="programme-item">
        <p class="page-label">Failed / Abstained</p>
        <h3>What happened beyond metal surfaces?</h3>
        <p>Round 4, July 2026. Three failed, one abstained. Predictions for lithium ion motion and corrections for crystal size, stiffness and binding on catalysts missed preset targets. Available models lacked the spin physics needed to test magnetism.</p>
        <p><a href="${escapeHtml(round4.href)}">Read the campaign record →</a> · <a href="/results/#campaign-gates">Every campaign outcome →</a></p>
      </article>
    </section>
    <aside class="page-callout">
      <p>No Lupine paper has been peer-reviewed or accepted yet. No correction we have tested is ready to deploy as a general fix. New multi-head, multi-fidelity and confidence-head models remain untested by Lupine.</p>
      <p><a href="/results/">Every result, failure and limitation →</a> · <a href="/corrections/">Corrections →</a> · <a href="/articles/">Articles and methods →</a></p>
    </aside>
    <p class="page-callout"><a href="/approach/">How we carry out the research →</a> · <a href="/contact/#research">Discuss a research question →</a></p>
  </main>`;
}

export function renderSoftwareMain(company) {
  return `  <main id="content" class="marketing-content software-page">
    <header class="page-intro">
      <p class="page-label">Software</p>
      <h1>Inside an atomic simulation.</h1>
      <p class="page-lead">Follow the motion of atoms, compare estimates of a metal’s stiffness or monitor a simulation as it runs. Our open research software supports each task.</p>
      <figure class="page-figure concept"><img src="/media/trajectories.svg" width="360" height="172" alt="Illustrated paths with individual positions marked."><figcaption>Conceptual illustration of trajectories.</figcaption></figure>
    </header>
    <section class="software-tools" aria-labelledby="tool-roles">
      <h2 id="tool-roles">What each tool does</h2>
      <article class="tool-card">
        <p class="page-label">Desktop / WebAssembly workbench</p>
        <h3>Follow the atoms</h3>
        <p>A trajectory records where atoms are at each step of a simulation. In Lupine Desktop and the WebAssembly workbench, you can inspect a trajectory, take cross-sections through a crystal, view defects and measure local structure. Raw atomic coordinates stay in the local workflow.</p>
      </article>
      <article class="tool-card">
        <p class="page-label">Error geometry workbench</p>
        <h3>Compare stiffness estimates</h3>
        <p>How does the gap change when you compare a prediction with different reference values? Switch among four reference tiers in the workbench. One uses room-temperature ultrasound measurements. The others use calculations at absolute zero (0 K) with GPAW PAW-PBE, GPAW PAW-r²SCAN and Elk all-electron methods. Inspect elastic tensors and mechanical-stability comparisons.</p>
        <p class="scope-note">An implemented comparison view does not establish model accuracy across those materials or certify a physical property.</p>
      </article>
      <article class="tool-card">
        <p class="page-label">lupinectl / Command line</p>
        <h3>Supervise simulation runs</h3>
        <p>Check whether atoms get too close during a run. The i-PI proxy sits between the code that moves the atoms and the engines that calculate forces. It checks configured minimum-separation and CALM diagnostics before returning a step, and can route to another engine. Process-group supervision supports MPI/SLURM launches.</p>
        <p class="scope-note">These CLI functions are distinct from the workbench's trajectory and reference views.</p>
      </article>
    </section>
    <aside class="page-callout" aria-labelledby="integration-scope">
      <h2 id="integration-scope">Integration scope</h2>
      <p>The i-PI proxy routing is CI-tested with stock LAMMPS <code>fix ipi</code>. CP2K, Quantum ESPRESSO and VASP/ASE downstream snippets are documented but not yet CI-tested.</p>
      <p class="scope-note">The software release is not evidence of a deployable general correction or independently validated physical reliability. Release notes include distribution and setup limitations.</p>
    </aside>
    <section class="page-callout" aria-labelledby="inspect-release">
      <h2 id="inspect-release">Inspect the release and the code</h2>
      <p><a href="${RELEASE_NOTE}">Read the v1.0 release and setup notes →</a></p>
      <p><a href="https://github.com/alexwelcing/lupine-rhizo/tree/main/desktop">Desktop source →</a> · <a href="${RESEARCH_REPO}">Active research repository →</a></p>
      <p class="scope-note">Project-owned code is MIT; first-party prose, figures and structured data are CC BY 4.0. Third-party dependencies, datasets, potentials and sources retain their upstream licenses. <a href="https://github.com/alexwelcing/lupine-rhizo/blob/main/NOTICE.md">Licensing notice →</a></p>
      <p><a href="/contact/#simulation">Discuss a simulation workflow →</a></p>
    </section>
  </main>`;
}

export function renderContactMain(company) {
  return `  <main id="content" class="marketing-content contact-page">
    <header class="page-intro">
      <p class="page-label">Contact</p>
      <h1>What surprised you?</h1>
      <p class="page-lead">Start with a question about a result you saw here or a simulation of your own. Tell us what you expected and what caught your attention.</p>
    </header>
    <section class="contact-options" aria-label="Conversation topics">
      <article class="contact-option" id="research">
        <h2>Research questions</h2>
        <p>Which material or property are you curious about? If you have two numbers that disagree, tell us where each came from. A link to a public example helps.</p>
        <p>${emailLink(company, 'Research conversation — Lupine Science', 'Discuss a research question →')}</p>
      </article>
      <article class="contact-option" id="simulation">
        <h2>Simulation workflows</h2>
        <p>Tell us what software you use and what you want to inspect. We can discuss what the released tools cover. Keep private atomic coordinates local.</p>
        <p>${emailLink(company, 'Simulation workflow — Lupine Science', 'Discuss a simulation workflow →')}</p>
      </article>
      <article class="contact-option" id="ai-operations">
        <h2>AI-operated research</h2>
        <p>We also welcome discussion of how AI agents can work with research questions, computational tasks and evidence records. Our operating approach is an active thesis, with human direction and responsibility.</p>
        <p>${emailLink(company, 'AI research systems — Lupine Science', 'Discuss AI research systems →')}</p>
      </article>
    </section>
    <section class="page-callout" id="contact-details" aria-labelledby="founder-contact">
      <h2 id="founder-contact">${escapeHtml(company.founder.name)}</h2>
      <p>${escapeHtml(company.founder.role)}, ${escapeHtml(company.name)}</p>
      <p>Email: ${emailLink(company, 'Question — Lupine Science')}</p>
      ${company.phone ? `<p>Phone: <a href="tel:${escapeHtml(company.phone.e164)}">${escapeHtml(company.phone.display)}</a></p>` : ''}
      <p class="scope-note">A conversation is an invitation to explore a question, not an automatic assessment, promised result or contracted service.</p>
    </section>
  </main>`;
}

// No inferred publication/update dates: these pages describe remit and current
// role boundaries. Scientific source dates remain attached to their records.
export function marketingPageDefinitions(company) {
  return [
    ['approach', 'Approach', 'How Lupine Science compares simulations with experiments and other calculations, tests explanations for errors and records failures.', renderApproachMain],
    ['research', 'Research', 'Why can a simulation rank metals well and still miss the numbers? Explore Lupine’s studies of errors in atomic simulations, including failed tests.', renderResearchMain],
    ['software', 'Software', 'Follow atoms, compare stiffness estimates and monitor simulations. See what Lupine Desktop, the WebAssembly workbench and lupinectl each do and what we tested.', renderSoftwareMain],
    ['contact', 'Contact', 'Ask Alex Welcing about a Lupine Science result, a simulation of your own or how we use AI in research. Public email and phone details.', renderContactMain],
  ].map(([dir, label, description, render]) => ({
    dir,
    title: `${label} — ${company.name}`,
    description,
    url: `${SITE}/${dir}/`,
    jsonld: {
      '@context': 'https://schema.org',
      '@type': dir === 'contact' ? 'ContactPage' : 'WebPage',
      '@id': `${SITE}/${dir}/#page`,
      url: `${SITE}/${dir}/`,
      name: `${label} — ${company.name}`,
      description,
      isPartOf: { '@id': `${SITE}/#site` },
      publisher: { '@id': `${SITE}/#org` },
    },
    main: render(company),
    current: `/${dir}/`,
  }));
}
