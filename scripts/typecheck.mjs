#!/usr/bin/env node
// Strictly check the scoped JavaScript modules and all TypeScript sources.
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);

let tscPath;
try {
  tscPath = path.join(path.dirname(require.resolve('typescript/package.json')), 'bin', 'tsc');
} catch {
  console.error('TypeScript is not installed; typecheck cannot run.');
  process.exit(1);
}

const result = spawnSync(process.execPath, [tscPath, '--project', 'tsconfig.ci.json', '--noEmit'], { stdio: 'inherit', cwd: ROOT });
process.exit(result.status ?? 1);
