# officectrl

CLI for reading and writing Office documents (`.docx`, `.xlsx`, `.pptx`) via a
document DOM API.

```bash
npm install -g @officectrl/officectrl
# or run without installing:
npx @officectrl/officectrl --help
```

On install, the native binary for your platform (macOS / Linux / Windows,
x64 / arm64) is downloaded from GitHub Releases and verified against its
published `SHA256SUMS`. macOS builds are Developer ID signed and notarized.

## Usage

```bash
officectrl create report.docx
officectrl add report.docx /body --type paragraph --prop text="Hello"
officectrl get report.docx '/body/p[1]'
officectrl --help
```

## Notes

- Supported platforms: macOS (arm64/x64), Linux glibc & musl/Alpine
  (arm64/x64), Windows (arm64/x64).
- Set `officectrl_SKIP_BINARY_DOWNLOAD=1` to skip the download during
  `npm install` (the binary is then fetched on first run).
- Source, issues and full docs:
  <https://github.com/karlmoriaty/officectrl>

Licensed under Apache-2.0.
