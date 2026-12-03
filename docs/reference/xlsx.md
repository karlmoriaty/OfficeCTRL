# Excel (.xlsx) reference

Index of every element the schema exposes for `.xlsx` documents. Generated from `cmd_op help xlsx` (v1.3.2) - regenerate after CLI changes.

## Usage

- `cmd_op help xlsx` - list all elements (tree below).
- `cmd_op help xlsx <element>` - full property reference for one element (add/set/get/query/remove surfaces).
- `cmd_op help xlsx <element> --json` - the same reference as raw schema JSON.
- `cmd_op help all --jsonl` - one JSON object per (format, element, property).

Element details are intentionally not duplicated here: the binary ships a version-matched schema, so the authoritative reference never drifts.

## Elements

```text
Elements for xlsx:
  aboveaverage
  autofilter
  cell
    comment
    hyperlink
    run
  cellis
  cfextended
  chart
    chart-axis
    chart-series
  colbreak
  colorscale
  column
  conditionalformatting
  containstext
  databar
  dateoccurring
  detectedtable
  duplicatevalues
  formulacf
  iconset
  namedrange
  ole
  pagebreak
  picture
  pivottable
  range
    sort
  raw
  row
  rowbreak
  shape
  sheet
  slicer
  sparkline
  table
  topn
  uniquevalues
  validation
  workbook

Run 'cmd_op help xlsx <element>' for detail.
```

## Related

- [Examples index](../../examples/README.md)
- [Excel examples](../../examples/excel/)
- [Command reference](../commands/README.md)
