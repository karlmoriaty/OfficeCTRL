import { spawnSync } from "node:child_process";
import type { CliInvoker, CommandResult } from "./types.js";

export interface SpawnInvokerOptions {
  bin: string;
  cwd?: string;
  env?: NodeJS.ProcessEnv;
  timeoutMs?: number;
  /** Mirror child stdout/stderr, useful when debugging a failing scenario. */
  echo?: boolean;
}

/**
 * Runs the real CLI. The binary is invoked without a shell on every platform
 * except for Windows `.cmd`/`.bat` shims, which the OS refuses to execute
 * directly; scenario arguments therefore reach the CLI unchanged.
 */
export class SpawnInvoker implements CliInvoker {
  private readonly options: SpawnInvokerOptions;

  constructor(options: SpawnInvokerOptions) {
    this.options = options;
  }

  async run(args: string[], timeoutMs?: number): Promise<CommandResult> {
    const started = Date.now();
    const needsShell = process.platform === "win32" && /\.(cmd|bat)$/i.test(this.options.bin);
    const result = spawnSync(this.options.bin, args, {
      cwd: this.options.cwd,
      env: { ...process.env, ...this.options.env },
      encoding: "utf8",
      timeout: timeoutMs ?? this.options.timeoutMs ?? 120_000,
      windowsHide: true,
      shell: needsShell,
    });
    const durationMs = Date.now() - started;

    if (result.error !== undefined) {
      throw new Error(`cannot run '${this.options.bin}': ${result.error.message}`);
    }
    const stdout = result.stdout ?? "";
    const stderr = result.stderr ?? "";
    if (this.options.echo === true) {
      if (stdout !== "") {
        process.stdout.write(stdout);
      }
      if (stderr !== "") {
        process.stderr.write(stderr);
      }
    }
    return {
      args,
      exitCode: result.status,
      signal: result.signal,
      stdout,
      stderr,
      durationMs,
    };
  }
}

/** Handy for tests and for `--dry-run`: records invocations, returns canned results. */
export class ScriptedInvoker implements CliInvoker {
  readonly calls: string[][] = [];
  private readonly queue: CommandResult[];

  constructor(results: CommandResult[]) {
    this.queue = [...results];
  }

  async run(args: string[], _timeoutMs?: number): Promise<CommandResult> {
    this.calls.push(args);
    const next = this.queue.shift();
    if (next === undefined) {
      throw new Error(`ScriptedInvoker ran out of results for: ${args.join(" ")}`);
    }
    return next;
  }
}

export function result(stdout: string, exitCode = 0, stderr = ""): CommandResult {
  return { args: [], exitCode, signal: null, stdout, stderr, durationMs: 1 };
}
