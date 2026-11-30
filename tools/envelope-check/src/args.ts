/**
 * Argument parsing for the CLI. Kept separate from `cli.ts` so the accepted
 * surface can be tested without spawning processes.
 */
export interface RunCommand {
  kind: "run";
  scenarios: string[];
  bin?: string;
  cwd?: string;
  json: boolean;
  verbose: boolean;
  timings: boolean;
  timeoutMs?: number;
}

export interface ValidateCommand {
  kind: "validate";
  scenarios: string[];
  json: boolean;
}

export interface HelpCommand {
  kind: "help";
}

export interface VersionCommand {
  kind: "version";
}

export type Command = RunCommand | ValidateCommand | HelpCommand | VersionCommand;

export class UsageError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "UsageError";
  }
}

export function parseArgs(argv: string[]): Command {
  const args = [...argv];
  const flags = { json: false, verbose: false, timings: false };
  const command = args.shift();

  if (command === undefined || command === "--help" || command === "-h" || command === "help") {
    return { kind: "help" };
  }
  if (command === "--version" || command === "-V" || command === "version") {
    return { kind: "version" };
  }
  if (command !== "run" && command !== "validate") {
    throw new UsageError(`unknown command '${command}'`);
  }

  const scenarios: string[] = [];
  let bin: string | undefined;
  let cwd: string | undefined;
  let timeoutMs: number | undefined;

  while (args.length > 0) {
    const arg = args.shift() as string;
    if (arg === "--json") {
      flags.json = true;
    } else if (arg === "--verbose" || arg === "-v") {
      flags.verbose = true;
    } else if (arg === "--timings") {
      flags.timings = true;
    } else if (arg === "--cli" || arg === "--bin") {
      bin = needValue(args, arg);
    } else if (arg === "--cwd") {
      cwd = needValue(args, arg);
    } else if (arg === "--timeout") {
      const raw = needValue(args, arg);
      const parsed = Number(raw);
      if (!Number.isFinite(parsed) || parsed <= 0) {
        throw new UsageError(`--timeout needs a positive number of milliseconds, got '${raw}'`);
      }
      timeoutMs = parsed;
    } else if (arg.startsWith("-")) {
      throw new UsageError(`unknown flag '${arg}'`);
    } else {
      scenarios.push(arg);
    }
  }

  if (scenarios.length === 0) {
    throw new UsageError("at least one scenario file or directory is required");
  }
  if (command === "validate") {
    return { kind: "validate", scenarios, json: flags.json };
  }
  return {
    kind: "run",
    scenarios,
    bin,
    cwd,
    json: flags.json,
    verbose: flags.verbose,
    timings: flags.timings,
    timeoutMs,
  };
}

function needValue(args: string[], flag: string): string {
  const value = args.shift();
  if (value === undefined || value.startsWith("-")) {
    throw new UsageError(`${flag} needs a value`);
  }
  return value;
}

export const USAGE = `envelope-check — validate JSON envelopes produced by the officectrl CLI.

usage:
  envelope-check run <scenario.json|dir>... [--cli <path>] [--cwd <dir>]
                                           [--json] [--verbose] [--timings]
                                           [--timeout <ms>]
  envelope-check validate <scenario.json|dir>...
  envelope-check version

environment:
  OFFICECTRL_BIN   binary used when --cli is not given (default: officectrl)

exit codes:
  0 all scenarios passed
  1 at least one step failed
  2 usage error or unreadable scenario
`;
