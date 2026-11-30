import assert from "node:assert/strict";
import test from "node:test";
import { applyAssertion, assertionOperator, deepEqual, type Assertion } from "../src/assert.js";
import type { JsonValue } from "../src/types.js";

const envelope: JsonValue = {
  success: true,
  data: {
    count: 3,
    ratio: 0.30000000000000004,
    names: ["alpha", "beta"],
    rows: [{ text: "12" }, { text: "7" }],
    empty: [],
  },
};

function fails(assertion: Assertion): string[] {
  return applyAssertion(envelope, assertion).map((failure) => failure.detail);
}

test("exists and absent", () => {
  assert.deepEqual(fails({ path: "data.count", exists: true }), []);
  assert.deepEqual(fails({ path: "data.missing", exists: true }).length, 1);
  assert.deepEqual(fails({ path: "data.missing", absent: true }), []);
  assert.deepEqual(fails({ path: "data.empty", absent: true }).length, 1);
});

test("equals compares deeply and ignores key order", () => {
  assert.deepEqual(fails({ path: "success", equals: true }), []);
  assert.deepEqual(fails({ path: "data.names", equals: ["alpha", "beta"] }), []);
  assert.equal(fails({ path: "data.names", equals: ["beta", "alpha"] }).length, 1);
  assert.ok(deepEqual({ a: 1, b: [2] }, { b: [2], a: 1 }));
  assert.ok(!deepEqual({ a: 1 }, { a: "1" }));
});

test("oneOf accepts any member", () => {
  assert.deepEqual(fails({ path: "data.count", oneOf: [2, 3, 4] }), []);
  assert.equal(fails({ path: "data.count", oneOf: [1, 2] }).length, 1);
});

test("close compares numbers within tolerance", () => {
  assert.deepEqual(fails({ path: "data.count", close: 3 }), []);
  assert.deepEqual(fails({ path: "data.ratio", close: 0.3, tolerance: 1e-9 }), []);
  assert.equal(fails({ path: "data.ratio", close: 0.3, tolerance: 1e-18 }).length, 1);
  assert.equal(fails({ path: "success", close: 1 }).length, 1);
});

test("matches applies a regex to strings", () => {
  assert.deepEqual(fails({ path: "data.names[0]", matches: "^al" }), []);
  assert.deepEqual(fails({ path: "data.names[1]", matches: "ETA$", flags: "i" }), []);
  assert.equal(fails({ path: "data.names[0]", matches: "^be" }).length, 1);
  assert.equal(fails({ path: "data.count", matches: "3" }).length, 1);
  assert.equal(fails({ path: "data.names[0]", matches: "(" }).length, 1);
});

test("contains covers strings and arrays", () => {
  assert.deepEqual(fails({ path: "data.names", contains: "beta" }), []);
  assert.deepEqual(fails({ path: "data.names[0]", contains: "ph" }), []);
  assert.equal(fails({ path: "data.names", contains: "gamma" }).length, 1);
  assert.equal(fails({ path: "data.count", contains: "3" }).length, 1);
});

test("length counts arrays and strings", () => {
  assert.deepEqual(fails({ path: "data.empty", length: 0 }), []);
  assert.deepEqual(fails({ path: "data.names", length: 2 }), []);
  assert.equal(fails({ path: "data.names", length: 3 }).length, 1);
});

test("wildcard assertions apply to every match", () => {
  assert.deepEqual(fails({ path: "data.rows[*].text", matches: "^\\d+$" }), []);
  assert.equal(fails({ path: "data.rows[*].text", equals: "12" }).length, 1);
});

test("assertions must name exactly one operator", () => {
  assert.equal(assertionOperator({ path: "success", equals: true }), "equals");
  assert.throws(() => assertionOperator({ path: "success", equals: true, exists: true } as Assertion), /combines/);
  assert.throws(() => assertionOperator({ path: "success" } as Assertion), /no operator/);
});
