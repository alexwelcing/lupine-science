// The May 5 Library article cites both original, pre-migration routes.
// Keep them separate. The operating report records Round 3 as open, while
// the later account revisited it. Neither is a current research verdict.
const sources = 'https://github.com/alexwelcing/lupine/blob/c83d2da0e648ea3c4e5177b99895e85475f5dc69/lupine-start/src/routes';
const library = 'https://library.lupine.science/#/read/research-evolution';

// Keep the archive links usable on narrow screens without changing the article template.
const pageStyles = `
    body { overflow-wrap: anywhere; }
    .site-header, .site-nav, .mark { flex-wrap: wrap; min-width: 0; }
    .mark .tld { white-space: normal; }
    .site-nav { gap: 0 1em; }
    .site-nav a, .article li a { display: inline-flex; align-items: center; min-height: 44px; }
    .article .article-kicker { font-size: .78rem; letter-spacing: .08em; }
    .article .callout strong { font-size: .75rem; letter-spacing: .05em; }
    @media (max-width: 420px) {
      .site-nav { display: grid; grid-template-columns: repeat(3, 1fr); width: 100%; }
    }`;

const reports = [
  {
    route: 'process',
    title: 'The first three rounds',
    period: '<time datetime="2026-05-02">May 2</time>–<time datetime="2026-05-03">3, 2026</time>',
    description: 'An archive summary of the first three Lupine research rounds on May 2–3, 2026. Two proposals failed and two questions stayed open.',
    lead: 'How did we decide when to stop investigating a claim? The first operating report followed each proposal from a test to a decision. When the evidence fell short, the question stayed open.',
    timeline: `<div><dt>Round 1 · May 2</dt><dd>We rejected two proposals. One predicted the same dominant direction of error across potential families. The other proposed that the number of effective error directions scaled with the many-body rank of a potential.</dd></div>
        <div><dt>Round 2 · May 3</dt><dd>We asked whether the method would help develop machine-learned potentials. The search returned mostly tangential literature. The question stayed open.</dd></div>
        <div><dt>Round 3 · May 3</dt><dd>We narrowed the search to diagnostics for MACE-MP, CHGNet and Orb. The operating report still marked the question open, even after the search stopped turning up new leads.</dd></div>`,
    lines: 'L83-L123',
    companion: '<a href="/evolution/">Continue to the May 5 evolution report</a>',
  },
  {
    route: 'evolution',
    title: 'The loop that caught itself',
    period: '<time datetime="2026-05-05">May 5, 2026</time>',
    description: 'An archive summary of the May 5, 2026 Lupine evolution report on sample size and errors in atomic simulations, with the later correction.',
    lead: 'Did the physics explain the pattern, or did we have more examples for some comparisons than others? The May 5 report describes two checks that changed how we read the early results.',
    timeline: `<div><dt>May 4 · Metals</dt><dd>We asked whether the filling of the electron d band explained why error directions lined up for some metals. The full sample showed little association. The number of available comparisons varied by metal.</dd></div>
        <div><dt>May 5 · Potentials</dt><dd>Errors in the MEAM family seemed to span more directions than those in the Tersoff family. When we drew samples of seven MEAM potentials to match the Tersoff sample size, the difference became harder to distinguish.</dd></div>`,
    lines: 'L156-L173',
    companion: '<a href="/process/">Return to the operating report for rounds 1–3</a>',
  },
];

export function historicalReports(site) {
  return reports.map(({ route, title, period, description, lead, timeline, lines, companion }) => {
    const url = `${site}/${route}/`;
    return {
      route,
      head: {
        title: `${title} — Lupine Science archive`, description, url, robots: 'noindex,follow',
        jsonld: { '@context': 'https://schema.org', '@type': 'WebPage', url, name: title, description },
      },
      current: null,
      pageStyles,
      main: `  <main id="content" class="article-shell about">
    <article class="article">
      <p class="article-kicker">Archive summary · ${period}</p>
      <h1>${title}</h1>
      <p class="lead">${lead}</p>
      <aside class="callout warning" role="note" aria-label="Later correction">
        <strong>Correction · <time datetime="2026-11-11">Nov 11, 2026</time></strong>
        We retired the claim that a universal “hyper-ribbon” predicts how errors transfer between models. <a href="/corrections/#tms-abstract">Read why the claim failed</a>.
      </aside>
      <h2>What the report recorded</h2>
      <dl class="about-facts">
        ${timeline}
      </dl>
      <h2>Historical sources</h2>
      <p>We condensed the original Lupine Science page for this archive. The links preserve the wording and judgments of the time.</p>
      <ul>
        <li><a href="${sources}/${route}.tsx#${lines}">Original ${route === 'process' ? 'operating' : 'evolution'} report source · May 29 snapshot</a></li>
        <li><a href="${library}">Full May 5 report in the Lupine Library</a></li>
        <li>${companion}</li>
      </ul>
    </article>
  </main>`,
    };
  });
}
