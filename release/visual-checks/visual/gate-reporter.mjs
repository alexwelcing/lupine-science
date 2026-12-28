import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { buildGateReport, toJUnit } from './lib/gate-report.mjs';

export default class GateReporter {
  constructor(options = {}) {
    this.outputDir = options.outputDir || process.env.VISUAL_REPORT_DIR || 'visual-results';
    this.checks = [];
    this.expectedCount = 0;
  }

  onBegin(_config, suite) {
    this.expectedCount = suite.allTests().length;
  }

  onTestEnd(test, result) {
    const status = result.status === 'passed' ? 'passed' : result.status === 'skipped' ? 'skipped' : 'failed';
    this.checks.push({
      id: test.title,
      status,
      ...(result.error ? { error: result.error.message || String(result.error) } : {}),
      attachments: result.attachments.map(({ name, path: file, contentType }) => ({
        name, path: file && path.relative(this.outputDir, file), contentType
      }))
    });
  }

  async onEnd(result) {
    // Startup, teardown, interrupted and skipped runs must fail even when no
    // individual screenshot comparison reported a mismatch.
    const completed = this.checks.length;
    if (!this.checks.some(check => check.status === 'failed') &&
        (result.status !== 'passed' || !completed || completed !== this.expectedCount ||
         this.checks.some(check => check.status === 'skipped'))) {
      this.checks.push({
        id: 'visual-run', status: 'failed',
        error: 'Incomplete visual run (' + result.status + '), received ' + completed + '/' + this.expectedCount + ' results. All checks must run and pass.'
      });
    }
    const report = buildGateReport(this.checks);
    await mkdir(this.outputDir, { recursive: true });
    await Promise.all([
      writeFile(path.join(this.outputDir, 'visual-gate.json'), `${JSON.stringify(report, null, 2)}\n`),
      writeFile(path.join(this.outputDir, 'visual-gate.junit.xml'), toJUnit(report))
    ]);
    if (!report.passed) return { status: 'failed' };
  }
}
