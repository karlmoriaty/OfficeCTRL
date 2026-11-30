/**
 * Shared shapes for the runner. Everything that crosses a module boundary is
 * described here: the JSON value model, the CLI result, the parsed envelope and
 * the assertion vocabulary used by scenario files.
 */

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | JsonValue[]
  | { [key: string]: JsonValue };

export type JsonObject = { [key: string]: JsonValue };

/** The one object every `--json` command is expected to print. */
export interface Envelope extends JsonObject {
  success: boolean;
}

export function isJsonObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Result of one CLI invocation, independent of how it was produced. */
export interface CommandResult {
  args: string[];
  exitCode: number | null;
  signal: NodeJS.Signals | null;
  stdout: string;
  stderr: string;
  durationMs: number;
}

/** Anything that can run the CLI; the fake used by tests implements this. */
export interface CliInvoker {
  run(args: string[], timeoutMs?: number): Promise<CommandResult>;
}

export interface EnvelopeProblem {
  path: string;
  detail: string;
}

export interface AssertionFailure {
  path: string;
  detail: string;
}

export interface ParsedEnvelope {
  ok: boolean;
  envelope?: Envelope;
  problems: EnvelopeProblem[];
  parseError?: string;
}
