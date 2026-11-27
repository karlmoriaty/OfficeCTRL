# officectrl add-part

> Generated from `officectrl help add-part` (v1.0.163). The CLI's help output is authoritative; regenerate this page after CLI changes.

```text
Description:
  Create a new document part and return its relationship ID for use with raw-set

Usage:
  officectrl add-part <file> <parent> [options]

Arguments:
  <file>    Document file path
  <parent>  Parent part path (e.g. / for document root, /Sheet1 for Excel sheet, /slide[0] for PPT slide)

Options:
  --type <type> (REQUIRED)  Part type to create. Word: chart, header, footer. PPT/Excel: chart
  --json                    Output as JSON (AI-friendly)
  -?, -h, --help            Show help and usage information

```
