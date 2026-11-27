# Excel (.xlsx) reference

Index of every element the schema exposes for `.xlsx` documents. Generated from `officectrl help xlsx` (v1.0.163) - regenerate after CLI changes.

## Usage

- `officectrl help xlsx` - list all elements (tree below).
- `officectrl help xlsx <element>` - full property reference for one element (add/set/get/query/remove surfaces).
- `officectrl help xlsx <element> --json` - the same reference as raw schema JSON.
- `officectrl help all --jsonl` - one JSON object per (format, element, property).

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

Run 'officectrl help xlsx <element>' for detail.
```

## Related

- [Examples index](../../examples/README.md)
- [Excel examples](../../examples/excel/)
- [Command reference](../commands/README.md)
