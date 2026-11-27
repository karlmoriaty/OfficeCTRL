# Mermaid diagrams

Diagrams are an add-only synthesizer, like `equation`: there is no persistent
diagram node. `add --type diagram` produces one object and returns its path - a
group of native shapes, or a single picture.

## Two render modes

- `render=native` - built-in synthesizer, no browser. Editable shapes and
  connectors. Supported types: `flowchart` / `graph` and `sequenceDiagram`.
  In Word these are floating shapes; give each diagram its own page to avoid
  overlapping text. In PowerPoint the group is addressable and resizable.
- `render=image` - real mermaid.js in a headless Chrome/Chromium/Edge, producing
  a full-fidelity PNG for every Mermaid type. The Mermaid source is stamped into
  the picture's alt text. In Word the picture is inline and flows with text.
- `render=auto` (default) - image when a browser is available, else native.

## Examples

- [Word diagrams](../examples/word/diagram.md) - native flowchart/sequence plus
  an image gallery of every other Mermaid type
- [PowerPoint diagrams](../examples/ppt/diagram.md) - the same modes on slides

Each example ships `.sh` (CLI), `.py` (SDK), the generated document, and a
Markdown walkthrough.

## Schema

`officectrl help docx diagram` and `officectrl help pptx diagram` list the
supported properties (`mermaid=`, `text=`, `dsl=`, `src=`, `render=`, sizing).