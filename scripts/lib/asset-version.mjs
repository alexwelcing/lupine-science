import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

// Share the same cache namespace between the cover, study and article renderer.
// This length rotates the earlier eight- and twelve-character edge keys.
export function assetVersion(file) {
  return createHash('sha256').update(readFileSync(file)).digest('hex').slice(0, 16);
}
