# cmd_op documentation

This directory holds the in-repository documentation. The README stays the
high-level overview; the pages here are the per-command and per-format detail.

## Command reference

Every CLI command has a generated page under [commands/](commands/README.md).
The pages are produced from `cmd_op help <command>`, so they always match
the binary that generated them.

## Format reference

- [Word (.docx)](reference/docx.md)
- [Excel (.xlsx)](reference/xlsx.md)
- [PowerPoint (.pptx)](reference/pptx.md)

These index the schema elements per format. Per-element property detail is
served by the CLI itself: `cmd_op help <format> <element>`.

## Feature guides

- [Mermaid diagrams](diagram.md) - native editable shapes or full-fidelity PNG
- [Internationalization and RTL](i18n.md) - per-script fonts, language tags, bidi
- [Troubleshooting](troubleshooting.md) - exit codes, validation, resident locks

## Elsewhere in the repository

- [README](../README.md) - overview, install, quick start
- [CONTRIBUTING.md](../CONTRIBUTING.md) - the two PR rules and co-maintainer openings
- [SKILL.md](../SKILL.md) - agent-facing skill definition and install flow
- [examples/](../examples/README.md) - runnable CLI and SDK examples
- [sdk/](../sdk) - Node and Python SDKs
- [schemas/help/](../schemas/help) - raw schema JSON embedded in the binary