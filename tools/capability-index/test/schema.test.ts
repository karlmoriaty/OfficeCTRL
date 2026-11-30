import assert from "node:assert/strict";
import test from "node:test";
import { normalizeSchema } from "../src/schema.js";

const minimal = {
  format: "docx",
  element: "paragraph",
  parent: "body",
  operations: { add: true, set: true, get: true, remove: false },
  paths: { stable: ["/body/p[1]"] },
  properties: {
    align: { type: "enum", values: ["left", "right"], aliases: ["alignment"], add: true, set: true, get: true },
    text: { type: "string", add: true, set: true, get: true },
  },
};

test("normalises a well-formed schema", () => {
  const result = normalizeSchema(minimal, "docx/paragraph.json");
  assert.equal(result.ok, true);
  if (!result.ok) {
    return;
  }
  const capability = result.capability;
  assert.equal(capability.format, "docx");
  assert.equal(capability.element, "paragraph");
  assert.deepEqual(capability.parent, ["body"]);
  assert.deepEqual(capability.operations, ["add", "set", "get"]);
  assert.deepEqual(capability.stablePaths, ["/body/p[1]"]);
  assert.equal(capability.properties.length, 2);
  assert.deepEqual(capability.properties[0]?.values, ["left", "right"]);
  assert.deepEqual(capability.properties[0]?.aliases, ["alignment"]);
});

test("accepts camelCase elements and an absent properties map", () => {
  const result = normalizeSchema(
    { format: "docx", element: "abstractNum", operations: { get: true } },
    "docx/abstractNum.json",
  );
  assert.equal(result.ok, true);
  if (result.ok) {
    assert.equal(result.capability.element, "abstractNum");
    assert.deepEqual(result.capability.properties, []);
  }
});

test("rejects unknown formats and operations that are not booleans", () => {
  const result = normalizeSchema(
    { format: "pdf", element: "Page One", operations: { add: "yes" } },
    "pdf/page.json",
  );
  assert.equal(result.ok, false);
  if (!result.ok) {
    assert.ok(result.issues.some((issue) => issue.includes("format must be one of")));
    assert.ok(result.issues.some((issue) => issue.includes("must be a boolean")));
    assert.ok(result.issues.some((issue) => issue.includes("element must be")));
  }
});

test("flattens all three alias spellings", () => {
  const result = normalizeSchema({
    format: "xlsx",
    element: "cell",
    operations: { get: true },
    properties: {
      a: { type: "string", aliases: "a1" },
      b: { type: "string", aliases: ["b1", "b2"] },
      type: { type: "enum", values: ["paragraph", "character"], aliases: { paragraph: ["para"], character: ["char"] } },
    },
  });
  assert.equal(result.ok, true);
  if (!result.ok) {
    return;
  }
  const [a, b, type] = result.capability.properties;
  assert.deepEqual(a?.aliases, ["a1"]);
  assert.deepEqual(b?.aliases, ["b1", "b2"]);
  assert.deepEqual(type?.aliases, ["para", "char"]);
});

test("inherits properties from shared fragments through extends", () => {
  const fragments: Record<string, Record<string, unknown>> = {
    "chart-axis": {
      title: { type: "string", add: true },
      gridlines: { type: "bool", add: true },
    },
    "chart-axis.pptx-xlsx": {
      gridlines: { type: "bool", get: true },
    },
  };
  const resolve = (name: string) => fragments[name.replace(/^_shared\//, "")];
  const result = normalizeSchema(
    {
      format: "pptx",
      element: "chart-axis",
      operations: { set: true },
      extends: ["_shared/chart-axis", "_shared/chart-axis.pptx-xlsx"],
      properties: { title: { type: "string", set: true } },
    },
    "pptx/chart-axis.json",
    resolve,
  );
  assert.equal(result.ok, true);
  if (!result.ok) {
    return;
  }
  const byName = new Map(result.capability.properties.map((property) => [property.name, property]));
  assert.deepEqual([...byName.keys()], ["title", "gridlines"]);
  assert.deepEqual(byName.get("title")?.operations, ["set"]);
  assert.deepEqual(byName.get("gridlines")?.operations, ["get"]);
});

test("an unknown shared fragment is reported", () => {
  const result = normalizeSchema(
    { format: "docx", element: "chart", operations: { get: true }, extends: "_shared/missing" },
    "docx/chart.json",
    () => undefined,
  );
  assert.equal(result.ok, false);
  if (!result.ok) {
    assert.ok(result.issues.some((issue) => issue.includes("unknown shared fragment")));
  }
});
