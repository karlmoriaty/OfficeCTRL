# rust

Rust tooling for cmd_op. Nothing here ships inside the CLI or the SDKs;
this directory grows one self-contained tool at a time.

## Step 1 — `cmd_op-verify`

A zero-dependency (std only) verifier for release assets:

```bash
cargo test --workspace
cargo build --release --workspace

# check a downloaded release against its SHA256SUMS
cmd_op-verify checksums <dir>

# assert that a binary reports the version its tag claims
cmd_op-verify version <exe> --expect 1.2.4
```

`rust-verify.yml` builds and tests it on Linux and Windows x64, then runs it
against the **latest published release** — checksumming the real asset and
running its `--version` — so the tool is exercised on genuine published
output, not fixtures.

Why this is step one: it validates the Rust toolchain, the CI job shape, and
the release-asset flow at low risk.

## Step 2 — `cmd_op-formula`

A zero-dependency Excel formula engine (lexer, precedence-correct parser, and
about 140 worksheet functions over values, text, statistics, logic, lookup,
date/time and info), plus a **differential conformance harness** that gates
releases on the shipped CLI:

```bash
# evaluate a formula against a scratch cell
cmd_op-formula eval "=ROUND(2.675,2)"
cmd_op-formula eval "=SUM(A1:A3)" --cell A1=1 --cell A2=2 --cell A3=3

# drive the real CLI with the corpus and diff every answer
cmd_op-formula conformance path/to/cmd_op [--filter SUBSTR] [--verbose] [--keep]
```

How the harness works: it creates a workbook through the CLI, seeds the fixed
grid documented in `cmd_op-formula/src/corpus.rs`, writes the 240 formulas
from `cmd_op-formula/corpus/core.tsv` into column H with one `batch`
command, reads the computed values back with `get --json`, and re-evaluates
the same formulas locally against the same grid. The CLI is the oracle; any
disagreement is a harness failure. Comparisons are numeric-relative (1e-9),
text-exact, boolean-literal, and error-code-exact, and the CLI result must be
marked `evaluated`.

Cases where the local evaluator follows Excel while the shipped CLI is known
to disagree carry a `KNOWN-DIVERGENCE` note. They are reported separately
(`--verbose`) instead of failing the gate, so a later CLI regression on any
other formula still breaks the build, and the known list stays visible:

- `2^3^2` — Excel is right-associative (512); the CLI is left-associative (64).
- `AND(TRUE,"x")` — Excel returns `#VALUE!`; the CLI coerces to `FALSE`.
- `DATE(0,1,1)` — Excel returns serial 1; the CLI returns serial 2.

`rust-verify.yml` runs `cargo test --workspace` and then the conformance
harness against the **latest published release** on Linux and Windows x64, so
the Rust code is checked against the product binary users actually download.

## Step 3 — `cmd_op-ooxml`

A zero-dependency (std only) reader for Office Open XML packages: it
implements DEFLATE (RFC 1951), the ZIP container, CRC-32 and a tolerant XML
scanner itself, then answers the questions you actually ask of a generated
file without launching Office or the CLI:

```bash
# structure: format, main part, macros, signatures, media, largest parts
cmd_op-ooxml inspect examples/word/tables.docx
cmd_op-ooxml inspect examples/excel/cell-formatting.xlsx --json

# readable text: paragraphs (docx), rendered cells (xlsx), slides (pptx)
cmd_op-ooxml text examples/Alien_Guide.pptx
cmd_op-ooxml text examples/excel/cell-formatting.xlsx --json

# structural gate: required parts, duplicate names, CRC of every entry,
# dangling relationship targets, decompression bombs
cmd_op-ooxml verify examples/Alien_Guide.pptx

# line-level comparison: sections align by name (document name, sheet names,
# slide numbers), so inserted sheets/slides are reported structurally
cmd_op-ooxml diff old.docx new.docx
cmd_op-ooxml diff a.xlsx b.xlsx --json
```

`diff` prints removed lines with `-` and added lines with `+`, and exits `1`
when the documents differ, so it can gate "did the edit land?" checks without
re-reading both files. Formats must match; comparing a docx with an xlsx is a
clean error.

Exit codes are `0` (ok), `1` (verification problems or differences) and `2`
(bad usage or unreadable input). `--json` prints one envelope-shaped object per
command, so `verify` can gate a release in CI and `text` can be diffed between
builds. Encrypted and legacy compound-file documents are rejected with an
explicit message instead of being misparsed as ZIP.

`tests/examples.rs` runs all four commands over the documents committed under
`examples/`, and `cargo test --workspace` (already wired into
`rust-verify.yml`) covers the DEFLATE/ZIP/XML units.

Next candidates (a formula kernel behind a C ABI, an SVG chart renderer) are
only worth prototyping if they move `bench/bench.js` numbers by ≥20% over the
current C# path with every correctness check unchanged.
