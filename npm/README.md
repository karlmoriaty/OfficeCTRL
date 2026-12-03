# cmd_op

**The Office suite built for AI agents.** Create, read, and edit Word, Excel, and
PowerPoint from one self-contained binary — deterministic JSON, a built-in
HTML/PNG renderer, and no Microsoft Office required.

```bash
npx -y cmd_op create deck.pptx
npx -y cmd_op add deck.pptx / --type slide --prop title="Q4 Report"
npx -y cmd_op get deck.pptx '/slide[1]'
```

Install it once if you prefer a global command:

```bash
npm install -g cmd_op
cmd_op --help
```

On install, the native binary for your platform (Linux / Windows, x64 / arm64)
is downloaded from GitHub Releases and verified against its published
`SHA256SUMS`.

## What you get

- **One binary, three formats** — `.docx`, `.xlsx`, `.pptx`, all through the same
  verbs: `create`, `add`, `set`, `get`, `query`, `remove`, `move`, `merge`,
  `dump`, `validate`.
- **Stable DOM paths** — address anything as `/slide[1]/shape[2]` or
  `/body/p[3]`, never raw XML namespaces.
- **Deterministic JSON** — every command supports `--json` with stable schemas
  and structured error codes (`not_found`, `invalid_value`, …).
- **Eyes for the agent** — `view html`, `view screenshot`, and `watch` render the
  real layout, so an agent can check its own output and fix it.
- **Computed values** — 350+ Excel functions evaluate on write, including pivot
  tables; no Office round-trip.
- **Design once, fill many** — `merge` replaces `{{placeholders}}` from JSON.

## Use it as an MCP server

The bundled binary speaks MCP over stdio. Register it with Claude Code, Cursor,
VS Code, LM Studio, or opencode in one command:

```bash
cmd_op mcp claude     # also: cursor, vscode, lmstudio, opencode
cmd_op mcp list
```

Any other client can use this generic configuration:

```json
{
  "mcpServers": {
    "cmd_op": {
      "command": "npx",
      "args": ["-y", "cmd_op", "mcp"]
    }
  }
}
```

Full docs, examples, SDKs and the release binaries live at
<https://github.com/karlmoriaty/office-command-operate>.

## Notes

- Supported platforms: Linux glibc & musl/Alpine (arm64/x64), Windows
  (arm64/x64).
- Set `cmd_op_SKIP_BINARY_DOWNLOAD=1` to skip the download during
  `npm install` (the binary is then fetched on first run).
- Python and Node SDKs wrap the resident pipe for high-throughput edits:
  `pip install cmd-op-sdk`, `npm install cmd-op-sdk`.

Licensed under Apache-2.0.
