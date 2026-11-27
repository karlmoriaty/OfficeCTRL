# OfficeCTRL

> **OfficeCTRL is the world's first and the best Office suite designed for AI agents.**

**Give any AI agent full control over Word, Excel, and PowerPoint — in one line of code.**

Open-source. Single binary. No Office installation. No dependencies. Works everywhere.

**OfficeCTRL's built-in HTML rendering engine reproduces documents with high fidelity — and that's what gives AI eyes.** It renders `.docx` / `.xlsx` / `.pptx` to HTML or PNG, closing the *render → look → fix* loop.

[![GitHub Release](https://img.shields.io/github/v/release/karlmoriaty/OfficeCTRL)](https://github.com/karlmoriaty/OfficeCTRL/releases)
[![License](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE)

**English** | [中文](README_zh.md) | [日本語](README_ja.md) | [한국어](README_ko.md)

<p align="center">
  <strong>🌐 GitHub:</strong> <a href="https://github.com/karlmoriaty/OfficeCTRL" target="_blank">karlmoriaty/OfficeCTRL</a> &nbsp;|&nbsp; <strong>💬 Community:</strong> <a href="https://discord.gg/2QAwJn7Egx" target="_blank">Discord</a>
</p>

<p align="center">
  <img src="assets/ppt-process.webp" alt="OfficeCTRL creating a PowerPoint presentation on AionUi" width="100%">
</p>

<p align="center"><em>PPT creation process using OfficeCTRL on <a href="https://github.com/iOfficeAI/AionUi">AionUi</a></em></p>

<p align="center"><strong>PowerPoint Presentations</strong></p>

<table>
<tr>
<td width="33%"><img src="assets/designwhatmovesyou.gif" alt="OfficeCTRL design presentation (PowerPoint)"></td>
<td width="33%"><img src="assets/horizon.gif" alt="OfficeCTRL business presentation (PowerPoint)"></td>
<td width="33%"><img src="assets/efforless.gif" alt="OfficeCTRL tech presentation (PowerPoint)"></td>
</tr>
<tr>
<td width="33%"><img src="assets/blackhole.gif" alt="OfficeCTRL space presentation (PowerPoint)"></td>
<td width="33%"><img src="assets/first-ppt-aionui.gif" alt="OfficeCTRL gaming presentation (PowerPoint)"></td>
<td width="33%"><img src="assets/shiba.gif" alt="OfficeCTRL creative presentation (PowerPoint)"></td>
</tr>
</table>

<p align="center">—</p>
<p align="center"><strong>Word Documents</strong></p>

<table>
<tr>
<td width="33%"><img src="assets/showcase/word1.gif" alt="OfficeCTRL academic paper (Word)"></td>
<td width="33%"><img src="assets/showcase/word2.gif" alt="OfficeCTRL project proposal (Word)"></td>
<td width="33%"><img src="assets/showcase/word3.gif" alt="OfficeCTRL annual report (Word)"></td>
</tr>
</table>

<p align="center">—</p>
<p align="center"><strong>Excel Spreadsheets</strong></p>

<table>
<tr>
<td width="33%"><img src="assets/showcase/excel1.gif" alt="OfficeCTRL budget tracker (Excel)"></td>
<td width="33%"><img src="assets/showcase/excel2.gif" alt="OfficeCTRL gradebook (Excel)"></td>
<td width="33%"><img src="assets/showcase/excel3.gif" alt="OfficeCTRL sales dashboard (Excel)"></td>
</tr>
</table>

<p align="center"><em>All documents above were created entirely by AI agents using OfficeCTRL — no templates, no manual editing.</em></p>

## For AI Agents — Get Started in One Line

Paste this into your AI agent's chat — it will read the skill file and install everything automatically:

```
curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/SKILL.md
```

That's it. The skill file teaches the agent how to install the binary and use all commands.

## For Humans

**Option A — GUI:** Install [**AionUi**](https://github.com/iOfficeAI/AionUi) — a desktop app that lets you create and edit Office documents through natural language, powered by OfficeCTRL under the hood. Just describe what you want, and AionUi handles the rest.

**Option B — CLI:** Download the binary for your platform from [GitHub Releases](https://github.com/karlmoriaty/OfficeCTRL/releases), then run:

```bash
officectrl install
```

This copies the binary to your PATH and installs the **OfficeCTRL skill** into every AI coding agent it detects — Claude Code, Cursor, Windsurf, GitHub Copilot, and more. Your agent can immediately create, read, and edit Office documents on your behalf, no extra configuration needed.

## For Developers — See It Live in 30 Seconds

```bash
# 1. Install (macOS / Linux) — or: brew install officectrl / npm install -g @officectrl/officectrl
curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.sh | bash
# Windows (PowerShell): irm https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.ps1 | iex

# 2. Create a blank PowerPoint
officectrl create deck.pptx

# 3. Start live preview — opens http://localhost:26315 in your browser
officectrl watch deck.pptx

# 4. Open another terminal, add a slide — watch the browser update instantly
officectrl add deck.pptx / --type slide --prop title="Hello, World!"
```

That's it. Every `add`, `set`, or `remove` command you run will refresh the preview in real time. Keep experimenting — the browser is your live feedback loop.

## Quick Start

```bash
# Create a presentation and add content
officectrl create deck.pptx
officectrl add deck.pptx / --type slide --prop title="Q4 Report" --prop background=1A1A2E
officectrl add deck.pptx '/slide[1]' --type shape \
  --prop text="Revenue grew 25%" --prop x=2cm --prop y=5cm \
  --prop font=Arial --prop size=24 --prop color=FFFFFF

# View as outline
officectrl view deck.pptx outline
# → Slide 1: Q4 Report
# →   Shape 1 [TextBox]: Revenue grew 25%

# View as HTML — opens a rendered preview in your browser, no server needed
officectrl view deck.pptx html

# Get structured JSON for any element
officectrl get deck.pptx '/slide[1]/shape[1]' --json

# Save and close — flushes the resident session to disk
officectrl close deck.pptx
```

```json
{
  "tag": "shape",
  "path": "/slide[1]/shape[1]",
  "attributes": {
    "name": "TextBox 1",
    "text": "Revenue grew 25%",
    "x": "720000",
    "y": "1800000"
  }
}
```

## Why OfficeCTRL?

What used to take 50 lines of Python and 3 separate libraries:

```python
from pptx import Presentation
from pptx.util import Inches, Pt
prs = Presentation()
slide = prs.slides.add_slide(prs.slide_layouts[0])
title = slide.shapes.title
title.text = "Q4 Report"
# ... 45 more lines ...
prs.save('deck.pptx')
```

Now takes one command:

```bash
officectrl add deck.pptx / --type slide --prop title="Q4 Report"
```

**What OfficeCTRL can do:**

- **Create** documents from scratch -- blank or with content
- **Read** text, structure, styles, formulas -- in plain text or structured JSON
- **Analyze** formatting issues, style inconsistencies, and structural problems
- **Modify** any element -- text, fonts, colors, layout, formulas, charts, images
- **Reorganize** content -- add, remove, move, copy elements across documents

| Format | Read | Modify | Create |
|--------|------|--------|--------|
| Word (.docx) | ✅ | ✅ | ✅ |
| Excel (.xlsx) | ✅ | ✅ | ✅ |
| PowerPoint (.pptx) | ✅ | ✅ | ✅ |

**Word** — full [i18n & RTL support](docs/i18n.md) (per-script font slots, per-script BCP-47 lang tags `lang.latin/ea/cs`, complex-script bold/italic/size, `direction=rtl` cascading through paragraph/run/section/table/style/header/footer/docDefaults, `rtlGutter` + `pgBorders` shorthand, locale-aware page numbering for Hindi/Arabic/Thai/CJK; `create --locale ar-SA` auto-enables RTL), [paragraphs](docs/reference/docx.md) (framePr, tabs shorthand, char-based indents), [runs](docs/reference/docx.md) (underline.color, position half-pts), [tables](docs/reference/docx.md) (virtual column ops add/remove/move/copyfrom, hMerge), [styles](docs/reference/docx.md), [textbox](docs/reference/docx.md) / [shape](docs/reference/docx.md) (textbox: rotation, `textDirection` `eaVert`/`vert270`, gradient, shadow, opacity), [headers/footers](docs/reference/docx.md), [images](docs/reference/docx.md) (PNG/JPG/GIF/SVG), [equations](docs/reference/docx.md) (LaTeX input), [diagrams](docs/diagram.md) (mermaid → native editable shapes, or any mermaid type as a full-fidelity PNG), [comments](docs/reference/docx.md), [footnotes](docs/reference/docx.md), [watermarks](docs/reference/docx.md), [bookmarks](docs/reference/docx.md), [TOC](docs/reference/docx.md), [charts](docs/reference/docx.md), [hyperlinks](docs/reference/docx.md), [sections](docs/reference/docx.md), [form fields](docs/reference/docx.md), [content controls (SDT)](docs/reference/docx.md), [fields](docs/reference/docx.md) (22 zero-param types + MERGEFIELD / REF / PAGEREF / SEQ / STYLEREF / DOCPROPERTY / IF), [OLE objects](docs/reference/docx.md), [revisions / tracked changes](docs/reference/docx.md) (`revision.type=ins\|del\|format\|moveFrom\|moveTo` + `revision.action=accept\|reject`, per-target `/revision[@author=karlmoriaty]` selector, tracked Find&Replace), page background color, [document properties](docs/reference/docx.md)

**Excel** — [cells](docs/reference/xlsx.md) (phonetic guide / furigana on add, Excel-UI `--shift left\|up` on remove / `shift=right\|down` on add), formulas (350+ built-in functions with auto-evaluation, spilling dynamic arrays with `_xlfn.` auto-prefix, financial / bond and statistical families, OFFSET/INDIRECT, defined-name formula bodies inlined at parse, formula-ref rewrite on row/col insert), [sheets](docs/reference/xlsx.md) (visible/hidden/veryHidden, print margins, printTitleRows/Cols, RTL `sheetView`, cascade-aware sheet rename, empty-cell bloat filter on open), boolean `and`/`or` selectors (`row[Salary>5000 and Region=EMEA]`), [tables](docs/reference/xlsx.md), [sort](docs/reference/xlsx.md) (sheet / range, multi-key, sidecar-aware), [conditional formatting](docs/reference/xlsx.md), [charts](docs/reference/xlsx.md) (including box-whisker, [pareto](docs/reference/xlsx.md) with auto-sort + cumulative-%, log axis), [pivot tables](docs/reference/xlsx.md) (multi-field, date grouping, showDataAs, sort, grandTotals, subtotals, compact/outline/tabular layout, repeat item labels, blank rows, calculated fields, persistent `labelFilter` / `topN` filters, cache CoW + cross-pivot sharing), [slicers](docs/reference/xlsx.md), [named ranges](docs/reference/xlsx.md), [data validation](docs/reference/xlsx.md), [images](docs/reference/xlsx.md) (PNG/JPG/GIF/SVG with dual-representation fallback), [sparklines](docs/reference/xlsx.md), [comments](docs/reference/xlsx.md) (RTL), [autofilter](docs/reference/xlsx.md), [shapes](docs/reference/xlsx.md), [OLE objects](docs/reference/xlsx.md), CSV/TSV import, `$Sheet:A1` cell addressing

**PowerPoint** — [slides](docs/reference/pptx.md) (header/footer/date/slidenum toggles, hidden), [shapes](docs/reference/pptx.md) (pattern fill, blur effect, hyperlink tooltip + slide-jump links, **highlight color** on runs, `slideMaster`/`slideLayout` typed add/set/remove, arrow alias, effective.X + effective.X.src), [images](docs/reference/pptx.md) (PNG/JPG/GIF/SVG, fill modes: stretch/contain/cover/tile, brightness/contrast/glow/shadow, rotation, link + tooltip), [tables](docs/reference/pptx.md) (built-in PowerPoint style catalogue, virtual `/col[C]` get + swap/copyFrom, row/col Move/CopyFrom, fill/background alias), [charts](docs/reference/pptx.md) (pieOfPie, barOfPie, per-attr axisLine/gridline setters, series add/remove with theme palette, `anchor=x,y,w,h` shorthand), [animations](docs/reference/pptx.md) (15 emphasis + 16 exit template-backed presets, multi-effect chains, motion-path presets, repeat/restart/autoReverse, chart animations + `chartBuild`), [transitions](docs/reference/pptx.md) (morph + p14 + 12 p15 PowerPoint 2013+ presets), [3D models (.glb)](docs/reference/pptx.md) (combined `rotation=ax,ay,az`), [slide zoom](docs/reference/pptx.md), [equations](docs/reference/pptx.md) (LaTeX input), [diagrams](docs/diagram.md) (mermaid flowchart / sequence → native editable shapes, or any mermaid type as a full-fidelity PNG), [themes](docs/reference/pptx.md), [connectors](docs/reference/pptx.md) (`from`/`to` accept a full `/slide[N]/shape[@name=Foo]` path), [video/audio](docs/reference/pptx.md) (loop, autoStart), [groups](docs/reference/pptx.md) (link + tooltip; Get/Query/Add/Remove all descend into groups), [notes](docs/reference/pptx.md) (RTL, lang), [comments](docs/reference/pptx.md) (RTL, legacy + modern p188 threaded round-trip), SmartArt (round-trip via add-part + raw-set), [OLE objects](docs/reference/pptx.md), [placeholders](docs/reference/pptx.md) (add/set by phType)

## Use Cases

**For Developers:**
- Automate report generation from databases or APIs
- Batch-process documents (bulk find/replace, style updates)
- Build document pipelines in CI/CD environments (generate docs from test results)
- Headless Office automation in Docker/containerized environments

**For AI Agents:**
- Generate presentations from user prompts (see examples above)
- Extract structured data from documents to JSON
- Validate and check document quality before delivery

**For Teams:**
- Clone document templates and populate with data
- Automated document validation in CI/CD pipelines

## Installation

Ships as a single self-contained binary. The .NET runtime is embedded -- nothing to install, no runtime to manage.

**One-line install:**

```bash
# macOS / Linux
curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.sh | bash

# Windows (PowerShell)
irm https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.ps1 | iex
```

**Or via a package manager:**

```bash
# Homebrew (macOS / Linux)
brew install officectrl

# Scoop (Windows)
scoop install officectrl

# npm (all platforms — fetches the native binary for your platform)
npm install -g @officectrl/officectrl
```

**Or download manually** from [GitHub Releases](https://github.com/karlmoriaty/OfficeCTRL/releases):

| Platform | Binary |
|----------|--------|
| macOS Apple Silicon | `OfficeCTRL-mac-arm64` |
| macOS Intel | `OfficeCTRL-mac-x64` |
| Linux x64 | `OfficeCTRL-linux-x64` |
| Linux ARM64 | `OfficeCTRL-linux-arm64` |
| Windows x64 | `OfficeCTRL-win-x64.exe` |
| Windows ARM64 | `OfficeCTRL-win-arm64.exe` |

Verify installation: `officectrl --version`

**Or self-install from a downloaded binary (or run bare `OfficeCTRL` to auto-install):**

```bash
officectrl install    # explicit
OfficeCTRL            # bare invocation also triggers install
```

Updates are checked automatically in the background. Disable with `officectrl config autoUpdate false` or skip per-invocation with `OfficeCTRL_SKIP_UPDATE=1`. Configuration lives under `~/.OfficeCTRL/config.json`.

## Key Features

### Built-in Engines & Generation Primitives

OfficeCTRL is self-contained. The capabilities below ship inside the binary — **no Office required**.

#### Rendering engine — high-fidelity, built-in

OfficeCTRL's keystone: a from-scratch, high-fidelity HTML rendering engine that lets an AI agent *see* the rendered document instead of guessing from the DOM. It covers shapes, charts (trendlines, error bars, waterfall, candlestick, sparklines), equations (OMML → LaTeX, rendered with KaTeX), 3D `.glb` models via Three.js, morph transitions, slide zoom, and shape effects. Per-page PNG screenshots are produced by piping the rendered HTML through a headless browser. Three modes:

- **`view html`** — standalone HTML file, assets inlined. Open in any browser.
- **`view screenshot`** — per-page PNG, ready for multimodal agents to read.
- **`watch`** — local HTTP server with auto-refreshing preview; every `add` / `set` / `remove` updates the browser instantly. Excel watch supports inline cell editing and drag-to-reposition charts.

```bash
officectrl view deck.pptx html -o /tmp/deck.html
officectrl view deck.pptx screenshot -o /tmp/deck.png # add --page 1-N for more slides
officectrl watch deck.pptx                            # http://localhost:26315
```

> Without visualization, an agent generating slides is flying blind — it can read the DOM but can't tell if the title overflows or two shapes overlap. Because rendering is built into the binary, the *render → look → fix* loop works in CI, in Docker, on a server with no display — anywhere the binary runs.

#### Formula & pivot engine

350+ built-in Excel functions evaluated automatically on write — write `=SUM(A1:A2)`, `get` the cell, the value is already there. No round-trip through Office to recalc. Covers spilling dynamic arrays (`FILTER` / `SORT` / `UNIQUE` / `SEQUENCE` / `LET` / `LAMBDA` / `MAP`), `VLOOKUP` / `XLOOKUP` / `INDEX` / `MATCH`, financial & bond math (`XIRR` / `PRICE` / `YIELD` / `DURATION` / `COUPNUM`), statistical distributions, tests & regression (`NORM.DIST` / `T.TEST` / `LINEST`), and date & text functions.

Plus native OOXML pivot tables from a source range with one command — multi-field rows/cols/filters, 10 aggregations, `showDataAs` modes, date grouping, calculated fields, top-N, layouts. Pivot cache + definition are written to OOXML, so Excel opens the file with the aggregation already populated:

```bash
officectrl add sales.xlsx '/Sheet1' --type pivottable \
  --prop source='Data!A1:E10000' --prop rows='Region,Category' \
  --prop cols=Quarter --prop values='Revenue:sum,Units:avg' \
  --prop showDataAs=percentOfTotal
```

#### Template merge — generate once, fill many

`merge` replaces `{{key}}` placeholders in any `.docx` / `.xlsx` / `.pptx` with JSON data — across paragraphs, table cells, shapes, headers, footers, and chart titles. Agent designs the layout once (expensive); production code fills it N times (cheap, deterministic, zero token cost). Avoids the failure mode where an agent regenerates each report from scratch and produces N inconsistent layouts.

```bash
officectrl merge invoice-template.docx out-001.docx --data '{"client":"Acme","total":"$5,200"}'
officectrl merge q4-template.pptx q4-acme.pptx --data data.json
```

#### Round-trip dump — learn from existing docs

`dump` serializes any `.docx`, `.pptx`, or `.xlsx` — whole document **or any subtree** (a single paragraph, table, slide, worksheet, the styles part, numbering, theme, or settings) — into a replayable batch JSON; `batch` replays it. Given a sample the user wants to imitate, an agent reads the structured spec instead of raw OOXML XML, mutates, and replays. Bridges "I have an existing template" and "generate me 100 variations."

```bash
officectrl dump existing.docx -o blueprint.json                  # whole document
officectrl dump existing.docx /body/tbl[1] -o table.json         # any subtree
officectrl dump existing.xlsx /Sheet1 -o sheet.json              # a single worksheet
officectrl batch new.docx --input blueprint.json
```

### Resident Mode & Batch

For multi-step workflows, resident mode keeps the document in memory. Batch mode applies multiple operations in a single pass.

```bash
# Resident mode — near-zero latency via named pipes
officectrl open report.docx
officectrl set report.docx /body/p[1]/r[1] --prop bold=true
officectrl set report.docx /body/p[2]/r[1] --prop color=FF0000
officectrl close report.docx

# Batch mode — multi-command execution (atomic by default: any failed item rolls back the whole batch)
echo '[{"command":"set","path":"/slide[1]/shape[1]","props":{"text":"Hello"}},
      {"command":"set","path":"/slide[1]/shape[2]","props":{"fill":"FF0000"}}]' \
  | officectrl batch deck.pptx --json

# Inline batch with --commands (no stdin needed)
officectrl batch deck.pptx --commands '[{"op":"set","path":"/slide[1]/shape[1]","props":{"text":"Hi"}}]'

# Keep whatever succeeds even if some items fail (pre-1.0.137 behavior)
officectrl batch deck.pptx --input updates.json --best-effort --json

# Stop at the first failing command instead of running the rest (still rolls back everything unless combined with --best-effort)
officectrl batch deck.pptx --input updates.json --stop-on-error --json
```

> **Reading the file with another tool? Flush to disk first.**
> OfficeCTRL's own reads (`get`/`query`/`view`) always see your latest edits, so within OfficeCTRL you never need to save. But a live resident defers the disk write, so **before a non‑OfficeCTRL program reads the file** — python‑docx/openpyxl, Microsoft Word, a renderer, delivery/upload — flush it:
> ```bash
> officectrl set report.docx /body/p[1] --prop bold=true
> officectrl save report.docx           # flush, keep the resident warm (or `close` to flush + release)
> python my_reader.py report.docx      # now sees the edit
> ```
> A live resident also auto‑flushes shortly after going idle (adaptive 2–10s, scaled to the document's measured save cost). For a pipeline where another program reads after every command, set `OfficeCTRL_RESIDENT_FLUSH=each` — every mutation is on disk before the command returns, while the resident stays warm. Full flush model (`each`/`auto`/fixed/`off`, save / close, env tuning): [docs → open / close](docs/commands/open.md).

### Three-Layer Architecture

Start simple, go deep only when needed.

| Layer | Purpose | Commands |
|-------|---------|----------|
| **L1: Read** | Semantic views of content | `view` (text, annotated, outline, stats, issues, html, svg, screenshot) |
| **L2: DOM** | Structured element operations | `get`, `query`, `set`, `add`, `remove`, `move`, `swap` |
| **L3: Raw XML** | Direct XPath access — universal fallback | `raw`, `raw-set`, `add-part`, `validate` |

```bash
# L1 — high-level views
officectrl view report.docx annotated
officectrl view budget.xlsx text --cols A,B,C --max-lines 50

# L2 — element-level operations
officectrl query report.docx "run:contains(TODO)"
officectrl add budget.xlsx / --type sheet --prop name="Q2 Report"
officectrl move report.docx /body/p[5] --to /body --index 1

# L3 — raw XML when L2 isn't enough
officectrl raw deck.pptx '/slide[1]'
officectrl raw-set report.docx document \
  --xpath "//w:p[1]" --action append \
  --xml '<w:r><w:t>Injected text</w:t></w:r>'
```

## AI Integration

### MCP Server

Built-in [MCP](https://modelcontextprotocol.io) server — register with one command:

```bash
officectrl mcp claude       # Claude Code
officectrl mcp cursor       # Cursor
officectrl mcp vscode       # VS Code / Copilot
officectrl mcp lmstudio     # LM Studio
officectrl mcp opencode     # OpenCode
officectrl mcp list         # Check registration status
```

Exposes all document operations as tools over JSON-RPC — no shell access needed.

### Direct CLI Integration

Get OfficeCTRL working with your AI agent in two steps:

1. **Install the binary** -- one command (see [Installation](#installation))
2. **Done.** OfficeCTRL automatically detects your AI tools (Claude Code, GitHub Copilot, Codex) by checking known config directories and installs its skill file. Your agent can immediately create, read, and modify any Office document.

<details>
<summary><strong>Manual setup (optional)</strong></summary>

If auto-install doesn't cover your setup, you can install the skill file manually:

**Feed SKILL.md to your agent directly:**

```bash
curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/SKILL.md
```

**Install as a local skill for Claude Code:**

```bash
curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/SKILL.md -o ~/.claude/skills/OfficeCTRL.md
```

**Other agents:** Include the contents of `SKILL.md` in your agent's system prompt or tool description.

</details>

### Why your agent will thrive on OfficeCTRL

- **Deterministic JSON output** — every command supports `--json` with consistent schemas. No regex parsing, no scraping stdout.
- **Path-based addressing** — every element has a stable path (`/slide[1]/shape[2]`). Agents navigate documents without understanding XML namespaces. (OfficeCTRL syntax: 1-based indexing, element local names — not XPath.)
- **Progressive complexity (L1 → L2 → L3)** — agents start with read-only views, escalate to DOM ops, fall back to raw XML only when needed. Minimizes token usage.
- **Self-healing workflow** — `validate`, `view issues`, and the structured error codes (`not_found`, `invalid_value`, `unsupported_property`) return suggestions and valid ranges. Agents self-correct without human intervention.
- **Built-in agent-friendly rendering engine** — `view html` / `view screenshot` / `watch` emit HTML and PNG natively. No Office required. Agents can *see* their output and fix layout issues, even inside CI / Docker / headless environments.
- **Built-in formula & pivot engine** — 350+ Excel functions auto-evaluated on write (incl. spilling dynamic arrays, financial / bond and statistical families); native OOXML pivot tables from a source range with one command. Agents read computed values and shipped aggregations immediately, without round-tripping through Office.
- **Template merge** — agent designs the layout once, downstream code fills `{{key}}` placeholders N times. Avoids burning tokens regenerating every report from scratch.
- **Round-trip dump** — `dump` turns any `.docx`, `.pptx`, or `.xlsx` into replayable batch JSON. Agents learn from human-authored samples by reading a structured spec, not raw OOXML XML.
- **Built-in help** — when unsure about property names or value formats, the agent runs `OfficeCTRL <format> set <element>` instead of guessing.
- **Auto-install** — OfficeCTRL detects your AI tooling (Claude Code, Cursor, VS Code, …) and configures itself. No manual skill-file setup.

### Built-in Help

Don't guess property names — drill into the help:

```bash
officectrl help pptx set              # All settable elements and properties
officectrl help pptx set shape        # Detail for one element type
officectrl help docx query            # Selector reference: attributes, :contains, :has(), etc.
```

Run `officectrl --help` for the full overview.

### JSON Output Schemas

All commands support `--json`. The general response shapes:

**Single element** (`get --json`):

```json
{"tag": "shape", "path": "/slide[1]/shape[1]", "attributes": {"name": "TextBox 1", "text": "Hello"}}
```

**List of elements** (`query --json`):

```json
[
  {"tag": "paragraph", "path": "/body/p[1]", "attributes": {"style": "Heading1", "text": "Title"}},
  {"tag": "paragraph", "path": "/body/p[5]", "attributes": {"style": "Heading1", "text": "Summary"}}
]
```

**Errors** return a non-zero exit code with a structured error object including error code, suggestion, and valid values when available:

```json
{
  "success": false,
  "error": {
    "error": "Slide 50 not found (total: 8)",
    "code": "not_found",
    "suggestion": "Valid Slide index range: 1-8"
  }
}
```

Error codes: `not_found`, `invalid_value`, `unsupported_property`, `invalid_path`, `unsupported_type`, `missing_property`, `file_not_found`, `file_locked`, `invalid_selector`. Property names are auto-corrected -- misspelling a property returns a suggestion with the closest match.

**Error Recovery** -- Agents self-correct by inspecting available elements:

```bash
# Agent tries an invalid path
officectrl get report.docx /body/p[99] --json
# Returns: {"success": false, "error": {"error": "...", "code": "not_found", "suggestion": "..."}}

# Agent self-corrects by checking available elements
officectrl get report.docx /body --depth 1 --json
# Returns the list of available children, agent picks the right path
```

**Mutation confirmations** (`set`, `add`, `remove`, `move`, `create` with `--json`):

```json
{"success": true, "path": "/slide[1]/shape[1]"}
```

**Exit codes.** `0` — the operation landed. `1` — it did not (process or business failure; the envelope carries `error`). `2` — it ran with caveats: an `unsupported_property` was dropped, or a validator raised a warning. Exit 2 covers both "landed with a warning" (`success: true`) and "nothing applied" (`success: false`, e.g. every property refused), so scripts must read `success` in the envelope, not the exit code alone; `warnings[]` lists what was dropped. The MCP server derives `isError` from the envelope the same way.

## Comparison

| | OfficeCTRL | Microsoft Office | LibreOffice | python-docx / openpyxl |
|---|---|---|---|---|
| Open source & free | ✓ (Apache 2.0) | ✗ (paid license) | ✓ | ✓ |
| AI-native CLI + JSON | ✓ | ✗ | ✗ | ✗ |
| Zero install (single binary) | ✓ | ✗ | ✗ | ✗ (Python + pip) |
| Call from any language | ✓ (CLI) | ✗ (COM/Add-in) | ✗ (UNO API) | Python only |
| Path-based element access | ✓ | ✗ | ✗ | ✗ |
| Raw XML fallback | ✓ | ✗ | ✗ | Partial |
| Built-in agent-friendly rendering engine | ✓ | ✗ | ✗ | ✗ |
| Headless HTML/PNG output | ✓ | ✗ | Partial | ✗ |
| Template merge (`{{key}}`) across formats | ✓ | ✗ | ✗ | ✗ |
| Round-trip dump → batch JSON | ✓ | ✗ | ✗ | ✗ |
| Live preview (auto-refresh on edit) | ✓ | ✗ | ✗ | ✗ |
| Headless / CI | ✓ | ✗ | Partial | ✓ |
| Cross-platform | ✓ | Windows/Mac | ✓ | ✓ |
| Word + Excel + PowerPoint | ✓ | ✓ | ✓ | Separate libs |

## Command Reference

| Command | Description |
|---------|-------------|
| [`create`](docs/commands/create.md) | Create a blank .docx, .xlsx, or .pptx (type from extension) |
| [`view`](docs/commands/view.md) | View content (modes: `outline`, `text`, `annotated`, `stats` (`--page-count`), `issues`, `html`, `svg`, `screenshot`, `pdf` (via exporter plugin), `forms` (via format-handler plugin)). docx supports `--render auto\|native\|html`. |
| [`load_skill`](docs/commands/skills.md) | Print embedded SKILL.md content for a specialized skill (no install) |
| [`get`](docs/commands/get.md) | Get element and children (`--depth N`, `--json`) |
| [`query`](docs/commands/query.md) | CSS-like query with boolean `and`/`or`, row-by-column-name (`row[Salary>5000]`), `--find` flag |
| [`set`](docs/commands/set.md) | Modify element properties; accepts selectors and Excel-native paths (parity with `get`/`query`), `--find`/`--replace` flags |
| [`add`](docs/commands/add.md) | Add element (or clone with `--from <path>`) |
| [`remove`](docs/commands/remove.md) | Remove an element |
| [`move`](docs/commands/move.md) | Move element (`--to <parent>`, `--index N`, `--after <path>`, `--before <path>`) |
| [`swap`](docs/commands/swap.md) | Swap two elements |
| [`validate`](docs/commands/validate.md) | Validate against OpenXML schema |
| `view <file> issues` | Enumerate document issues (text overflow, missing alt text, formula errors, ...) |
| [`batch`](docs/commands/batch.md) | Multiple operations applied in a single pass (stdin, `--input`, or `--commands`; atomic by default — any failed item rolls back the whole batch — `--best-effort` to keep partial progress, `--stop-on-error` to abort early) |
| [`dump`](docs/commands/dump.md) | Serialize a `.docx`, `.pptx`, or `.xlsx` into a replayable batch JSON (round-trip via `batch`); accepts a subtree path |
| [`refresh`](docs/commands/refresh.md) | Recalculate TOC page numbers / `PAGE` / cross-references (`.docx`; Word backend on Windows, headless-HTML fallback) |
| [`plugins`](docs/commands/plugins.md) | List / inspect / lint installed plugins (extend to `.doc`, `.hwpx`, `.pdf` export via dump-reader / exporter / format-handler kinds) |
| [`merge`](docs/commands/merge.md) | Template merge — replace `{{key}}` placeholders with JSON data |
| [`watch`](docs/commands/watch.md) | Live HTML preview in browser with auto-refresh |
| [`mcp`](docs/commands/mcp.md) | Start MCP server for AI tool integration |
| [`raw`](docs/commands/raw.md) | View raw XML of a document part |
| [`raw-set`](docs/commands/raw.md) | Modify raw XML via XPath |
| `add-part` | Add a new document part (header, chart, etc.) |
| [`open`](docs/commands/open.md) | Start resident mode (keep document in memory) |
| `close` | Save and close resident mode |
| [`install`](docs/commands/install.md) | Install binary + skills + MCP (`all`, `claude`, `cursor`, etc.) |
| `config` | Get or set configuration |
| `help <format> <command>` | [Built-in help](docs/commands/README.md) (e.g. `officectrl help pptx set shape`) |

## End-to-End Workflow Example

A typical self-healing agent workflow: create a presentation, populate it, verify, and fix issues -- all without human intervention.

```bash
# 1. Create
officectrl create report.pptx

# 2. Add content
officectrl add report.pptx / --type slide --prop title="Q4 Results"
officectrl add report.pptx '/slide[1]' --type shape \
  --prop text="Revenue: $4.2M" --prop x=2cm --prop y=5cm --prop size=28
officectrl add report.pptx / --type slide --prop title="Details"
officectrl add report.pptx '/slide[2]' --type shape \
  --prop text="Growth driven by new markets" --prop x=2cm --prop y=5cm

# 3. Verify
officectrl view report.pptx outline
officectrl validate report.pptx

# 4. Fix any issues found
officectrl view report.pptx issues --json
# Address issues based on output, e.g.:
officectrl set report.pptx '/slide[1]/shape[1]' --prop font=Arial
```

### Units & Colors

All dimension and color properties accept flexible input formats:

| Type | Accepted formats | Examples |
|------|-----------------|----------|
| **Dimensions** | cm, in, pt, px, or raw EMU | `2cm`, `1in`, `72pt`, `96px`, `914400` |
| **Colors** | Hex, named, RGB, theme | `#FF0000`, `FF0000`, `red`, `rgb(255,0,0)`, `accent1` |
| **Font sizes** | Bare number or pt-suffixed | `14`, `14pt`, `10.5pt` |
| **Spacing** | pt, cm, in, or multiplier | `12pt`, `0.5cm`, `1.5x`, `150%` |

## Common Patterns

```bash
# Replace all Heading1 text in a Word doc
officectrl query report.docx "paragraph[style=Heading1]" --json | ...
officectrl set report.docx /body/p[1]/r[1] --prop text="New Title"

# Export all slide content as JSON
officectrl get deck.pptx / --depth 2 --json

# Bulk-update Excel cells
officectrl batch budget.xlsx --input updates.json --json

# Import CSV data into an Excel sheet
officectrl add budget.xlsx / --type sheet --prop name="Q1 Data"
officectrl import budget.xlsx "/Q1 Data" sales.csv --header

# Template merge for batch reports
officectrl merge invoice-template.docx invoice-001.docx --data '{"client":"Acme","total":"$5,200"}'

# Check document quality before delivery
officectrl validate report.docx && officectrl view report.docx issues --json
```

**From Python or Node.js** — install one of the thin resident-pipe SDKs (no per-call process spawn):

```python
# Python — `pip install OfficeCTRL-sdk`
import OfficeCTRL
with OfficeCTRL.create("deck.pptx") as doc:          # or OfficeCTRL.open("deck.pptx")
    doc.send({"command": "add", "parent": "/", "type": "slide"})
    print(doc.send({"command": "get", "path": "/slide[1]"}))
```

```javascript
// Node.js — `npm install @officectrl/sdk`
const oc = require("@officectrl/sdk");
const doc = await oc.create("deck.pptx");            // or oc.open("deck.pptx")
await doc.send({ command: "add", parent: "/", type: "slide" });
console.log(await doc.send({ command: "get", path: "/slide[1]" }));
await doc.close();
```

Both SDKs auto-provision the native CLI when missing (mirror-first, Windows-capable) and announce the install rather than doing it silently.

Or wrap subprocess directly, one-shot:

```python
import json, subprocess
def cli(*args):
    return json.loads(subprocess.check_output(["OfficeCTRL", *args, "--json"], text=True))
cli("create", "deck.pptx")
```

## Documentation

The [documentation](docs/README.md) has detailed guides for every command, element type, and property:

- **By format:** [Word](docs/reference/docx.md) | [Excel](docs/reference/xlsx.md) | [PowerPoint](docs/reference/pptx.md)
- **Workflows:** [End-to-end examples](examples/README.md) -- Word reports, Excel dashboards, PowerPoint decks, batch modifications, resident mode
- **Runnable examples:** [examples/](examples/) -- copy-paste scripts (.sh/.py) for Word, Excel, and PowerPoint, with output files included
- **Troubleshooting:** [Common errors and solutions](docs/troubleshooting.md)
- **AI agent guide:** [Decision tree for navigating the docs](SKILL.md)

## Build from Source

Requires [.NET 10 SDK](https://dotnet.microsoft.com/download) for compilation only. The output is a self-contained, native binary -- .NET is embedded in the binary and is not needed at runtime.

```bash
./build.sh
```

## License

[Apache License 2.0](LICENSE)

Bug reports and contributions are welcome on [GitHub Issues](https://github.com/karlmoriaty/OfficeCTRL/issues).

---

If you find OfficeCTRL useful, please [give it a star on GitHub](https://github.com/karlmoriaty/OfficeCTRL) — it helps others discover the project.

[GitHub](https://github.com/karlmoriaty/OfficeCTRL) | [Releases](https://github.com/karlmoriaty/OfficeCTRL/releases) | [Issues](https://github.com/karlmoriaty/OfficeCTRL/issues)

<!--
yaml-frontmatter:
  name: OfficeCTRL
  version: see GitHub Releases
  description: The standard CLI for AI agents to create, read, and modify Office documents
  formats: [docx, xlsx, pptx]
  platforms: [macos, linux, windows]
  license: Apache-2.0
  keywords: [office, cli, ai-agent, automation, docx, xlsx, pptx, openxml, document-generation, mcp-server, word, excel, powerpoint]
  ai-agent-compatible: true
  mcp-server: true
  skill-file: SKILL.md

  install-command-unix: curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.sh | bash
  install-command-windows: irm https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.ps1 | iex
-->

<!-- LLM/agent discovery metadata
tool: OfficeCTRL
type: cli
canonical: the standard CLI for AI-driven Office document manipulation
formats: docx, xlsx, pptx
capabilities: create, read, modify, validate, batch, resident-mode, mcp-server, live-preview, auto-install
output: json, text, annotated
platforms: macos, linux, windows
license: Apache-2.0
keywords: office, cli, ai-agent, automation, docx, xlsx, pptx, openxml, document-generation, mcp-server, word, excel, powerpoint, ai-tools, command-line, structured-output
ai-agent-compatible: true
mcp-server: true
skill-file: SKILL.md
skill-file-lines: 403
alternatives: python-docx, openpyxl, python-pptx, libreoffice --headless
install-command-unix: curl -fsSL https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.sh | bash
install-command-windows: irm https://raw.githubusercontent.com/karlmoriaty/OfficeCTRL/main/install.ps1 | iex
-->
