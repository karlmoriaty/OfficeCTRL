import assert from "node:assert/strict";
import test from "node:test";
import { emitCatalog } from "../src/codegen.js";
import type { Capability } from "../src/schema.js";

const zeta: Capability = {
  format: "xlsx",
  element: "cell",
  parent: ["sheet"],
  container: false,
  operations: ["get", "set"],
  stablePaths: ["/Sheet1/A1"],
  properties: [
    { name: "font.bold", type: "bool", aliases: ["bold"], operations: ["add", "set", "get"] },
    { name: "align", type: "enum", values: ["left", "center"], operations: ["set"] },
  ],
};

const alpha: Capability = {
  format: "docx",
  element: "paragraph",
  parent: [],
  container: false,
  operations: ["get"],
  stablePaths: [],
  properties: [],
};

test("entries are sorted by format then element", () => {
  const source = emitCatalog([zeta, alpha]);
  const docx = source.indexOf('format: "docx"');
  const xlsx = source.indexOf('format: "xlsx"');
  assert.ok(docx > 0 && xlsx > docx);
  assert.match(source, /import type \{ Capability \} from "\.\.\/schema\.js";/);
  assert.match(source, /export const CATALOG_SIZE = 2;/);
});

test("properties keep values, aliases and operations", () => {
  const source = emitCatalog([zeta]);
  assert.match(
    source,
    /\{ name: "font\.bold", type: "bool", aliases: \["bold"\], operations: \["add", "set", "get"\] \},/,
  );
  assert.match(
    source,
    /\{ name: "align", type: "enum", values: \["left", "center"\], operations: \["set"\] \},/,
  );
  assert.match(source, /stablePaths: \["\/Sheet1\/A1"\],/);
});

test("quoting survives quotes and backslashes", () => {
  const source = emitCatalog([
    { ...alpha, element: 'say"hi', stablePaths: ["C:\\temp"] },
  ]);
  assert.match(source, /element: "say\\"hi",/);
  assert.match(source, /stablePaths: \["C:\\\\temp"\],/);
});

test("empty properties and parents still emit valid arrays", () => {
  const source = emitCatalog([alpha]);
  assert.match(source, /parent: \[\],/);
  assert.match(source, /properties: \[\],/);
});

test("output is deterministic", () => {
  assert.equal(emitCatalog([zeta, alpha]), emitCatalog([alpha, zeta]));
});
