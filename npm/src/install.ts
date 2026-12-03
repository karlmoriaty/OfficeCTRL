// postinstall entry point. Downloads the platform binary up-front so the first
// `cmd_op` call is instant. A failure here is non-fatal: the bin shim
// (dist/cmd_op.js) lazily downloads on first run, so an offline/proxied
// install still leaves a working command once connectivity returns. Set
// CMD_OP_SKIP_BINARY_DOWNLOAD=1 to skip the download entirely.

import { ensureBinary } from './install-binary';

if (process.env.CMD_OP_SKIP_BINARY_DOWNLOAD) {
  process.stderr.write('[cmd_op] CMD_OP_SKIP_BINARY_DOWNLOAD set, skipping binary download.\n');
  process.exit(0);
}

ensureBinary().catch(function (err: unknown) {
  const msg = err instanceof Error ? err.message : String(err);
  process.stderr.write('[cmd_op] postinstall could not fetch the binary: ' + msg + '\n');
  process.stderr.write('[cmd_op] it will be downloaded on first run instead.\n');
  // Exit 0 so `npm install` succeeds; the shim retries lazily.
  process.exit(0);
});
