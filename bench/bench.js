#!/usr/bin/env node
'use strict';

// Performance harness for the officectrl node SDK hot paths.
//
//   node bench/bench.js --binary bench/out/new/officectrl.exe [--label new]
//   node bench/bench.js --binary <baseline> --out bench/base.json
//   node bench/bench.js --binary <new> --compare bench/base.json
//
// Needs sdk/node/dist (run `npm run build` in sdk/node first). Times the
// resident hot path only (create/open are reported because they still include
// one process spawn + JIT); formulas use the same corpus every run so two
// binaries are directly comparable. Correctness checks are part of the output:
// a faster run that computes different cells is a failed run, not a result.

const os = require('os');
const fs = require('fs');
const path = require('path');

const args = process.argv.slice(2);
function arg(name, dflt) {
  const i = args.indexOf('--' + name);
  return i >= 0 ? args[i + 1] : dflt;
}
function flag(name) {
  return args.includes('--' + name);
}

const BINARY = arg('binary');
if (!BINARY) {
  console.error('usage: node bench/bench.js --binary <path-to-officectrl> [--values N] [--formulas N] [--paras N] [--runs N] [--label L] [--out F] [--compare F]');
  process.exit(2);
}
const N_VALUES = parseInt(arg('values', '10000'), 10);
const N_FORMULAS = parseInt(arg('formulas', String(N_VALUES)), 10);
const N_PARAS = parseInt(arg('paras', '2000'), 10);
const RUNS = Math.max(1, parseInt(arg('runs', '1'), 10));
const LABEL = arg('label', path.basename(BINARY));
const OUT = arg('out', null);
const COMPARE = arg('compare', null);

const sdkPath = path.join(__dirname, '..', 'sdk', 'node', 'dist', 'index.js');
if (!fs.existsSync(sdkPath)) {
  console.error('missing ' + sdkPath + ' — run `npm run build` in sdk/node first');
  process.exit(2);
}
const oc = require(sdkPath);

const now = () => process.hrtime.bigint();
const ms = (t0) => Number(process.hrtime.bigint() - t0) / 1e6;
const round = (x) => Math.round(x);

function tmpFile(ext) {
  return path.join(os.tmpdir(), `oc-bench-${process.pid}-${Math.random().toString(36).slice(2, 8)}.${ext}`);
}

async function unlinkRetry(f) {
  for (let i = 0; i < 20; i++) {
    try { fs.unlinkSync(f); return; } catch { await new Promise((r) => setTimeout(r, 100)); }
  }
}

function valueItems(n, col) {
  const items = [];
  for (let i = 1; i <= n; i++) items.push({ command: 'set', path: `/Sheet1/${col}${i}`, props: { text: String(i) } });
  return items;
}

function formulaItems(n, col, dataCol, expr) {
  const items = [];
  for (let i = 1; i <= n; i++) items.push({ command: 'set', path: `/Sheet1/${col}${i}`, props: { formula: expr(i, dataCol) } });
  return items;
}

const opts = { binary: BINARY };

// Semantic parity signature for a `get` envelope. Compares what a reader sees
// (text / type / formula / evaluated), not the raw JSON: whether an on-disk
// <v> cache exists is an implementation detail the save sweep may fill either
// way, so it must not turn a same-value result into a CHECK MISMATCH.
function cellSig(r) {
  const hit = r && r.success && r.data && r.data.results && r.data.results[0];
  const f = (hit && hit.format) || {};
  return JSON.stringify({
    text: hit ? hit.text : null,
    type: f.type || null,
    formula: f.formula || null,
    evaluated: f.evaluated === true,
  });
}

