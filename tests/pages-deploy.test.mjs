import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const workflow = readFileSync(new URL('../.github/workflows/ci.yml', import.meta.url), 'utf8');
const deploy = workflow.split('\n  deploy:\n')[1].split(/\n  \S/)[0];
const upload = deploy.split('        id: deploy\n')[1].split('\n      - name:')[0];

// Evaluate only the equality clauses used in this job, with GitHub's
// case-insensitive string comparisons. Do not execute workflow expressions.
function eligible(event) {
  const condition = deploy.match(/^    if: >-\n((?:      [^\n]+\n)+)/m)[1].trim().replace(/\s+/g, ' ');
  const value = key => key.startsWith("'") ? key.slice(1, -1) : event[key] ?? '';
  const groups = condition.split(' || ').map(group => {
    assert.match(group, /^\([^()]+\)$/);
    return group.slice(1, -1).split(' && ').map(clause => {
      const match = clause.match(/^(github\.[\w.]+) (==|!=) (github\.[\w.]+|'[^']*')$/);
      assert.ok(match, clause);
      const [, left, op, right] = match;
      return (value(left).toLowerCase() === value(right).toLowerCase()) === (op === '==');
    }).every(Boolean);
  });
  return groups.some(Boolean);
}

test('only main pushes and eligible non-main PR heads reach Pages', () => {
  const pr = {
    'github.event_name': 'pull_request', 'github.ref': 'refs/pull/7/merge',
    'github.repository': 'owner/site', 'github.head_ref': 'fix/elastic-direction-replay',
    'github.event.pull_request.head.repo.full_name': 'owner/site',
    'github.event.pull_request.user.type': 'User'
  };
  for (const [name, event, expected] of [
    ['main', { 'github.event_name': 'push', 'github.ref': 'refs/heads/main' }, true],
    ['branch', { 'github.event_name': 'push', 'github.ref': 'refs/heads/other' }, false],
    ['tag', { 'github.event_name': 'push', 'github.ref': 'refs/tags/main' }, false],
    ['correction', pr, true],
    ['draft', { ...pr, 'github.event.pull_request.draft': true }, true],
    ['main into another branch', { ...pr, 'github.head_ref': 'main', 'github.base_ref': 'other' }, false],
    ['case variant', { ...pr, 'github.head_ref': 'Main' }, false],
    ['empty', { ...pr, 'github.head_ref': '' }, false],
    ['missing', { ...pr, 'github.head_ref': undefined }, false],
    ['fork', { ...pr, 'github.event.pull_request.head.repo.full_name': 'fork/site' }, false],
    ['bot', { ...pr, 'github.event.pull_request.user.type': 'Bot' }, false],
    ['different event', { ...pr, 'github.event_name': 'pull_request_target' }, false]
  ]) assert.equal(eligible(event), expected, name);
  assert.equal(upload.match(/^ +BRANCH: (.+)$/m)[1],
    "${{ github.event_name == 'push' && 'main' || github.head_ref }}");
  assert.equal(upload.match(/^ +SHA: (.+)$/m)[1],
    "${{ github.event.pull_request.head.sha || github.sha }}");
});

test('deploy still requires all six checks and only a main push may purge', () => {
  assert.match(deploy, /^    needs: \[build, lint, types, unit, visual, smoke\]$/m);
  assert.doesNotMatch(deploy, /continue-on-error:|actions\/checkout/);
  assert.match(deploy, /Purge lupine\.science cache\n        if: github\.event_name == 'push'\n/);
  const steps = workflow.split(/\n      - (?:name: |uses: )/);
  assert.deepEqual(steps.filter(s => s.includes('secrets.')).map(s => s.split('\n')[0]),
    ['Deploy to Cloudflare Pages', 'Purge lupine.science cache']);
});

// No package runner, network, inherited secrets or GitHub output files.
// Exercise the actual pipeline with an inert producer and local log helpers.
function simulate(t, branch, status, message) {
  const dir = mkdtempSync(join(tmpdir(), 'pages-test-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const command = 'npx --yes wrangler@latest pages deploy public';
  const script = upload.split('        run: |\n')[1].replace(/^          /gm, '').replace(command, 'inert_upload');
  assert.match(script, /^inert_upload /m);
  assert.doesNotMatch(script, /\b(npx|wrangler@|curl)\b/);
  const stub = `
    mktemp() { echo upload.log; }
    tee() { command -p tee "$@"; }
    grep() { command -p grep "$@"; }
    tail() { command -p tail "$@"; }
    inert_upload() {
      printf '%s\\n' "$@" > args
      echo "$MESSAGE"
      return "$STATUS"
    }
  `;
  // An explicit bash step uses -eo pipefail on Actions. The default lacks pipefail.
  const flags = /^        shell: bash$/m.test(upload) ? ['-eo', 'pipefail'] : ['-e'];
  const result = spawnSync('/bin/bash', ['--noprofile', '--norc', ...flags, '-c', stub + script], {
    cwd: dir, encoding: 'utf8', timeout: 5000,
    env: {
      PATH: '', BRANCH: branch, CF_PAGES_PROJECT: 'example', SHA: 'a'.repeat(40),
      GITHUB_OUTPUT: 'output', GITHUB_STEP_SUMMARY: 'summary', STATUS: String(status), MESSAGE: message
    }
  });
  assert.ifError(result.error);
  const read = file => existsSync(join(dir, file)) ? readFileSync(join(dir, file), 'utf8') : '';
  assert.deepEqual(read('args').trim().split('\n'), ['--project-name', 'example', '--branch', branch,
    '--commit-hash', 'a'.repeat(40), '--commit-dirty=true']);
  return { status: result.status, stdout: result.stdout, output: read('output'), summary: read('summary') };
}

const url = 'https://abc123.example.pages.dev';

test('an upload publishes its URL only on success, for either target', t => {
  for (const branch of ['main', 'fix/elastic-direction-replay']) {
    const ok = simulate(t, branch, 0, url);
    assert.equal(ok.status, 0);
    assert.equal(ok.output, 'url=' + url + '\n');
    assert.equal(ok.summary, '### Deployed: ' + url + '\n');
    const failed = simulate(t, branch, 23, url);
    assert.equal(failed.status, 23);
    assert.equal(failed.output + failed.summary, '');
  }
});

test('a successful CLI exit without a Pages URL fails with a diagnostic', t => {
  const failed = simulate(t, 'main', 0, 'No deployment URL');
  assert.equal(failed.status, 1);
  assert.match(failed.stdout, /::error::no Pages URL/);
  assert.equal(failed.output + failed.summary, '');
});
