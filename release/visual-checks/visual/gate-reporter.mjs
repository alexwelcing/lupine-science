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
      attachments: result.attachments.map(({ name, path: attachmentPath, contentType }) => ({
        name, path: attachmentPath && path.relative(this.outputDir, attachmentPath), contentType
      }))
    });
  }

  async onEnd(result) {
    if (result.status !== 'passed' || this.expectedCount === 0 ||
        this.checks.length !== this.expectedCount || this.checks.some(check => check.status !== 'passed')) {
      if (!this.checks.some(check => check.status === 'failed')) {
        this.checks.push({ id: 'visual-run', status: 'failed', error: `Playwright ${result.status}; ${this.checks.filter(check => check.status === 'passed').length}/${this.expectedCount} checks passed` });
      }
    }
    const report = buildGateReport(this.checks);
    await mkdir(this.outputDir, { recursive: true });
    await Promise.all([
      writeFile(path.join(this.outputDir, 'visual-gate.json'), `${JSON.stringify(report, null, 2)}\n`),
      writeFile(path.join(this.outputDir, 'visual-gate.junit.xml'), toJUnit(report))
    ]);
    if (!report.passed && result.status === 'passed') return { status: 'failed' };
  }
}
