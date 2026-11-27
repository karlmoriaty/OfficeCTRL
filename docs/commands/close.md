# officectrl close

> Generated from `officectrl help close` (v1.0.163). The CLI's help output is authoritative; regenerate this page after CLI changes.

```text
Description:
  Flush in-memory changes to disk and stop the resident (releases the file). Use 'save' instead to flush but keep the resident warm. Either is needed before a non-officectrl program reads the file; a live resident also auto-flushes shortly after going idle (adaptive 2-10s; see OFFICECTRL_RESIDENT_FLUSH: each|auto|<seconds>|off).

Usage:
  officectrl close <file> [options]

Arguments:
  <file>  Office document path (required even with open/close mode)

Options:
  --json          Output as JSON (AI-friendly)
  -?, -h, --help  Show help and usage information

```
