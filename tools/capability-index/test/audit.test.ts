import assert from "node:assert/strict";
import test from "node:test";
import { audit, formatAudit } from "../src/audit.js";
import type { Capability } from "../src/schema.js";

function capability(overrides: Partial<Capability> = {}): Capability {
  return {
    format: "docx",
    element: "paragraph",
    parent: ["body"],
    container: false,
    operations: ["add", "set", "get"],
    stablePaths: ["/body/p[1]"],
    properties: [{ name: "text", type: "string", operations: ["add", "set"] }],
    ...overrides,
  };
}

test("a clean set has no errors", () => {
  const result = audit([capability()], [{ file: "_shared/run.json", properties: 2 }]);
  assert.equal(result.errors.length, 0);
  assert.equal(result.warnings.length, 0);
  assert.equal(result.types.get("string"), 1);
  assert.equal(result.operations.get("add"), 1);
});

test("duplicate elements are errors", () => {
  const result = audit([capability(), capability()], []);
  assert.equal(result.errors.length, 1);
  assert.match(result.errors[0]?.detail ?? "", /duplicate element/);
});

test("alias collisions and shadowing are warnings, not errors", () => {
  const result = audit(
    [
      capability({
        properties: [
          { name: "fill", type: "color", aliases: ["shading"], operations: ["set"] },
          { name: "shd", type: "color", aliases: ["shading"], operations: ["set"] },
          { name: "shading", type: "color", operations: ["set"] },
        ],
      }),
    ],
    [],
  );
  assert.equal(result.errors.length, 0);
  assert.ok(result.warnings.some((warning) => warning.detail.includes("documented for both")));
  assert.ok(result.warnings.some((warning) => warning.detail.includes("shadows another property")));
});

test("dynamic placeholders and empty enums are surfaced", () => {
  const result = audit(
    [
      capability({
        properties: [
          { name: "level<N>.format", type: "string", operations: ["set"] },
          { name: "lineRule", type: "enum", operations: [] },
        ],
      }),
    ],
    [],
  );
  assert.equal(result.errors.length, 0);
  assert.ok(result.warnings.some((warning) => warning.detail.includes("dynamic placeholder")));
  assert.ok(result.warnings.some((warning) => warning.detail.includes("no values and no operations")));
});

test("name violations stay errors", () => {
  const result = audit([capability({ properties: [{ name: "bad name!", type: "string", operations: ["set"] }] })], []);
  assert.equal(result.errors.length, 1);
});

test("an empty shared fragment is only a warning", () => {
  const result = audit([], [{ file: "_shared/hyperlink.json", properties: 0 }]);
  assert.equal(result.errors.length, 0);
  assert.equal(result.warnings.length, 1);
});

test("formatAudit truncates warning floods", () => {
  const result = audit([], Array.from({ length: 20 }, (_, index) => ({ file: `_shared/f${index}.json`, properties: 0 })));
  const text = formatAudit(result, { capabilities: 0, shared: 20 }, { warnLimit: 5 });
  assert.match(text, /15 more warning/);
  assert.match(text, /0 error\(s\), 20 warning\(s\)/);
});
