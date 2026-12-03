# PowerPoint (.pptx) reference

Index of every element the schema exposes for `.pptx` documents. Generated from `cmd_op help pptx` (v1.3.2) - regenerate after CLI changes.

## Usage

- `cmd_op help pptx` - list all elements (tree below).
- `cmd_op help pptx <element>` - full property reference for one element (add/set/get/query/remove surfaces).
- `cmd_op help pptx <element> --json` - the same reference as raw schema JSON.
- `cmd_op help all --jsonl` - one JSON object per (format, element, property).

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

Run 'cmd_op help pptx <element>' for detail.
```

## Related

- [Examples index](../../examples/README.md)
- [PowerPoint examples](../../examples/ppt/)
- [Command reference](../commands/README.md)
