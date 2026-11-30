import assert from "node:assert/strict";
import test from "node:test";
import { SpawnInvoker, result, ScriptedInvoker } from "../src/client.js";
import { parseArgs, UsageError, USAGE } from "../src/args.js";
import { formatJson, formatText } from "../src/report.js";
import { runScenario } from "../src/runner.js";
import { parseScenario } from "../src/scenario.js";

test("parseArgs fills defaults for run", () => {
  const command = parseArgs(["run", "scenarios"]);
  assert.equal(command.kind, "run");
  if (command.kind !== "run") {
    return;
  }
  assert.deepEqual(command.scenarios, ["scenarios"]);
  assert.equal(command.json, false);
  assert.equal(command.verbose, false);
  assert.equal(command.timings, false);
});

test("parseArgs reads flags and values", () => {
  const command = parseArgs([
    "run",
    "a.json",
    "--cli",
    "dist/officectrl",
    "--cwd",
    "repo",
    "--json",
    "--verbose",
    "--timings",
    "--timeout",
    "5000",
  ]);
  if (command.kind !== "run") {
    assert.fail("expected run");
  }
  assert.equal(command.bin, "dist/officectrl");
  assert.equal(command.cwd, "repo");
  assert.equal(command.json, true);
  assert.equal(command.verbose, true);
  assert.equal(command.timings, true);
  assert.equal(command.timeoutMs, 5000);
});

test("parseArgs rejects unknown flags and missing values", () => {
  assert.throws(() => parseArgs(["run", "--wat"]), UsageError);
  assert.throws(() => parseArgs(["run", "a.json", "--cli"]), /needs a value/);
  assert.throws(() => parseArgs(["run", "a.json", "--timeout", "soon"]), /positive number/);
  assert.throws(() => parseArgs(["run"]), /at least one scenario/);
  assert.throws(() => parseArgs(["deploy"]), /unknown command/);
});

test("help and version are recognised", () => {
  assert.equal(parseArgs([]).kind, "help");
  assert.equal(parseArgs(["--help"]).kind, "help");
  assert.equal(parseArgs(["version"]).kind, "version");
  assert.match(USAGE, /OFFICECTRL_BIN/);
});

test("formatText hides passing steps unless verbose", async () => {
  const scenario = parseScenario({
    name: "demo",
    steps: [
      { name: "good", args: ["get", "x", "--json"], assert: [{ path: "success", equals: true }] },
      { name: "bad", args: ["get", "y", "--json"], assert: [{ path: "success", equals: false }] },
    ],
  });
  const results = await runScenario(
    scenario,
    new ScriptedInvoker([result('{"success":true}'), result('{"success":true}')]),
  );
  const text = formatText([results]);
  assert.match(text, /^FAIL  demo/m);
  assert.match(text, /bad/);
  assert.doesNotMatch(text, / good/);
  assert.match(text, /1 failure\(s\)/);

  const verbose = formatText([results], { verbose: true, timings: true });
  assert.match(verbose, /ok\s+good/);
});

test("formatJson summarises counts", async () => {
  const scenario = parseScenario({
    name: "demo",
    steps: [{ name: "good", args: ["version"], envelope: "ignore", expectExit: 0, assert: [] }],
  });
  const results = await runScenario(scenario, new ScriptedInvoker([result("1.2.5\n")]));
  const parsed = JSON.parse(formatJson([results])) as {
    ok: boolean;
    scenarios: number;
    steps: number;
    failures: number;
  };
  assert.equal(parsed.ok, true);
  assert.equal(parsed.scenarios, 1);
  assert.equal(parsed.steps, 1);
  assert.equal(parsed.failures, 0);
});

test("SpawnInvoker runs a real binary and captures its exit code", async () => {
  const invoker = new SpawnInvoker({ bin: process.execPath });
  const outcome = await invoker.run(["--version"]);
  assert.equal(outcome.exitCode, 0);
  assert.match(outcome.stdout.trim(), /^v\d+\./);
  assert.equal(outcome.signal, null);
});

test("SpawnInvoker surfaces a missing binary as an error", async () => {
  const invoker = new SpawnInvoker({ bin: "definitely-not-a-real-binary-12345" });
  await assert.rejects(() => invoker.run(["--version"]), /cannot run/);
});
