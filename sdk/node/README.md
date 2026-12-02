# @officectrl/sdk

A thin **async** Node.js client over [officectrl](https://github.com/karlmoriaty/officectrl)'s
resident pipe. It does one thing: forward a command to the running resident and
hand back the response. There is no second vocabulary to learn — a command is the
same object you'd put in an officectrl `batch` list.

```bash
npm install @officectrl/sdk
```

Installing the SDK pulls `@officectrl/officectrl`, which bundles an auto-updating
native binary — so the CLI comes with it and you don't manage it separately. If
the binary is ever missing, the SDK provisions it on first use (downloads the
bundled signed binary, or falls back to the official installer).

## Usage

```js
const oc = require('@officectrl/sdk');

const doc = await oc.create('report.xlsx', ['--force']);
try {
  await doc.send({ command: 'set', path: '/Sheet1/A1', props: { text: 'Hello' } });
  const a1 = await doc.send({ command: 'get', path: '/Sheet1/A1' }); // → envelope object
  console.log(a1);

  // Many writes in one round-trip:
  await doc.batch([
    { command: 'set', path: '/Sheet1/B1', props: { text: '42' } },
    { command: 'set', path: '/Sheet1/C1', props: { text: 'world' } },
  ]);
} finally {
  await doc.close(); // flushes to disk
}
```

On Node ≥ 24 you can use `await using` and skip the explicit close:

```js
await using doc = await oc.open('existing.xlsx');
await doc.send({ command: 'get', path: '/body/p[1]' });
```

## Two surfaces

- **bootstrap** (infrequent): `create()` / `open()` spawn one CLI process.
- **hot path**: `send()` / `batch()` are pure pipe round-trips, no per-command
  process spawn.

## API

- `await create(path, args?, options?)` → `Document` — make a new file. Extra CLI
  flags pass through verbatim (`['--force']`, `['--type', 'docx']`).
- `await open(path, options?)` → `Document` — open an existing file.
- `Document.send(item, asJson = true, timeoutMs?)` — forward one command.
  `asJson = false` requests plain-text output (view/raw/dump).
- `Document.batch(items, { force = true, stopOnError = false, timeoutMs? })`.
- `Document.alive(timeoutMs?)` — is a resident serving this file?
- `Document.close()` — stop the resident (flushes to disk).
- `install()` — run the official installer (unix only).

`options`: `{ binary?, timeoutMs?, autoInstall? }`. Pass `binary` to point at a
specific officectrl; `autoInstall: false` to disable provisioning a missing CLI.

## Errors vs business outcomes

Transport/process failures throw `OfficeCtrlError`. Business outcomes are **not**
exceptions — they live in the returned envelope's `success` field, exactly like
the CLI's exit code. Check `result.success` yourself.

## Lifecycle

```js
// Owner — close on exit:
const d = await oc.open(f);
try { /* ... */ } finally { await d.close(); }

// Borrow — leave a resident another program owns running:
const d = await oc.open(f);
await d.send(/* ... */); // no close()
```

A dead resident is transparently restarted and the command retried once. An
alive-but-busy pipe raises `OfficeCtrlError` (retry, or `close()` and reopen) —
the SDK never bypasses a live resident, which would race its save.

## Use it as an MCP server

The CLI bundled with this SDK is also an MCP stdio server, so the same install
also gives Claude Code, Cursor, VS Code, LM Studio, or opencode direct document
tools:

```bash
npx @officectrl/officectrl mcp claude    # also: cursor, vscode, lmstudio, opencode
npx @officectrl/officectrl mcp list
```

Any other client can point at the stdio server:

```json
{
  "mcpServers": {
    "officectrl": {
      "command": "npx",
      "args": ["-y", "@officectrl/officectrl", "mcp"]
    }
  }
}
```

## Development

Sources are TypeScript under `src/`; `npm run build` emits `dist/` (JS plus
`.d.ts`), and `dist/` is what gets published. `npm run smoke` does an end-to-end
round-trip (provisioning the CLI on first use), `npm run demo` walks through a
small create/write/read session.

Licensed under Apache-2.0.
