import assert from "node:assert/strict";
import test from "node:test";
import { hasWildcard, parsePath, preview, resolveAll } from "../src/paths.js";

const document = {
  success: true,
  data: {
    results: [
      { children: [{ path: "/Sheet1/A1", text: "hello" }, { path: "/Sheet1/B1", text: "42" }] },
    ],
    "odd.key": { nested: [1, 2, 3] },
  },
};

test("paths walk objects, arrays and indexes", () => {
  assert.deepEqual(resolveAll(document, "success"), [true]);
  assert.deepEqual(resolveAll(document, "data.results[0].children[1].text"), ["42"]);
  assert.deepEqual(resolveAll(document, 'data.results[0]["children"][0].path'), ["/Sheet1/A1"]);
});

test("wildcards expand to every match", () => {
  assert.deepEqual(resolveAll(document, "data.results[0].children[*].path"), ["/Sheet1/A1", "/Sheet1/B1"]);
  assert.deepEqual(resolveAll(document, "data.results[*].children[*].text"), ["hello", "42"]);
  assert.equal(hasWildcard("data.results[*].children"), true);
  assert.equal(hasWildcard("success"), false);
});

test("quoted keys address names containing dots", () => {
  assert.deepEqual(resolveAll(document, 'data["odd.key"].nested[2]'), [3]);
});

test("missing values resolve to nothing", () => {
  assert.deepEqual(resolveAll(document, "data.missing"), []);
  assert.deepEqual(resolveAll(document, "data.results[5].children"), []);
  assert.deepEqual(resolveAll(document, "data.results[0].children[0].text.deeper"), []);
});

test("malformed paths are rejected", () => {
  assert.throws(() => parsePath(""), /empty/);
  assert.throws(() => parsePath("a["), /unterminated/);
  assert.throws(() => parsePath("a[]"), /empty brackets/);
  assert.throws(() => parsePath("a]b"), /unexpected/);
  assert.throws(() => parsePath("a..b"), /empty key/);
});

test("preview keeps failure messages compact", () => {
  assert.equal(preview({ a: 1 }), '{"a":1}');
  const long = "x".repeat(300);
  const rendered = preview(long, 20);
  assert.equal(rendered.length, 20);
  assert.ok(rendered.endsWith("…"));
});
