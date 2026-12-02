import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { loadSchemas } from "../src/load.js";
import { defaultRepoRoot } from "../src/reference-docs.js";
import {
  checkPropertyDocs,
  formatPropertyDocs,
  parsePropertyReferences,
  PROPERTY_DOC_FILES,
} from "../src/property-docs.js";
import type { Capability, PropertySpec } from "../src/schema.js";

const GUIDE = `# Guide

\`\`\`bash
officectrl set report.docx /body/p[1] --prop bold=true
officectrl set report.docx /body/p[1] --prop font.color=red
officectrl set report.docx /body/p[1] --prop front.size=14pt
officectrl set report.docx /body/p[1] --prop 'find=(?i)error' --prop regex=true
officectrl add deck.pptx / --type slide --prop title="Q4" \\
  --prop background=1A1A2E
officectrl set <file> / --prop titel=x
\`\`\`
`;

function property(name: string, aliases?: string[]): PropertySpec {
  return { name, type: "string", aliases, operations: ["set"] };
}

function capability(format: "docx" | "pptx", element: string, properties: PropertySpec[]): Capability {
  return { format, element, parent: [], container: false, operations: ["set"], stablePaths: [], properties };
}

const CATALOG = [
  capability("docx", "paragraph", [property("bold"), property("font", ["font.name"]), property("text")]),
  capability("pptx", "slide", [property("title"), property("background")]),
];

test("harvests --prop keys, joins continuations and skips placeholder files", () => {
  const { references, skipped } = parsePropertyReferences(GUIDE, "guide.md");
  assert.deepEqual(
    references.map((reference) => `${reference.line}:${reference.key}`),
    ["4:bold", "5:font.color", "6:front.size", "7:find", "7:regex", "8:title", "8:background"],
  );
  assert.equal(skipped, 1);
  assert.ok(references.every((reference) => reference.file === "guide.md"));
});

test("flags keys no element of the format declares", () => {
  const report = checkPropertyDocs(CATALOG, [{ file: "guide.md", markdown: GUIDE }]);
  assert.equal(report.ok, false);
  const errors = report.files[0]?.errors ?? [];
  assert.equal(errors.length, 1);
  assert.match(errors[0] ?? "", /guide\.md:6: --prop 'front\.size' is not a property of docx/);
});

test("accepts dotted families through their head and ignores modifier keys", () => {
  const clean = GUIDE.replace(" --prop front.size=14pt", "");
  const report = checkPropertyDocs(CATALOG, [{ file: "guide.md", markdown: clean }]);
  assert.equal(report.ok, true, formatPropertyDocs(report));
  assert.equal(report.files[0]?.references, 6);
});

test("a guide that is entirely clean formats as agreement", () => {
  const report = checkPropertyDocs(CATALOG, [{ file: "README.md", markdown: "no examples here" }]);
  assert.equal(report.ok, true);
  assert.match(formatPropertyDocs(report), /property usages agree with the schemas/);
});

test("the published guides only use keys the schemas declare", () => {
  const root = defaultRepoRoot();
  const loaded = loadSchemas(join(root, "schemas", "help"));
  assert.equal(loaded.issues.length, 0, loaded.issues.join("\n"));
  const guides = PROPERTY_DOC_FILES.map((file) => ({
    file,
    markdown: readFileSync(join(root, file), "utf8"),
  }));
  const report = checkPropertyDocs(loaded.capabilities, guides);
  assert.equal(report.ok, true, formatPropertyDocs(report));
  const total = report.files.reduce((sum, file) => sum + file.references, 0);
  assert.ok(total >= 40, `only ${total} property reference(s) harvested`);
});
