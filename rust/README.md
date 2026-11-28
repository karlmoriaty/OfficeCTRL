# rust

Rust tooling for OfficeCTRL. Nothing here ships inside the CLI or the SDKs;
this directory grows one self-contained tool at a time.

## Step 1 — `officectrl-verify`

A zero-dependency (std only) verifier for release assets:

```bash
cargo test --workspace
cargo build --release --workspace

# check a downloaded release against its SHA256SUMS
officectrl-verify checksums <dir>

# assert that a binary reports the version its tag claims
officectrl-verify version <exe> --expect 1.2.4
```

`rust-verify.yml` builds and tests it on Linux and Windows x64, then runs it
against the **latest published release** — checksumming the real asset and
running its `--version` — so the tool is exercised on genuine published
output, not fixtures.

Why this is step one: it validates the Rust toolchain, the CI job shape, and
the release-asset flow at low risk. Larger candidates (a formula-evaluation
kernel behind a C ABI, an SVG chart renderer) are only worth prototying if
they move `bench/bench.js` numbers by ≥20% over the current C# path with all
correctness checks unchanged.
