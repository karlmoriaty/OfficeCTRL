# Word (.docx) reference

Index of every element the schema exposes for `.docx` documents. Generated from `officectrl help docx` (v1.0.163) - regenerate after CLI changes.

## Usage

- `officectrl help docx` - list all elements (tree below).
- `officectrl help docx <element>` - full property reference for one element (add/set/get/query/remove surfaces).
- `officectrl help docx <element> --json` - the same reference as raw schema JSON.
- `officectrl help all --jsonl` - one JSON object per (format, element, property).

Element details are intentionally not duplicated here: the binary ships a version-matched schema, so the authoritative reference never drifts.

## Elements

```text
Elements for docx:
  abstractNum
    level
  body
  diagram
  document
  footer
  header
  markdown
  num
  numbering
  paragraph
    bookmark
    bookmarkEnd
    chart
      chart-axis
      chart-series
    comment
    endnote
    equation
    field
    fieldchar
    footnote
    formfield
    hyperlink
    instrtext
    ole
    pagebreak
    permStart
    picture
    ptab
    revision
    run
    sdt
    tab
    toc
  raw
  section
  shape
  style
  styles
  table
    table-column
    table-row
      table-cell
  textbox
  watermark

Run 'officectrl help docx <element>' for detail.
```

## Related

- [Examples index](../../examples/README.md)
- [Word examples](../../examples/word/)
- [Command reference](../commands/README.md)
