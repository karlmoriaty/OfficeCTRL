# MCP directory submissions

Status of OfficeCTRL in the MCP ecosystem, with the exact copy and the one
remaining click per platform. Repo-side prerequisites are committed:
`server.json` (official registry), `mcpName` in `npm/package.json`, and the
generic client config in the root README.

## Canonical copy

- **Name:** OfficeCTRL
- **Registry name:** `io.github.karlmoriaty/officectrl`
- **One-liner:** The Office suite built for AI agents — create, read, and edit
  Word, Excel, and PowerPoint from one self-contained binary.
- **Description:** Create, read, and edit Word, Excel, and PowerPoint documents
  from one self-contained binary. Deterministic JSON, stable DOM paths, built-in
  HTML/PNG rendering, and 350+ Excel functions evaluated on write.
- **Repository:** https://github.com/karlmoriaty/OfficeCTRL
- **Install (stdio):** `npx -y @officectrl/officectrl mcp`

## Status

| Platform | Mechanism | State |
|---|---|---|
| Official MCP Registry | `server.json` + `mcp-publisher` | Published 1.3.1 as `io.github.karlmoriaty/officectrl` |
| Glama | crawl/claim at glama.ai | Needs the owner to claim (login) |
| mcp.so | submit form | Needs the owner to submit (login); the submit page now quotes a $39 paid listing |
| PulseMCP | submit form | Needs the owner to submit (login) |
| awesome-mcp-servers | PR to `punkpeye/awesome-mcp-servers` | Blocked until the Glama listing exists (backlink required) |
| Smithery | publish URL or `.mcpb` | Not applicable yet — stdio-only, no hosted endpoint |

## Official MCP Registry

`server.json` at the repository root already carries the npm package and the
`mcp` positional argument, and `npm/package.json` has the matching `mcpName`,
which is how the registry verifies package ownership. The registry caps
`description` at 100 characters, so keep it short; `mcp-publisher validate`
checks the file against the live registry and is expected to print
`✅ server.json is valid`.

```bash
# from anywhere; prebuilt binaries at github.com/modelcontextprotocol/registry/releases
mcp-publisher login github
cd path/to/OfficeCTRL
mcp-publisher publish
```

Wait until `npm view @officectrl/officectrl version` prints `1.3.1` — npm
staged publishing can take about an hour after the release workflow succeeds.

## Glama

1. Open <https://glama.ai/mcp/servers> and submit/claim
   `https://github.com/karlmoriaty/OfficeCTRL`.
2. Copy the resulting listing URL (`https://glama.ai/mcp/servers/@karlmoriaty/OfficeCTRL`).
3. Add a short section to the root `README.md` linking that listing — the
   awesome-mcp-servers PR is rejected without this backlink.

## mcp.so / PulseMCP

- <https://mcp.so/submit> — paste the repository URL; use the canonical
  description above; installation is `npx -y @officectrl/officectrl mcp`.
  As of writing the page only offers a $39 one-time paid listing, so decide
  whether that placement is worth it before signing in.
- <https://www.pulsemcp.com/submit> — same fields; select "Local (stdio)" and
  Node/npm as the package source.

## awesome-mcp-servers

Only after the Glama listing exists and is linked from the root README. Add one
line under the Office/Productivity category, keeping alphabetical order, and
re-check the legend at the top of the target README before pushing — the emoji
set below follows the legend as of late 2025 (#️⃣ language, 🏠 local, 🐧 Linux,
🪟 Windows):

```markdown
- [karlmoriaty/OfficeCTRL](https://github.com/karlmoriaty/OfficeCTRL) #️⃣ 🏠 🐧 🪟 - The Office suite built for AI agents: create, read, and edit Word, Excel, and PowerPoint from one self-contained binary with deterministic JSON.
```

PR title: `Add OfficeCTRL (Office documents for AI agents)`.
PR body must mention the Glama backlink URL and where it lives.