// ---------------------------------------------------------------- scenarios
async function scnXlsxValues() {
  const f = tmpFile('xlsx');
  const m = {};
  const d = await oc.create(f, ['--force'], opts);
  try {
    const items = valueItems(N_VALUES, 'A');
    let t0 = now(); await d.batch(items); m.batch_values_ms = round(ms(t0));
  } finally { await d.close(); }
  let t0 = now(); const d2 = await oc.open(f, opts); m.open_ms = round(ms(t0));
  try {
    t0 = now(); await d2.send({ command: 'get', path: `/Sheet1/A1:A${N_VALUES}` }); m.get_range_ms = round(ms(t0));
  } finally { await d2.close(); }
  m.size_kb = Math.round(fs.statSync(f).size / 1024);
  await unlinkRetry(f);
  return { metrics: m, checks: {} };
}

async function scnXlsxFormulas() {
  const f = tmpFile('xlsx');
  const m = {};
  const d = await oc.create(f, ['--force'], opts);
  try {
    let t0 = now(); await d.batch(valueItems(N_FORMULAS, 'A')); m.batch_values_ms = round(ms(t0));
    t0 = now(); await d.batch(formulaItems(N_FORMULAS, 'B', 'A', (i, c) => `${c}${i}*2+SQRT(${i})`)); m.batch_formulas_ms = round(ms(t0));
    t0 = now(); await d.send({ command: 'set', path: '/Sheet1/D1', props: { text: 'x' } }); m.single_set_ms = round(ms(t0));
  } finally {
    const t0 = now(); await d.close(); m.close_ms = round(ms(t0));
  }
  m.size_kb = Math.round(fs.statSync(f).size / 1024);
  const checks = {};
  let t0 = now(); const d2 = await oc.open(f, opts); m.open_ms = round(ms(t0));
  try {
    for (const ref of ['B1', 'B2', 'B7', 'B500', 'B' + N_FORMULAS]) {
      const r = await d2.send({ command: 'get', path: `/Sheet1/${ref}` });
      checks[ref] = cellSig(r);
    }
    t0 = now();
    const v = await d2.send({ command: 'validate' });
    m.validate_ms = round(ms(t0));
    checks.validate_success = !!(v && v.success);
    // Expected B7 = A7*2 + SQRT(7) = 14 + 2.6457513... = 16.6457513...
    const b7 = checks['B7'];
    const got = /16\.64\d+/.test(b7);
    checks.formula_value_ok = got;
    if (!got) checks.formula_value_detail = b7;
  } finally { await d2.close(); }
  await unlinkRetry(f);
  return { metrics: m, checks };
}

async function scnDocxParagraphs() {
  const f = tmpFile('docx');
  const m = {};
  const d = await oc.create(f, ['--force'], opts);
  try {
    const items = [];
    for (let i = 0; i < N_PARAS; i++) items.push({ command: 'add', path: '/body', type: 'paragraph', props: { text: `paragraph ${i}` } });
    const t0 = now(); await d.batch(items); m.batch_paras_ms = round(ms(t0));
  } finally {
    const t0 = now(); await d.close(); m.close_ms = round(ms(t0));
  }
  m.size_kb = Math.round(fs.statSync(f).size / 1024);
  let t0 = now(); const d2 = await oc.open(f, opts); m.open_ms = round(ms(t0));
  await d2.close();
  await unlinkRetry(f);
  return { metrics: m, checks: {} };
}

// Mixed order: a formula whose precedent lands later in the same batch, and a
// cell written as a formula then overwritten with a literal inside the batch.
// Both must end up exactly as a per-write evaluation would leave them.
async function scnXlsxEdge() {
  const f = tmpFile('xlsx');
  const checks = {};
  const d = await oc.create(f, ['--force'], opts);
  try {
    await d.batch([
      { command: 'set', path: '/Sheet1/D1', props: { formula: 'E1+1' } },   // forward ref
      { command: 'set', path: '/Sheet1/E1', props: { text: '10' } },
      { command: 'set', path: '/Sheet1/C1', props: { formula: '1+1' } },    // overwritten below
      { command: 'set', path: '/Sheet1/C1', props: { text: 'literal' } },
      { command: 'set', path: '/Sheet1/F1', props: { formula: 'SUM(E1:E1)*3' } },
    ]);
  } finally { await d.close(); }
  const d2 = await oc.open(f, opts);
  try {
    checks.D1 = cellSig(await d2.send({ command: 'get', path: '/Sheet1/D1' }));
    checks.E1 = cellSig(await d2.send({ command: 'get', path: '/Sheet1/E1' }));
    checks.C1 = cellSig(await d2.send({ command: 'get', path: '/Sheet1/C1' }));
    checks.F1 = cellSig(await d2.send({ command: 'get', path: '/Sheet1/F1' }));
    checks.C1_is_literal = /literal/.test(checks.C1);
    checks.D1_ok = /11/.test(checks.D1);
    checks.F1_ok = /30/.test(checks.F1);
  } finally { await d2.close(); }
  await unlinkRetry(f);
  return { metrics: {}, checks };
}

