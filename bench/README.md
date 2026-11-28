# bench

Measure the CLI's resident hot paths and compare two binaries on the same
corpus. Correctness checks run inside the harness: a faster run that computes
different cells fails instead of reporting a win.

```bash
# prerequisites (once)
cd sdk/node && npm install --ignore-scripts && npm run build && cd ../..

# baseline: the shipped release binary
node bench/bench.js --binary /path/to/officectrl.exe --label 1.0.163 --out bench/out/base.json

# candidate: a local publish
dotnet publish src/officectrl/officectrl.csproj -c Release -r win-x64 -o bench/out/new
node bench/bench.js --binary bench/out/new/officectrl.exe --label local --compare bench/out/base.json
```

Scenarios (`--values`, `--formulas`, `--paras` set the corpus sizes):

| scenario | what it measures |
|---|---|
| `xlsx-values` | N value writes in one batch, open, range read |
| `xlsx-formulas` | N values + N formulas in batches, single hot set, save, open, formula values, `validate` |
| `docx-paragraphs` | N paragraph adds in one batch, save, open |
| `xlsx-edge` | forward reference + formula-then-literal overwrite inside one batch (behavior parity) |

Checks compare the semantic cell view — `text`, `type`, `formula`, `evaluated`
from a `get` envelope — not the raw JSON. Whether a formula cell carries an
on-disk `<v>` cache is an implementation detail (the save sweep and a batch-end
flush can both fill it), so it never turns a same-value result into a mismatch.

Ground rules for using these numbers:

- Compare only binaries built the same way (`dotnet publish` single-file,
  self-contained, trimmed — the csproj defaults).
- `create`/`open` include one process spawn and JIT; they are reported but do
  not measure compute throughput.
- Keep the corpus fixed; scaling N invalidates cross-run comparisons.
- A Rust or AOT candidate is worth pursuing only if it moves end-to-end numbers
  here by the agreed margin (>= 20% on the scenario it targets) with all checks
  unchanged.
