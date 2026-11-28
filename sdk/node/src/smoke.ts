// CI smoke test (not shipped — excluded from package.json "files"). On a runner
// without officectrl on PATH, create() triggers auto-install (install.sh on unix,
// install.ps1 on Windows), proving the cross-platform provisioning + the pipe
// round-trip end to end. Exits non-zero on any failure.
import * as os from 'node:os';
import * as path from 'node:path';
import * as fs from 'node:fs';
import * as oc from './index';

(async () => {
  const f = path.join(os.tmpdir(), `officectrl-smoke-${process.pid}.xlsx`);
  const d = await oc.create(f, ['--force']);
  await d.send({ command: 'set', path: '/Sheet1/A1', props: { text: 'smoke-ok' } });
  const g = await d.send({ command: 'get', path: '/Sheet1/A1' });
  await d.close();
  try { fs.unlinkSync(f); } catch { /* ignore */ }
  if (!JSON.stringify(g).includes('smoke-ok')) {
    console.error('node SDK smoke FAIL: A1 mismatch', JSON.stringify(g));
    process.exit(1);
  }
  console.log('node SDK smoke PASS');
})().catch((e: unknown) => {
  console.error('node SDK smoke THREW:', e instanceof Error ? e.message : String(e));
  process.exit(1);
});
