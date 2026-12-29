import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { JSDOM } from 'jsdom';

const read = path => readFileSync(new URL('../public/' + path, import.meta.url), 'utf8');
const page = path => new JSDOM(read(path + '/index.html')).window.document;
const snapshot = 'https://github.com/alexwelcing/lupine/blob/c83d2da0e648ea3c4e5177b99895e85475f5dc69/lupine-start/src/routes/';

test('the two links in the May 5 report preserve distinct dated records and current correction context', () => {
  const log = page('corrections');
  for (const [route, other, lines, date] of [
    ['process', 'evolution', 'L83-L123', '2026-05-02'],
    ['evolution', 'process', 'L156-L173', '2026-05-05'],
  ]) {
    const doc = page(route);
    const article = doc.querySelector('main article');
    const url = 'https://lupine.science/' + route + '/';
    assert.equal(doc.querySelector('[rel="canonical"]').href, url);
    assert.equal(doc.querySelector('meta[name="robots"]').content, 'noindex,follow');
    assert.match(article.querySelector('.article-kicker').textContent, /Archive summary/);
    assert.equal(article.querySelector('time').dateTime, date);
    const notice = article.querySelector('[role="note"]');
    assert.match(notice.textContent, /retired.*universal/);
    const correction = notice.querySelector('a').getAttribute('href');
    assert.equal(correction, '/corrections/#tms-abstract');
    const entry = log.getElementById(correction.split('#')[1]).nextElementSibling;
    assert.equal(notice.querySelector('time').dateTime, entry.querySelector('time').dateTime);
    assert.deepEqual([...article.querySelectorAll('li a')].map(a => a.getAttribute('href')), [
      snapshot + route + '.tsx#' + lines,
      'https://library.lupine.science/#/read/research-evolution',
      '/' + other + '/',
    ]);
    for (const file of ['feed.xml', 'sitemap.xml', 'articles/index.html']) {
      assert.ok(!read(file).includes(url), 'historical route listed as a new publication in ' + file);
    }
  }
  const rounds = page('process').querySelectorAll('main dd');
  assert.equal(rounds.length, 3);
  assert.match(rounds[2].textContent, /marked the question open/);
  assert.match(page('evolution').querySelector('main dl').textContent, /MEAM.+Tersoff/);
});
