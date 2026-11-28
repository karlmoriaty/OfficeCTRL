#!/usr/bin/env node
// Launcher shim. npm links this as the `officectrl` command. It execs the native
// binary fetched by postinstall, forwarding argv, stdio and the exit code. If
// the binary is missing (postinstall was skipped or failed offline), it is
// downloaded lazily on this first run.
//
// The compiled output lives in dist/, NOT under bin/, on purpose: the repo's
// root .gitignore ignores `bin/`, which would silently drop a bin/ shim from
// the published tarball.

import * as fs from 'node:fs';
import { spawnSync } from 'node:child_process';
import { binaryPath, ensureBinary } from './install-binary';

async function main(): Promise<void> {
  let bin = binaryPath();
  if (!fs.existsSync(bin)) {
    try {
      bin = await ensureBinary();
    } catch (err) {
      process.stderr.write('[officectrl] ' + (err instanceof Error ? err.message : String(err)) + '\n');
      process.exit(1);
    }
  }
  const res = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' });
  if (res.error) {
    process.stderr.write('[officectrl] failed to launch binary: ' + res.error.message + '\n');
    process.exit(1);
  }
  // Signal-terminated child: surface a non-zero exit rather than a null status.
  if (res.signal) {
    process.exit(1);
  }
  process.exit(res.status === null ? 1 : res.status);
}

void main();
