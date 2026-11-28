// Shared installer logic for the @officectrl/officectrl npm package. The
// package itself ships no native code: on install it fetches
// the platform binary from the SAME release source install.sh uses — GitHub
// Releases, pinned to the IMMUTABLE versioned path so a freshly-published
// release never collides with a CDN-cached `latest`. Asset names and the
// versioned-path rule mirror install.sh exactly.

import * as fs from 'node:fs';
import * as path from 'node:path';
import * as https from 'node:https';
import * as crypto from 'node:crypto';
import { execSync } from 'node:child_process';
import type { IncomingMessage } from 'node:http';

const REPO = 'karlmoriaty/OfficeCTRL';
const GITHUB_BASE = 'https://github.com/' + REPO;

// The package version is set to the release version at publish time, so the
// release tag we download from is derived directly from it (immutable, never
// stale). A prerelease/build suffix (e.g. 1.0.122-test.1) maps to the same
// binary release v1.0.122 — strip everything after the first '-' or '+'.
const VERSION: string = (require('../package.json') as { version: string }).version;
const TAG = 'v' + VERSION.split('+')[0].split('-')[0];

const PKG_ROOT = path.join(__dirname, '..');
// Native binary lives under vendor/, NOT bin/: the repo's root .gitignore
// ignores `bin/`, and keeping the download target out of bin/ avoids any
// collision with the launcher shim.
const BIN_DIR = path.join(PKG_ROOT, 'vendor');

function log(msg: string): void {
  // postinstall output goes to stderr so it never pollutes a command's stdout.
  process.stderr.write('[officectrl] ' + msg + '\n');
}

// musl detection, mirroring install.sh's gnu-vs-musl branch. process.report
// exposes glibcVersionRuntime on a glibc system; its absence (plus the Alpine
// marker / `ldd` text) means musl.
function isMusl(): boolean {
  if (process.platform !== 'linux') return false;
  try {
    const report = process.report && process.report.getReport();
    const header = report && (report as { header?: { glibcVersionRuntime?: string } }).header;
    if (header && header.glibcVersionRuntime) return false;
  } catch {
    /* fall through to filesystem/ldd probes */
  }
  try {
    if (fs.existsSync('/etc/alpine-release')) return true;
  } catch {
    /* ignore */
  }
  try {
    const out = execSync('ldd --version 2>&1 || true', { encoding: 'utf8' });
    if (/musl/i.test(out)) return true;
  } catch {
    /* ignore */
  }
  // Default to glibc when nothing positively indicates musl.
  return false;
}

function detectAsset(): string {
  const platform = process.platform;
  const arch = process.arch;
  if (platform === 'linux') {
    const musl = isMusl();
    if (arch === 'x64') return musl ? 'officectrl-linux-alpine-x64' : 'officectrl-linux-x64';
    if (arch === 'arm64') return musl ? 'officectrl-linux-alpine-arm64' : 'officectrl-linux-arm64';
  } else if (platform === 'win32') {
    if (arch === 'x64') return 'officectrl-win-x64.exe';
    if (arch === 'arm64') return 'officectrl-win-arm64.exe';
  }
  throw new Error(
    'Unsupported platform: ' + platform + ' ' + arch +
    '. Download manually from ' + GITHUB_BASE + '/releases'
  );
}

function binaryName(): string {
  return process.platform === 'win32' ? 'officectrl.exe' : 'officectrl';
}

function binaryPath(): string {
  return path.join(BIN_DIR, binaryName());
}

function assetUrls(asset: string): string[] {
  // Single source: GitHub Releases, immutable /releases/download/<tag>/ path.
  // The array shape is kept because the downloader walks a candidate list.
  return [
    GITHUB_BASE + '/releases/download/' + TAG + '/' + asset
  ];
}

function sumsUrls(): string[] {
  return [
    GITHUB_BASE + '/releases/download/' + TAG + '/SHA256SUMS'
  ];
}

