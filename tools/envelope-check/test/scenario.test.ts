import assert from "node:assert/strict";
import test from "node:test";
import { expandArgs, parseScenario, ScenarioError } from "../src/scenario.js";

const minimal = {
  name: "read A1",
  file: "examples/excel/cell-formatting.xlsx",
  steps: [
    {
      name: "get",
      args: ["get", "{file}", "/Sheet1/A1", "--json"],
      assert: [{ path: "success", equals: true }],
    },
  ],
};

test("parses a minimal scenario and defaults expectExit/envelope", () => {
  const scenario = parseScenario(minimal);
  assert.equal(scenario.name, "read A1");
  assert.equal(scenario.steps.length, 1);
  const step = scenario.steps[0];
  assert.equal(step?.name, "get");
  assert.equal(step?.expectExit, 0);
  assert.equal(step?.envelope, "strict");
  assert.deepEqual(step?.args, ["get", "{file}", "/Sheet1/A1", "--json"]);
});

test("expands {file} in every argument", () => {
  const scenario = parseScenario(minimal);
  const args = expandArgs(scenario.steps[0]!, scenario);
  assert.deepEqual(args, ["get", "examples/excel/cell-formatting.xlsx", "/Sheet1/A1", "--json"]);
});

test("{file} without a file is an authoring error", () => {
  const scenario = parseScenario({ ...minimal, file: undefined });
  assert.throws(() => expandArgs(scenario.steps[0]!, scenario), /does not define 'file'/);
});

test("collects every authoring problem at once", () => {
  let caught: ScenarioError | undefined;
  try {
    parseScenario({
      name: "",
      steps: [
        { name: "", args: [], expectExit: 1.5, envelope: "loose", assert: [{ path: "" }] },
        "not an object",
      ],
    });
  } catch (error) {
    caught = error as ScenarioError;
  }
  assert.ok(caught instanceof ScenarioError);
  assert.ok(caught.issues.length >= 6, `expected several issues, got ${caught.issues.join("; ")}`);
  assert.ok(caught.issues.some((issue) => issue.includes("steps[0].args")));
  assert.ok(caught.issues.some((issue) => issue.includes("steps[1] must be an object")));
});

test("rejects steps with no steps array", () => {
  assert.throws(() => parseScenario({ name: "x", steps: [] }), /non-empty array/);
  assert.throws(() => parseScenario([]), /JSON object/);
});

test("accepts env and envelope=ignore", () => {
  const scenario = parseScenario({
    name: "version",
    env: { OFFICECTRL_NO_UPDATE: "1" },
    steps: [{ name: "version", args: ["--version"], envelope: "ignore", expectExit: 0 }],
  });
  assert.deepEqual(scenario.env, { OFFICECTRL_NO_UPDATE: "1" });
  assert.equal(scenario.steps[0]?.envelope, "ignore");
});

test("rejects assertions with two operators", () => {
  assert.throws(
    () =>
      parseScenario({
        name: "x",
        steps: [{ name: "s", args: ["version"], assert: [{ path: "success", equals: true, exists: true }] }],
      }),
    /exactly one/,
  );
});
