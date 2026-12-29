import { checkEdition } from './lib/check-edition.mjs';

const count = await checkEdition(async path => {
  const response = await fetch('https://lupine.science' + path, {
    redirect: 'error',
    signal: AbortSignal.timeout(20000)
  });
  if (!response.ok) throw new Error(path + ' returned HTTP ' + response.status);
  return Buffer.from(await response.arrayBuffer());
});
console.log('Public homepage, studies, Results and ' + count + ' versioned assets match this build.');
