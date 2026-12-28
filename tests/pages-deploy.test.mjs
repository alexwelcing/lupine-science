import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const workflow = readFileSync(new URL('../.github/workflows/ci.yml', import.meta.url), 'utf8');
const deploy = workflow.split('\n  deploy:\n')[1].split(/\n  \S/)[0];
const upload = deploy.split('        id: deploy\n')[1].split('\n      - name:')[0];

test('only a main push may deploy main, even when main is the head of a same-repo PR', () => {
  // Check the complete condition so an extra OR cannot silently bypass a guard.
  const condition = deploy.match(/^    if: >-\n((?:      [^\n]+\n)+)/m)[1].trim().replace(/\s+/g, ' ');
  assert.equal(condition, [
    "(github.event_name == 'push' && github.ref == 'refs/heads/main') ||",
    "(github.event_name == 'pull_request' &&",
    "github.head_ref != '' && github.head_ref != 'main' &&",
    "github.event.pull_request.head.repo.full_name == github.repository &&",
    "github.event.pull_request.user.type != 'Bot')"
  ].join(' '));
  assert.equal(deploy.match(/^ +BRANCH: (.+)$/m)[1],
    "${{ github.event_name == 'push' && 'main' || github.head_ref }}");
  assert.match(deploy, /--branch "\$BRANCH"/);
});

test('deploy needs all checks and only a successful main upload can trigger a purge', () => {
  assert.match(deploy, /^    needs: \[build, lint, typecheck, unit-tests, publication-visual-checks, publication-smoke-checks\]$/m);
  assert.doesNotMatch(deploy, /continue-on-error:/);
  const purge = deploy.split('      - name: Purge lupine.science cache\n')[1];
  assert.equal(purge.split('\n')[0].trim(), "if: github.event_name == 'push'");
  assert.match(purge, /URL: \$\{\{ github.event_name == 'push' && 'https:\/\/lupine\.science' \|\| steps\.deploy\.outputs\.url \}\}/);
  // Secrets belong only to the two specific steps, never the checks or the artifact.
  const steps = workflow.split(/\n      - (?:name: |uses: )/);
  assert.deepEqual(steps.filter(s => s.includes('secrets.')).map(s => s.split('\n')[0]),
    ['Deploy to Cloudflare Pages', 'Purge lupine.science cache']);
});

// Run the actual upload pipeline in a fresh directory, without inheriting any
// environment or invoking a package runner. Only log-processing tools are needed.
function simulate(t, branch, status, message) {
  const dir = mkdtempSync(join(tmpdir(), 'pages-test-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const script = upload.split('        run: |\n')[1].replace(/^          /gm, '');
  const command = 'npx --yes wrangler@latest pages deploy public';
  assert.ok(script.includes(command));
  const stub = `
    PATH=''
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
  const result = spawnSync('bash', ['--noprofile', '--norc', '-eo', 'pipefail', '-c',
    stub + script.replace(command, 'inert_upload')], {
    cwd: dir, encoding: 'utf8', timeout: 5000,
    env: {
      BRANCH: branch, CF_PAGES_PROJECT: 'example', SHA: 'a'.repeat(40),
      GITHUB_OUTPUT: 'output', GITHUB_STEP_SUMMARY: 'summary', STATUS: String(status), MESSAGE: message
    }
  });
  assert.ifError(result.error);
  const args = readFileSync(join(dir, 'args'), 'utf8').trim().split('\n');
  assert.deepEqual(args, ['--project-name', 'example', '--branch', branch,
    '--commit-hash', 'a'.repeat(40), '--commit-dirty=true']);
  const output = existsSync(join(dir, 'output')) ? readFileSync(join(dir, 'output'), 'utf8') : '';
  return { ...result, output };
}

const url = 'https://abc123.example.pages.dev';

test('the Pages upload passes the selected branch and emits the URL on success', t => {
  for (const branch of ['main', 'repair/checks']) {
    const result = simulate(t, branch, 0, url);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, 'url=' + url + '\n');
  }
});

test('the Pages upload propagates a CLI failure even after printing a URL', t => {
  // Actions runs an explicit bash shell with -eo pipefail. The default omits pipefail.
  assert.match(upload, /^        shell: bash$/m);
  const result = simulate(t, 'repair/checks', 23, url);
  assert.equal(result.status, 23, result.stderr);
  assert.equal(result.output, '');
});

test('no Pages URL fails closed with a diagnostic', t => {
  const result = simulate(t, 'main', 0, 'No deployment URL');
  assert.equal(result.status, 1);
  assert.match(result.stdout, /::error::no Pages URL/);
  assert.equal(result.output, '');
});