// ---------------------------------------------------------------- runner
const SCENARIOS = [
  ['xlsx-values', scnXlsxValues],
  ['xlsx-formulas', scnXlsxFormulas],
  ['docx-paragraphs', scnDocxParagraphs],
  ['xlsx-edge', scnXlsxEdge],
];

function pickMedian(runs) {
  // Per-metric median across runs; checks must be identical every run.
  const merged = {};
  const allMetrics = new Set();
  for (const r of runs) for (const k of Object.keys(r.metrics)) allMetrics.add(k);
  for (const k of allMetrics) {
    const vals = runs.map((r) => r.metrics[k]).filter((v) => typeof v === 'number').sort((a, b) => a - b);
    merged[k] = vals[Math.floor(vals.length / 2)];
  }
  return merged;
}

(async () => {
  const result = { label: LABEL, binary: BINARY, when: new Date().toISOString(), scenarios: {} };
  for (const [name, fn] of SCENARIOS) {
    const runs = [];
    for (let i = 0; i < RUNS; i++) runs.push(await fn());
    const metrics = pickMedian(runs);
    const firstChecks = JSON.stringify(runs[0].checks);
    for (const r of runs.slice(1)) {
      if (JSON.stringify(r.checks) !== firstChecks) {
        console.error(`NON-DETERMINISTIC checks in ${name}`);
        process.exit(1);
      }
    }
    result.scenarios[name] = { metrics, checks: runs[0].checks };
  }

  console.log(`\n=== ${LABEL} ===`);
  for (const [name, s] of Object.entries(result.scenarios)) {
    const pairs = Object.entries(s.metrics).map(([k, v]) => `${k}=${round(v)}ms`).join('  ');
    console.log(`${name.padEnd(16)} ${pairs}`);
    if (Object.keys(s.checks).length) console.log(`${''.padEnd(16)} checks: ${JSON.stringify(s.checks)}`);
  }

  if (COMPARE) {
    const base = JSON.parse(fs.readFileSync(COMPARE, 'utf8'));
    console.log(`\n=== vs ${base.label} ===`);
    for (const [name, s] of Object.entries(result.scenarios)) {
      const b = (base.scenarios && base.scenarios[name]) || {};
      for (const [k, v] of Object.entries(s.metrics)) {
        const old = b.metrics ? b.metrics[k] : undefined;
        if (typeof old !== 'number') continue;
        const d = ((v - old) / old) * 100;
        const sign = d <= 0 ? '' : '+';
        console.log(`${name}.${k}`.padEnd(36) + `${round(old)} -> ${round(v)} ms  ${sign}${d.toFixed(0)}%`);
      }
      for (const [k, v] of Object.entries(s.checks)) {
        const old = b.checks ? b.checks[k] : undefined;
        if (old !== undefined && old !== v) console.log(`  CHECK MISMATCH ${name}.${k}: ${old} -> ${v}`);
      }
    }
  }

  if (OUT) {
    fs.mkdirSync(path.dirname(OUT), { recursive: true });
    fs.writeFileSync(OUT, JSON.stringify(result, null, 2));
    console.log(`\nwrote ${OUT}`);
  }
})().catch((e) => {
  console.error('BENCH FAILED:', e && e.message ? e.message : e);
  process.exit(1);
});
