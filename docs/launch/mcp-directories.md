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
| Glama | submit + claim from a GitHub repository | Submit at glama.ai/mcp/servers, then claim the `/admin` page |
| mcp.so | submit form | Skipped — the submit page only offers a $39 paid listing |
| PulseMCP | submit form | Paused by PulseMCP since 2026-09-03; they pick up the official registry automatically when they reopen |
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

Glama ingests the official MCP registry, so the listing may appear on its own.
Check <https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL> first.

1. Submit (skip if the page above already exists): open
   <https://glama.ai/mcp/servers>, click **Add MCP Server**, and fill in the
   GitHub repository URL, display name `OfficeCTRL`, and the canonical
   one-liner. Indexing runs license detection, a security scan, and a health
   test; most submissions pass within minutes.
2. Claim: sign in at <https://glama.ai/sign-in> with the `karlmoriaty` GitHub
   account, then open
   <https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL/admin>. Repo ownership
   grants access immediately; the admin page can edit the display name,
   description, categories, and listing README.
3. `glama.json` is only for organization-owned repositories, so this personal
   repo does not need one. Use **Sync Server** on the admin page after future
   releases.

## mcp.so

Skipped by decision: the submit page at <https://mcp.so/submit> only offers a
$39 one-time paid listing.

## PulseMCP

Submissions have been paused since 2026-09-03. <https://www.pulsemcp.com/submit>
currently reads "submissions and changes are temporarily paused" and tells
publishers to use the Official MCP Registry, which they pick up automatically
once the directory reopens. No action: just re-check later.

## awesome-mcp-servers

From `CONTRIBUTING.md` in `punkpeye/awesome-mcp-servers`:

- the server needs a public GitHub repository (satisfied);
- the PR must include a backlink to the Glama listing — either from the project
  website or a badge in the project `README.md` — noted in the PR description;
  backlinks are checked before merging;
- one server per line, alphabetical within the category, matching the existing
  format.

Only after the Glama listing is live:

1. Add a Glama section to the root `README.md` (the backlink the reviewers
   check):

   ```markdown
   ## Listed on Glama

   [![OfficeCTRL MCP server](https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL/badges/score.svg)](https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL)

   Browse the server's tools and quality score, or test it online with the
   [MCP Inspector](https://glama.ai/mcp/inspector).
   ```

2. Fork and branch:

   ```bash
   gh repo fork punkpeye/awesome-mcp-servers --clone --remote
   cd awesome-mcp-servers
   git checkout -b add-officectrl
   ```

3. In `README.md`, under `### 🏢 Workplace & Productivity` (after the
   `kadalcc/deck` line), insert:

   ```markdown
   - [karlmoriaty/OfficeCTRL](https://github.com/karlmoriaty/OfficeCTRL) [![karlmoriaty/OfficeCTRL MCP server](https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL/badges/score.svg)](https://glama.ai/mcp/servers/karlmoriaty/OfficeCTRL) #️⃣ 🏠 🪟 🐧 - Create, read, and edit Word, Excel, and PowerPoint from one self-contained binary with deterministic JSON, stable document DOM paths, built-in HTML/PNG rendering and formula evaluation.
   ```

   Legend, as of this writing: `#️⃣` C# codebase, `🏠` local service, `🪟`
   Windows, `🐧` Linux. Change the emoji set if the legend changes.

4. Commit and push:

   ```bash
   git add README.md
   git commit -m "Add OfficeCTRL (Office documents for AI agents)"
   git push -u origin add-officectrl
   ```

5. Open the PR:
   <https://github.com/punkpeye/awesome-mcp-servers/compare/main...karlmoriaty:add-officectrl?expand=1>

   - Title: `Add OfficeCTRL (Office documents for AI agents)`
   - Body: one paragraph on what the server does, the install line
     `npx -y @officectrl/officectrl mcp`, and the Glama backlink URL with a note
     that it lives in the project README.
