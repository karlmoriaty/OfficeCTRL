import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { loadSchemas } from "../src/load.js";

function fixture(): string {
  const root = mkdtempSync(join(tmpdir(), "capability-index-"));
  mkdirSync(join(root, "docx"));
  mkdirSync(join(root, "xlsx"));
  mkdirSync(join(root, "pptx"));
  mkdirSync(join(root, "_shared"));
  writeFileSync(
    join(root, "docx", "paragraph.json"),
    JSON.stringify({
      format: "docx",
      element: "paragraph",
      operations: { add: true, get: true },
      properties: {
        text: { type: "string", add: true, get: true },
        align: { type: "enum", values: ["left", "right"], add: true, get: true },
      },
    }),
  );
  writeFileSync(
    join(root, "_shared", "text.json"),
    JSON.stringify({ shared_base: true, properties: { color: { type: "color", add: true } } }),
  );
  writeFileSync(
    join(root, "xlsx", "cell.json"),
    JSON.stringify({ format: "xlsx", element: "cell", operations: { get: true }, extends: "_shared/text" }),
  );
  return root;
}

test("loads per-format files and merges shared fragments", () => {
  const root = fixture();
  try {
    const loaded = loadSchemas(root);
    assert.deepEqual(loaded.issues, []);
    assert.deepEqual(
      loaded.capabilities.map((capability) => `${capability.format}/${capability.element}`),
      ["docx/paragraph", "xlsx/cell"],
    );
    const cell = loaded.capabilities[1];
    assert.deepEqual(cell?.properties.map((property) => property.name), ["color"]);
    assert.deepEqual(loaded.shared, [{ file: "_shared/text.json", properties: 1 }]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a format directory mismatch is reported", () => {
  const root = fixture();
  try {
    writeFileSync(
      join(root, "pptx", "wrong.json"),
      JSON.stringify({ format: "docx", element: "paragraph", operations: { get: true } }),
    );
    const loaded = loadSchemas(root);
    assert.ok(loaded.issues.some((issue) => issue.includes("does not match directory")));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("missing directories and broken JSON are reported, not thrown", () => {
  const root = mkdtempSync(join(tmpdir(), "capability-index-"));
  try {
    mkdirSync(join(root, "docx"));
    writeFileSync(join(root, "docx", "broken.json"), "{");
    const loaded = loadSchemas(root);
    assert.equal(loaded.capabilities.length, 0);
    assert.ok(loaded.issues.some((issue) => issue.includes("docx/broken.json")));
    assert.ok(loaded.issues.some((issue) => issue.includes("xlsx: directory is missing")));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
