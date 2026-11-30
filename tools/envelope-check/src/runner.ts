import type { AssertionFailure, CliInvoker, EnvelopeProblem, JsonObject, JsonValue } from "./types.js";
import { isJsonObject } from "./types.js";
import { applyAssertion } from "./assert.js";
import { expandArgs, metaValue, type Scenario, type ScenarioStep } from "./scenario.js";
import { parseEnvelope } from "./validate.js";

export interface StepResult {
  name: string;
  args: string[];
  ok: boolean;
  exitCode: number | null;
  durationMs: number;
  failures: AssertionFailure[];
  envelopeProblems: EnvelopeProblem[];
  parseError?: string;
  stderr?: string;
}

export interface ScenarioResult {
  name: string;
  ok: boolean;
  steps: StepResult[];
  failureCount: number;
}

export interface RunOptions {
  cwd?: string;
}

/**
 * Execute every step and collect failures instead of throwing on the first
 * one: one run should tell you everything that is broken.
 */
export async function runScenario(
  scenario: Scenario,
  invoker: CliInvoker,
  options: RunOptions = {},
): Promise<ScenarioResult> {
  const steps: StepResult[] = [];
  for (const step of scenario.steps) {
    steps.push(await runStep(scenario, step, invoker, options));
  }
  const failureCount = steps.reduce(
    (total, step) =>
      total + step.failures.length + step.envelopeProblems.length + (step.parseError === undefined ? 0 : 1),
    0,
  );
  return {
    name: scenario.name,
    ok: steps.every((step) => step.ok),
    steps,
    failureCount,
  };
}

async function runStep(
  scenario: Scenario,
  step: ScenarioStep,
  invoker: CliInvoker,
  options: RunOptions,
): Promise<StepResult> {
  const failures: AssertionFailure[] = [];
  const envelopeProblems: EnvelopeProblem[] = [];
  let parseError: string | undefined;
  let exitCode: number | null = null;
  let durationMs = 0;
  let stderr = "";
  let args: string[] = [];

  try {
    args = expandArgs(step, scenario);
  } catch (error) {
    return {
      name: step.name,
      args: [],
      ok: false,
      exitCode: null,
      durationMs: 0,
      failures: [{ path: "args", detail: messageOf(error) }],
      envelopeProblems,
    };
  }

  let result;
  try {
    result = await invoker.run(args, step.timeoutMs);
  } catch (error) {
    return {
      name: step.name,
      args,
      ok: false,
      exitCode: null,
      durationMs: 0,
      failures: [{ path: "$invoke", detail: messageOf(error) }],
      envelopeProblems,
    };
  }
  exitCode = result.exitCode;
  durationMs = result.durationMs;
  stderr = result.stderr;

  const expectedExit = step.expectExit ?? 0;
  if (exitCode !== expectedExit) {
    failures.push({
      path: "$exitCode",
      detail: `expected exit ${expectedExit}, got ${exitCode === null ? "signal" : exitCode}${
        stderr.trim() === "" ? "" : ` (stderr: ${firstLine(stderr)})`
      }`,
    });
  }

  const meta: JsonObject = {
    $exitCode: exitCode,
    $stdout: result.stdout,
    $stderr: result.stderr,
  };

  let envelope: JsonValue | undefined;
  if (step.envelope !== "ignore") {
    const parsed = parseEnvelope(result.stdout);
    if (parsed.parseError !== undefined) {
      parseError = parsed.parseError;
      failures.push({ path: "$envelope", detail: parsed.parseError });
    } else {
      envelopeProblems.push(...parsed.problems);
      envelope = parsed.envelope;
    }
  }

  for (const assertion of step.assert) {
    const root = assertion.path.startsWith("$") ? meta : envelope;
    if (root === undefined) {
      failures.push({
        path: assertion.path,
        detail: step.envelope === "ignore" ? "step ignores the envelope, so no value is available" : "no valid envelope to assert against",
      });
      continue;
    }
    try {
      failures.push(...applyAssertion(root, assertion));
    } catch (error) {
      failures.push({ path: assertion.path, detail: messageOf(error) });
    }
  }

  const ok = failures.length === 0 && envelopeProblems.length === 0 && parseError === undefined;
  const stepResult: StepResult = {
    name: step.name,
    args,
    ok,
    exitCode,
    durationMs,
    failures,
    envelopeProblems,
  };
  if (!ok && stderr.trim() !== "") {
    stepResult.stderr = stderr.split("\n").slice(0, 5).join("\n");
  }
  return stepResult;
}

function firstLine(text: string): string {
  const line = text.trim().split("\n")[0] ?? "";
  return line.length > 160 ? `${line.slice(0, 159)}…` : line;
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Convenience for callers that hold raw JSON and want the same code path. */
export function isEnvelope(value: JsonValue | undefined): value is JsonObject & { success: boolean } {
  return isJsonObject(value) && typeof value.success === "boolean";
}

export { metaValue };
