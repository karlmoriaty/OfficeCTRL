import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { loadScenarios } from "../src/load.js";
import { ScenarioError } from "../src/scenario.js";

const scenario = JSON.stringify({
  name: "temporary",
  steps: [{ name: "version", args: ["--version"], envelope: "ignore" }],
});

test("loadScenarios reads files and directories", () => {
  const dir = mkdtempSync(join(tmpdir(), "envelope-check-"));
  try {
    writeFileSync(join(dir, "b.json"), scenario);
    writeFileSync(join(dir, "a.json"), scenario);
    writeFileSync(join(dir, "notes.txt"), "ignored");
    const fromDir = loadScenarios([dir]);
    assert.equal(fromDir.length, 2);
    assert.deepEqual(
      fromDir.map((entry) => entry.name),
      ["temporary", "temporary"],
    );
    const fromFile = loadScenarios([join(dir, "a.json")]);
    assert.equal(fromFile.length, 1);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("loadScenarios reports invalid JSON with the file name", () => {
  const dir = mkdtempSync(join(tmpdir(), "envelope-check-"));
  try {
    writeFileSync(join(dir, "broken.json"), "{ not json");
    assert.throws(
      () => loadScenarios([dir]),
      (error: unknown) => error instanceof ScenarioError && error.message.includes("broken.json"),
    );
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("loadScenarios rejects an empty directory", () => {
  const dir = mkdtempSync(join(tmpdir(), "envelope-check-"));
  try {
    assert.throws(() => loadScenarios([dir]), /no scenario files/);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
