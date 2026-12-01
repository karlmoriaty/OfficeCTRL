import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { loadSchemas } from "../src/load.js";
import {
  checkReferenceDocs,
  defaultRepoRoot,
  formatDrift,
  normalizeElementName,
  parseElementTree,
} from "../src/reference-docs.js";
import type { Capability } from "../src/schema.js";

const TREE = `# Word reference

## Elements

\`\`\`text
Elements for docx:
  body
  paragraph
    bookmark
  table-row
  fieldChar
Run 'officectrl help docx <element>' for detail.
\`\`\`
`;

function capability(format: "docx" | "xlsx" | "pptx", element: string): Capability {
  return {
    format,
    element,
    parent: [],
    container: false,
    operations: ["add"],
    stablePaths: [],
    properties: [],
  };
}

test("parses names out of the Elements fence and skips the boilerplate", () => {
  assert.deepEqual(parseElementTree(TREE), ["body", "paragraph", "bookmark", "table-row", "fieldChar"]);
  assert.equal(parseElementTree("no heading here"), undefined);
  assert.equal(parseElementTree("## Elements\n\nno fence"), undefined);
});

test("normalizes the help tree's group spelling to the schema name", () => {
  assert.equal(normalizeElementName("table-row"), "row");
  assert.equal(normalizeElementName("fieldChar"), "fieldchar");
  assert.equal(normalizeElementName("body"), "body");
});

test("reports documented-but-unmodeled elements and missing docs entries", () => {
  const catalog = [capability("docx", "body"), capability("docx", "paragraph"), capability("docx", "bookmark"), capability("docx", "row"), capability("docx", "fieldChar"), capability("docx", "header")];
  const report = checkReferenceDocs(catalog, [{ format: "docx", markdown: TREE }]);
  const docx = report.formats[0]!;
  assert.equal(docx.errors.length, 0, docx.errors.join("; "));
  assert.deepEqual(docx.warnings, ["catalog element 'header' is missing from the docs tree"]);
  assert.equal(report.ok, true);
  assert.match(formatDrift(report), /catalog element 'header'/);
});

test("fails when a documented element has no schema entry", () => {
  const report = checkReferenceDocs([capability("docx", "body")], [{ format: "docx", markdown: TREE }]);
  assert.equal(report.ok, false);
  assert.ok(report.formats[0]!.errors.some((error) => error.includes("'fieldChar' is not in the catalog")));
});

test("fails when a reference page has no element tree", () => {
  const report = checkReferenceDocs([capability("xlsx", "cell")], [{ format: "xlsx", markdown: "# Spreadsheet\n" }]);
  assert.equal(report.ok, false);
  assert.match(report.formats[0]!.errors[0]!, /no '## Elements' tree/);
});

test("the published reference pages agree with the live schemas", () => {
  const root = defaultRepoRoot();
  const loaded = loadSchemas(join(root, "schemas", "help"));
  assert.equal(loaded.issues.length, 0, loaded.issues.join("\n"));
  const docs = (["docx", "xlsx", "pptx"] as const).map((format) => ({
    format,
    markdown: readFileSync(join(root, "docs", "reference", `${format}.md`), "utf8"),
  }));
  const report = checkReferenceDocs(loaded.capabilities, docs);
  assert.equal(report.ok, true, formatDrift(report));
  for (const format of report.formats) {
    assert.ok(format.documented.length >= 30, `${format.format}: only ${format.documented.length} documented`);
    assert.equal(format.warnings.length, 0, format.warnings.join("; "));
  }
});
