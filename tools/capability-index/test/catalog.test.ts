import assert from "node:assert/strict";
import test from "node:test";
import { CATALOG, CATALOG_SIZE } from "../src/generated/catalog.js";
import { byFormat, elementsOf, find, findProperty, search, summarize } from "../src/capability.js";
import { audit } from "../src/audit.js";
import { normalizeSchema } from "../src/schema.js";

test("the generated catalog covers every documented element", () => {
  assert.equal(CATALOG.length, CATALOG_SIZE);
  assert.ok(CATALOG.length >= 120, `only ${CATALOG.length} capabilities`);
  const summary = summarize(CATALOG);
  assert.equal(summary.capabilities, CATALOG.length);
  assert.ok(summary.properties >= 2000, `only ${summary.properties} properties`);
  assert.deepEqual(
    summary.perFormat.map((entry) => entry.format),
    ["docx", "xlsx", "pptx"],
  );
});

test("lookups reach elements, properties and aliases", () => {
  const cell = find(CATALOG, "xlsx", "cell");
  assert.ok(cell !== undefined);
  assert.ok(cell.properties.length > 10);
  const bold = findProperty(CATALOG, "xlsx", "cell", "bold");
  assert.equal(bold?.property.name, "font.bold");
  assert.equal(bold?.matchedBy, "alias");
  const canonical = findProperty(CATALOG, "xlsx", "cell", "font.bold");
  assert.equal(canonical?.matchedBy, "name");
  assert.equal(findProperty(CATALOG, "xlsx", "cell", "definitely-not-a-property"), undefined);
});

test("elements are listed per format and searchable", () => {
  const docx = elementsOf(CATALOG, "docx");
  assert.ok(docx.includes("paragraph"));
  assert.deepEqual(docx, [...docx].sort());
  assert.equal(byFormat(CATALOG, "pptx").every((entry) => entry.format === "pptx"), true);
  const hits = search(CATALOG, "numberformat");
  assert.ok(hits.some((hit) => hit.capability.format === "xlsx"));
});

test("every entry is internally consistent", () => {
  const result = audit(CATALOG, []);
  assert.equal(result.errors.length, 0, result.errors.map((issue) => issue.detail).join("; "));
  const seen = new Set<string>();
  for (const entry of CATALOG) {
    const key = `${entry.format}/${entry.element}`;
    assert.equal(seen.has(key), false, `duplicate ${key}`);
    seen.add(key);
    const again = normalizeSchema({
      format: entry.format,
      element: entry.element,
      parent: entry.parent,
      container: entry.container,
      operations: Object.fromEntries(entry.operations.map((op) => [op, true])),
      properties: Object.fromEntries(
        entry.properties.map((property) => [
          property.name,
          {
            type: property.type,
            values: property.values,
            aliases: property.aliases,
            ...Object.fromEntries(property.operations.map((op) => [op, true])),
          },
        ]),
      ),
    });
    assert.equal(again.ok, true, `${key} should renormalise`);
  }
});
