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

function evidenceExample(company, id, context = '') {
  const row = evidenceRow(company, id);
  const statusClass = row.status.toLowerCase().replace(/[^a-z]+/g, '-');
  return `      <article class="programme-item">
        <p class="page-label"><span class="result result-${statusClass}">${escapeHtml(row.status)}</span></p>
        <h3>${escapeHtml(row.what)}</h3>${context ? `\n        <p class="scope-note">${escapeHtml(context)}</p>` : ''}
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
    { title: 'Define the comparison', text: 'State the observable, material environment and physical reference. Electronic-structure methods and experimental conditions are part of the comparison.' },
    { title: 'Examine possible sources of error', text: 'Study reference differences, the model’s tested regime and numerical execution as distinct explanations for a discrepancy.' },
    { title: 'Test what transfers', text: 'Set hypotheses, held-out comparisons and pass/fail gates before testing. A result on one model, property or material class keeps that scope.' },
    { title: 'Keep the result and its limits', text: 'Publish the data, code and verdict, including failures and abstentions. Label post-measurement amendments and keep the original outcome on the record.' },
  ];
  const stepsHtml = steps.map((step) => `      <article class="programme-item">
        <h3>${escapeHtml(step.title)}</h3>
        <p>${escapeHtml(step.text)}</p>
      </article>`).join('\n');
  return `  <main id="content" class="marketing-content approach-page">
    <header class="page-intro">
      <p class="page-label">Approach</p>
      <h1>From a discrepancy to a research question.</h1>
      <p class="page-lead">We start with a mismatch between an atomistic calculation and a stated reference. We ask which part of the difference comes from the choice of reference, which from the model and which from the computation.</p>
      <figure class="page-figure concept"><img src="/media/reference.svg" width="360" height="172" alt="Corresponding sites in two offset lattices."><figcaption>Conceptual illustration of a comparison between two lattices.</figcaption></figure>
    </header>
    <section class="programme-list" aria-labelledby="operating-loop">
      <h2 id="operating-loop">Make the scientific comparison explicit</h2>
${stepsHtml}
    </section>
    <section class="page-callout" aria-labelledby="ai-assisted-work">
      <p class="page-label">How we carry out the work</p>
      <h2 id="ai-assisted-work">AI-operated research, directed by a founder.</h2>
      <p>We structure research data, tools and evaluation records so AI agents can carry out research, coding and computational tasks. This supports the scientific programme; it is not a claim that every research step runs automatically.</p>
      <p>${escapeHtml(approach.humanResponsibility)}</p>
      <p><a href="${escapeHtml(approach.sourceHref)}">Research-system documentation (first-party) →</a> · <a href="${AI_ACCOUNT}">AI assistance and data handling →</a></p>
    </section>
    <section class="page-callout" aria-labelledby="operating-belief">
      <h2 id="operating-belief">Our operating belief</h2>
      <p>${escapeHtml(approach.belief)}</p>
      <p class="scope-note">${escapeHtml(approach.limitation)}</p>
    </section>
    <p class="page-callout"><a href="/research/">Explore the research programme →</a> · <a href="/contact/#research">Discuss an atomistic research question →</a></p>
  </main>`;
}

export function renderResearchMain(company) {
  const programmeSource = company.resultProvenance?.href || `${RESEARCH_REPO}/blob/main/README.md`;
  const round4 = evidenceRow(company, 'round-4-barriers');
  return `  <main id="content" class="marketing-content research-page">
    <header class="page-intro">
      <p class="page-label">Research</p>
      <h1>Errors in atomic simulations.</h1>
      <p class="page-lead">We study discrepancies between atomistic calculations and physical references: where errors come from, how they change across environments, and which patterns transfer. Our outputs are scoped computational studies and open research software.</p>
      <figure class="page-figure">
        <a href="/articles/a-smooth-environment-resolved-error-field/"><img src="/articles/a-smooth-environment-resolved-error-field/fig1.png" alt="Signed-error heatmaps for four foundation models, with a lower chart comparing median bulk- and defect-property errors." width="2100" height="1620" loading="eager" decoding="async"></a>
        <figcaption>Figure 1 from the published error-field study: 21 materials, four foundation models, up to nine properties and 228 published reference values. Not peer-reviewed. <a href="/articles/a-smooth-environment-resolved-error-field/">Study and scope →</a></figcaption>
      </figure>
    </header>
    <section class="programme-list" aria-labelledby="programme">
      <h2 id="programme">Three connected research questions</h2>
      <p class="scope-note">Current programme · Direction, not a claim that these questions are solved.</p>
      <article class="programme-item">
        <h3>What does the physical reference change?</h3>
        <p>Electronic-structure methods and experimental temperatures can change the target of a comparison. We study what reference choices mean for reported model errors, including paired elastic baselines.</p>
        <p><a href="/results/#reference-tests">Benchmark and reference studies →</a></p>
      </article>
      <article class="programme-item">
        <h3>Which error patterns transfer?</h3>
        <p>We compare behavior across observables, models and material environments. A pattern on elemental-metal surfaces does not establish a general correction for alloys, migration barriers or electronic-state ambiguity.</p>
        <p><a href="/results/#error-patterns">Model-behavior studies →</a></p>
      </article>
      <article class="programme-item">
        <h3 id="execution">What comes from the numerical execution?</h3>
        <p>Floating-point arithmetic and GPU indexing can affect a calculation before a model's physics is assessed. Our research examines those execution mechanisms alongside model and reference differences.</p>
        <p><a href="${escapeHtml(programmeSource)}">Read the research programme →</a></p>
      </article>
    </section>
    <section class="programme-list" aria-labelledby="selected-studies">
      <h2 id="selected-studies">Selected studies and their limits</h2>
${evidenceExample(company, 'fcc-110-blind')}
${evidenceExample(company, 'small-cell-elastic', 'Elastic-reference study: a panel of 16 elemental cubic metals.')}
${evidenceExample(company, 'ambiguity-triage-547')}
      <article class="programme-item">
        <p class="page-label">Failed / Abstained</p>
        <h3>Round 4: no gate passed</h3>
        <p>In July 2026, migration barriers, lattice and elastic correction, and catalyst correction failed their preregistered campaigns. Magnetism abstained because available models lacked the spin physics required: three failed, one abstained.</p>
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
      <p class="page-lead">Use our open research software to inspect a trajectory, compare elastic properties or supervise a running simulation.</p>
      <figure class="page-figure concept"><img src="/media/trajectories.svg" width="360" height="172" alt="Illustrated paths with individual positions marked."><figcaption>Conceptual illustration of trajectories.</figcaption></figure>
    </header>
    <section class="software-tools" aria-labelledby="tool-roles">
      <h2 id="tool-roles">What each tool does</h2>
      <article class="tool-card">
        <p class="page-label">Desktop / WebAssembly workbench</p>
        <h3>Inspect trajectories</h3>
        <p>Lupine Desktop and the WebAssembly workbench provide trajectory inspection, crystallographic cross-sections, defect views and local structural measurements. Raw atomic coordinates stay in the local workflow.</p>
      </article>
      <article class="tool-card">
        <p class="page-label">Error geometry workbench</p>
        <h3>Compare elastic reference baselines</h3>
        <p>Switch among four reference tiers: room-temperature ultrasonic experiment, 0 K GPAW PAW-PBE, 0 K GPAW PAW-r²SCAN and 0 K Elk all-electron calculations. Inspect elastic tensors and mechanical-stability comparisons in the workbench.</p>
        <p class="scope-note">An implemented comparison view does not establish model accuracy across those materials or certify a physical property.</p>
      </article>
      <article class="tool-card">
        <p class="page-label">lupinectl / Command line</p>
        <h3>Supervise simulation runs</h3>
        <p>The i-PI proxy sits between an integrator and force engines. It checks configured minimum-separation and CALM diagnostics before returning a step, and can route to another engine. Process-group supervision supports MPI/SLURM launches.</p>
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
      <h1>Start a technical conversation.</h1>
      <p class="page-lead">We welcome questions about discrepancies in atomistic calculations, model behavior and simulation workflows. Tell us the scientific question, observable or model and a relevant public reference. Keep private coordinates local.</p>
    </header>
    <section class="contact-options" aria-label="Conversation topics">
      <article class="contact-option" id="research">
        <h2>Atomistic research questions</h2>
        <p>Describe the calculation, observable or model you are studying and where it differs from a stated reference. We can discuss the question and the scope of a useful comparison.</p>
        <p>${emailLink(company, 'Research conversation — Lupine Science', 'Discuss a research question →')}</p>
      </article>
      <article class="contact-option" id="simulation">
        <h2>Simulation workflows</h2>
        <p>Describe your simulator, model, observable and the behavior you want to inspect. We can discuss the released tools and their documented scope. Keep private atomic coordinates local; start with a description or public example.</p>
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
    ['approach', 'Approach', 'How Lupine Science studies discrepancies in atomistic calculations: stated references, model scope, numerical execution and comparative tests, with AI-assisted research work.', renderApproachMain],
    ['research', 'Research', 'Research into errors in atomic simulations: physical references, model behavior and transfer, numerical execution, and selected scoped findings and failures.', renderResearchMain],
    ['software', 'Software', 'The distinct roles and limits of Lupine Desktop, the WebAssembly workbench, Error geometry reference comparisons and lupinectl simulation supervision.', renderSoftwareMain],
    ['contact', 'Contact', 'Contact Alex Welcing about an atomistic research question, a simulation workflow or AI-operated research. Public email and phone details.', renderContactMain],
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
