# capability-index

A typed catalog of everything `officectrl` can do, generated from the
published capability schemas in [`schemas/help`](../../schemas/help). The
schemas are the agent-facing source of truth for each `(format, element)`
pair; this package turns them into data that TypeScript can consume, plus an
audit that keeps the schemas internally consistent.

```bash
npm ci
npm run generate     # rebuild src/generated/catalog.ts from schemas/help
npm run audit        # cross-file consistency check
npm run docs         # reference pages vs schemas drift check
npm run test
```

## What the catalog contains

One entry per schema file: format, element, parent elements, container flag,
enabled operations, stable paths, and every documented property with its type,
enum values, accepted aliases and per-property operations. Shared property
fragments referenced through `extends` are merged into the element, so a
`chart-axis` entry contains the inherited axis properties rather than a
pointer.

```ts
import { CATALOG, find, findProperty, search, summarize } from "@officectrl/capability-index";

const cell = find(CATALOG, "xlsx", "cell");
const bold = findProperty(CATALOG, "xlsx", "cell", "bold"); // alias of font.bold
const hits = search(CATALOG, "numberformat");
```

`src/generated/catalog.ts` is committed: CI runs `audit` and the drift check
(regenerate and compare) so a schema change cannot ship without the catalog
being refreshed.

## The audit

`npm run audit` checks the whole tree and exits non-zero only on contract
violations:

- errors: duplicate `format/element` pairs, unreadable or non-normalisable
  files, formats that disagree with their directory, property names outside
  `[A-Za-z0-9_.<>{}]`
- warnings: alias collisions, alias shadowing, dynamic placeholders such as
  `level<N>.format`, enums without values (the `pptx` schema deliberately
  documents "not applicable" overrides this way), fragments that exist only as
  inheritance anchors, elements without operations or stable paths

Warnings are summarised; `--verbose` prints all of them. The summary also
counts property types and enabled operations, which is a quick way to see how
the schema surface is growing.

## Reference-page drift

The pages under [`docs/reference`](../../docs/reference) each embed the element
tree that `officectrl help <format>` prints. `npm run docs` parses those trees
and compares every documented element with the live schemas:

- error: a documented element has no schema entry (the page promises something
  the CLI cannot do)
- warning: a schema element is missing from the docs tree (the page is stale)

Names are compared case-insensitively after dropping a leading `table-`, the
one systematic difference between the help spelling (`table-row`, `fieldChar`)
and the schema name (`row`, `fieldChar`). CI runs the check on every change to
the tool, the schemas or the reference pages, so neither side can drift
silently.

`npm run docs` also checks property usage. The root `README.md` and `SKILL.md`
show real commands such as `officectrl set report.docx /body/p[1] --prop
bold=true`, and those `--prop` keys are hand-written. The check harvests every
key from a concrete `.docx`/`.xlsx`/`.pptx` example — joining `\`-continued
lines first — and fails when no element of that format declares the key:

- error: `--prop front.size=14pt` in a docx example, while only `font.size`
  exists (renames and typos are caught)
- modifier keys (`find`, `replace`, `regex`, `note`, `tofix`, `revision.*`,
  `trackChange.*`) are not schema properties and are ignored
- a dotted key is accepted when its head is declared (`font.color`,
  `docDefaults.font`); the head must still exist, so `fontt.size` fails
- usage lines that name no concrete file (`officectrl set <file> ...`) are
  skipped and counted

## Layout

| file | role |
| --- | --- |
| `src/schema.ts` | normalisation of one schema file (aliases, `extends`, operations) |
| `src/load.ts` | walks `schemas/help`, resolves `_shared` fragments |
| `src/audit.ts` | cross-file checks and the textual summary |
| `src/codegen.ts` | deterministic catalog emitter |
| `src/capability.ts` | lookup helpers over a catalog array |
| `src/reference-docs.ts` | element-tree parser and docs-vs-schemas drift check |
| `src/property-docs.ts` | `--prop` usage harvester for README.md and SKILL.md |
| `src/generated/catalog.ts` | committed output (`npm run generate`) |
| `src/cli.ts` | `generate`, `audit`, `docs`, `list`, `show`, `search` |

`show` prints one element as a table, which is handy when writing a scenario
for [`../envelope-check`](../envelope-check):

```bash
node dist/src/cli.js show xlsx cell
node dist/src/cli.js search numberformat
```