function httpGet(
  url: string,
  onResponse: (res: IncomingMessage) => void,
  onError: (err: Error) => void,
  redirects = 0
): void {
  if (redirects > 10) {
    onError(new Error('Too many redirects for ' + url));
    return;
  }
  const req = https.get(
    url,
    { headers: { 'User-Agent': 'officectrl-npm-installer' } },
    function (res) {
      const code = res.statusCode || 0;
      if (code >= 300 && code < 400 && res.headers.location) {
        res.resume();
        const next = new URL(String(res.headers.location), url).toString();
        httpGet(next, onResponse, onError, redirects + 1);
        return;
      }
      if (code !== 200) {
        res.resume();
        onError(new Error('HTTP ' + code + ' for ' + url));
        return;
      }
      onResponse(res);
    }
  );
  req.on('error', onError);
  req.setTimeout(300000, function () {
    req.destroy(new Error('Timeout downloading ' + url));
  });
}

function fetchToFile(url: string, dest: string): Promise<void> {
  return new Promise<void>(function (resolve, reject) {
    httpGet(
      url,
      function (res) {
        const tmp = dest + '.download';
        const out = fs.createWriteStream(tmp);
        res.pipe(out);
        out.on('error', reject);
        out.on('finish', function () {
          out.close(function () {
            try {
              fs.renameSync(tmp, dest);
              resolve();
            } catch (e) {
              reject(e);
            }
          });
        });
      },
      reject
    );
  });
}

function fetchBuffer(url: string): Promise<Buffer> {
  return new Promise<Buffer>(function (resolve, reject) {
    httpGet(
      url,
      function (res) {
        const chunks: Buffer[] = [];
        res.on('data', function (c: Buffer) { chunks.push(c); });
        res.on('end', function () { resolve(Buffer.concat(chunks)); });
        res.on('error', reject);
      },
      reject
    );
  });
}

async function verifyChecksum(asset: string, file: string): Promise<void> {
  let sums: string | null = null;
  for (const url of sumsUrls()) {
    try {
      sums = (await fetchBuffer(url)).toString('utf8');
      break;
    } catch {
      /* try next source */
    }
  }
  if (!sums) {
    log('  SHA256SUMS not available, skipping checksum verification.');
    return;
  }
  // SHA256SUMS rows are "<hex>  <name>" (sha256sum text mode). Match the
  // filename column EXACTLY (a leading '*' marks binary mode), never a
  // substring — same rule as install.sh / the C# self-updater.
  let expected: string | null = null;
  for (const line of sums.split('\n')) {
    const parts = line.trim().split(/\s+/);
    if (parts.length >= 2) {
      const name = parts[1].replace(/^\*/, '');
      if (name === asset) {
        expected = parts[0];
        break;
      }
    }
  }
  if (!expected) {
    log('  ' + asset + ' not listed in SHA256SUMS, skipping verification.');
    return;
  }
  const actual = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
  if (actual.toLowerCase() !== expected.toLowerCase()) {
    throw new Error('Checksum mismatch for ' + asset + ' (expected ' + expected + ', got ' + actual + ')');
  }
  log('  checksum verified.');
}

// Download the platform binary into vendor/ if it is not already present.
// Idempotent: a non-empty binary is treated as already installed (the package
// version pins the release, so existence is sufficient).
async function ensureBinary(): Promise<string> {
  const dest = binaryPath();
  if (fs.existsSync(dest) && fs.statSync(dest).size > 0) {
    return dest;
  }
  fs.mkdirSync(BIN_DIR, { recursive: true });
  const asset = detectAsset();
  let lastErr: Error | null = null;
  for (const url of assetUrls(asset)) {
    try {
      log('Downloading ' + asset + ' (' + TAG + ') from ' + url + ' ...');
      await fetchToFile(url, dest);
      await verifyChecksum(asset, dest);
      if (process.platform !== 'win32') {
        fs.chmodSync(dest, 0o755);
      }
      log('OfficeCTRL ' + VERSION + ' installed.');
      return dest;
    } catch (e) {
      lastErr = e instanceof Error ? e : new Error(String(e));
      try { fs.rmSync(dest, { force: true }); } catch { /* ignore */ }
      log('  failed: ' + lastErr.message);
    }
  }
  throw new Error(
    'Could not download OfficeCTRL binary (' + asset + ' @ ' + TAG + '). ' +
    'Last error: ' + (lastErr && lastErr.message) +
    '. Install manually from ' + GITHUB_BASE + '/releases'
  );
}

export { ensureBinary, binaryPath, detectAsset, VERSION, TAG };
