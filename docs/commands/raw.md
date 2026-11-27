# officectrl raw

> Generated from `officectrl help raw` (v1.0.163). The CLI's help output is authoritative; regenerate this page after CLI changes.

```text
Description:
  View raw XML of a document part

Usage:
  officectrl raw <file> [<part>] [options]

Arguments:
  <file>  Office document path (required even with open/close mode)
  <part>  Part path (e.g. /document, /styles, /header[1]) [default: /document]

Options:
  --start <start>  Start row number (Excel sheets only)
  --end <end>      End row number (Excel sheets only)
  --cols <cols>    Column filter, comma-separated (Excel only, e.g. A,B,C)
  --json           Output as JSON (AI-friendly)
  -?, -h, --help   Show help and usage information

```
