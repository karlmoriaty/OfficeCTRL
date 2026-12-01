import assert from "node:assert/strict";
import test from "node:test";
import { describe, parseEnvelope, validateEnvelope } from "../src/validate.js";

test("accepts a successful envelope", () => {
  assert.deepEqual(validateEnvelope({ success: true, data: { ok: 1 } }), []);
  assert.deepEqual(validateEnvelope({ success: true }), []);
});

test("accepts a failed envelope with a coded error", () => {
  assert.deepEqual(
    validateEnvelope({ success: false, error: { code: "not_found", message: "no such sheet" } }),
    [],
  );
  assert.deepEqual(validateEnvelope({ success: false, error: { message: "boom" } }), []);
  assert.deepEqual(
    validateEnvelope({ success: false, error: { code: "not_found", error: "Sheet not found: \"x\"" } }),
    [],
  );
});

test("rejects shapes that are not envelopes", () => {
  assert.equal(validateEnvelope([1, 2, 3]).length, 1);
  assert.equal(validateEnvelope("success").length, 1);
  assert.equal(validateEnvelope({ data: {} }).length, 1);
  assert.equal(validateEnvelope({ success: "yes" }).length, 1);
});

test("rejects malformed failures", () => {
  assert.equal(validateEnvelope({ success: false }).length, 1);
  assert.equal(validateEnvelope({ success: false, data: { summary: {} } }).length, 1);
  assert.equal(validateEnvelope({ success: false, error: "boom" }).length, 1);
  assert.equal(validateEnvelope({ success: false, error: { code: 7, message: "" } }).length, 2);
  assert.equal(validateEnvelope({ success: false, error: { message: 3 } }).length, 1);
});

test("accepts a batch failure that reports items in data", () => {
  const problems = validateEnvelope({
    success: false,
    data: { results: [{ index: 0, success: true }, { index: 1, success: false, code: "invalid_value" }] },
  });
  assert.deepEqual(problems, []);
});

test("a success carrying an error is a contract violation", () => {
  const problems = validateEnvelope({ success: true, error: { message: "stale" } });
  assert.equal(problems.length, 1);
  assert.equal(problems[0]?.path, "error");
});

test("parseEnvelope tolerates a banner before the JSON", () => {
  const stdout = "warning: cached workbook\ntrue\n{\"success\":true,\"data\":{\"n\":1}}\n";
  const parsed = parseEnvelope(stdout);
  assert.equal(parsed.ok, true);
  assert.equal(parsed.parseError, undefined);
  assert.deepEqual(parsed.envelope, { success: true, data: { n: 1 } });
});

test("parseEnvelope reports non-JSON output", () => {
  const parsed = parseEnvelope("officectrl 1.2.5");
  assert.equal(parsed.ok, false);
  assert.match(parsed.parseError ?? "", /not JSON/);
  const empty = parseEnvelope("   ");
  assert.match(empty.parseError ?? "", /empty/);
});

test("describe summarises mismatched types", () => {
  assert.equal(describe(undefined), "undefined");
  assert.equal(describe(null), "null");
  assert.equal(describe([]), "array(0)");
  assert.equal(describe("x"), "string");
});
