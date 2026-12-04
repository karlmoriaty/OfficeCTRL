// CI smoke test (not shipped — excluded from package.json "files"). On a runner
// without cmd_op on PATH, create() triggers auto-install (install.sh on unix,
// install.ps1 on Windows), proving the cross-platform provisioning + the pipe
// round-trip end to end. Then exercises the newer surfaces: diff, built-in PDF
// export, and the ServeClient against a spawned `cmd_op serve`. Exits non-zero
// on any failure.
import * as os from 'node:os';
import * as path from 'node:path';
import * as fs from 'node:fs';
import { spawn } from 'node:child_process';
import * as oc from './index';

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

function fail(msg: string): never {
  console.error('node SDK smoke FAIL:', msg);
  process.exit(1);
}

async function main(): Promise<void> {
  const f = path.join(os.tmpdir(), `cmd_op-smoke-${process.pid}.xlsx`);
  const d = await oc.create(f, ['--force']);
  await d.send({ command: 'set', path: '/Sheet1/A1', props: { text: 'smoke-ok' } });
  const g = await d.send({ command: 'get', path: '/Sheet1/A1' });
  await d.close();
  try { fs.unlinkSync(f); } catch { /* ignore */ }
  if (!JSON.stringify(g).includes('smoke-ok')) fail(`A1 mismatch ${JSON.stringify(g)}`);

  // --- diff: identical vs changed, plus a format mismatch error -----------
  const a = path.join(os.tmpdir(), `cmd_op-smoke-a-${process.pid}.xlsx`);
  const b = path.join(os.tmpdir(), `cmd_op-smoke-b-${process.pid}.xlsx`);
  for (const [p, text] of [[a, 'alpha'], [b, 'beta']] as const) {
    const doc = await oc.create(p, ['--force']);
    await doc.send({ command: 'set', path: '/Sheet1/A1', props: { text } });
    await doc.close();
  }
  const same = await oc.diff(a, a);
  if (!same.identical || same.format !== 'xlsx') fail(`diff identical mismatch ${JSON.stringify(same)}`);
  const changed = await oc.diff(a, b);
  if (changed.identical || changed.added + changed.removed === 0) {
    fail(`diff changed mismatch ${JSON.stringify(changed)}`);
  }
  const docx = path.join(os.tmpdir(), `cmd_op-smoke-${process.pid}.docx`);

  // --- PDF: built-in HTML → Chrome/Edge print path ------------------------
  const doc = await oc.create(docx, ['--force']);
  await doc.send({ command: 'add', path: '/body', type: 'paragraph', props: { text: 'pdf smoke' } });
  await doc.close();
  try {
    await oc.diff(a, docx);
    fail('diff of xlsx vs docx should have raised');
  } catch (e) {
    if (!(e instanceof oc.CmdOpError) || e.code !== 2) fail(`diff mismatch raised wrong error: ${String(e)}`);
  }
  const pdf = await oc.exportPdf(docx);
  if (!fs.existsSync(pdf) || fs.readFileSync(pdf).subarray(0, 5).toString() !== '%PDF-') {
    fail(`pdf export produced no %PDF file at ${pdf}`);
  }

  // --- serve: health + exec over the local HTTP API -----------------------
  const port = 26000 + (process.pid % 1000);
  const server = spawn(oc.cliPath(), ['serve', '--port', String(port)], {
    stdio: ['ignore', 'ignore', 'inherit'],
  });
  const client = new oc.ServeClient({ url: `http://127.0.0.1:${port}` });
  try {
    let up = false;
    for (let i = 0; i < 100 && !up; i++) {
      try {
        const h = await client.health();
        up = h.ok === true && h.name === 'cmd_op';
      } catch {
        await sleep(200);
      }
    }
    if (!up) fail('cmd_op serve did not become healthy');
    const r = await client.exec(['diff', a, b]);
    if (r.exit !== 1 || !r.stdout.includes('xlsx:')) {
      fail(`serve exec diff mismatch ${JSON.stringify(r)}`);
    }
    const blocked = await client.exec(['serve']).then(
      () => fail('serve exec of "serve" should have failed'),
      (e) => (e instanceof oc.CmdOpError && e.code === 400 ? e : fail(`unexpected blocked error: ${String(e)}`))
    );
    void blocked;
  } finally {
    server.kill();
    for (const p of [a, b, docx, pdf]) {
      try { fs.unlinkSync(p); } catch { /* ignore */ }
    }
  }

  console.log('node SDK smoke PASS');
}

main().catch((e: unknown) => {
  console.error('node SDK smoke THREW:', e instanceof Error ? e.message : String(e));
  process.exit(1);
});
