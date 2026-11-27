# PowerPoint (.pptx) reference

Index of every element the schema exposes for `.pptx` documents. Generated from `officectrl help pptx` (v1.0.163) - regenerate after CLI changes.

## Usage

- `officectrl help pptx` - list all elements (tree below).
- `officectrl help pptx <element>` - full property reference for one element (add/set/get/query/remove surfaces).
- `officectrl help pptx <element> --json` - the same reference as raw schema JSON.
- `officectrl help all --jsonl` - one JSON object per (format, element, property).

Element details are intentionally not duplicated here: the binary ships a version-matched schema, so the authoritative reference never drifts.

## Elements

```text
Elements for pptx:
  chart
    chart-axis
    chart-series
  comment
  connector
  diagram
  group
  media
  model3d
  moderncomment
  notes
  ole
  picture
  placeholder
  presentation
  raw
  shape
    animation
    equation
    hyperlink
    paragraph
      linebreak
      run
  slide
  slidemaster
    slidelayout
  table
    table-column
    table-row
      table-cell
  textbox
  theme
  transition
  zoom

Run 'officectrl help pptx <element>' for detail.
```

## Related

- [Examples index](../../examples/README.md)
- [PowerPoint examples](../../examples/ppt/)
- [Command reference](../commands/README.md)
