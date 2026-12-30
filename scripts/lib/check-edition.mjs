// Fetch HTML before warming asset keys. A healthy Pages service can still be
// serving the previous deployment under the public domain during propagation.
import { readFileSync } from 'node:fs';

const root = new URL('../../public/', import.meta.url);
const read = path => readFileSync(new URL('.' + path, root));

export async function checkEdition(request) {
  const files = new Set();
  for (const page of ['/', '/studies/copper-110/', '/results/', '/studies/alloy-lattice/',
    '/studies/alloy-lattice/openmx/', '/copper/', '/research/', '/software/', '/approach/', '/contact/', '/corrections/']) {
    const local = read(page + 'index.html');
    const publicCopy = await request(page);
    if (!local.equals(publicCopy)) throw new Error(page + ' has not reached the built revision. Wait before checking assets.');
    for (const [, path] of local.toString().matchAll(/(\/(?:articles\/styles\.css|offset\/[a-z-]+\.(?:avif|css|js)|marketing(?:\.css|-motion\.js)|cut\.css|crystal\.mjs|media\/[a-z-]+\.(?:svg|webp|mp4)|assets\/(?:copper|elastic|alloy)\/[a-z0-9-]+\.(?:avif|js|css|svg))\?v=[a-f0-9]+)/g)) {
      files.add(path);
    }
  }
  if (!files.size) throw new Error('No versioned assets found');
  const mismatches = [];
  for (const file of files) {
    const local = read(file.split('?')[0]);
    if (!local.equals(await request(file))) mismatches.push(file);
  }
  if (mismatches.length) throw new Error('Unexpected bytes for ' + mismatches.join(', '));
  return files.size;
}
