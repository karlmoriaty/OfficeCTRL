import type { Envelope, EnvelopeProblem, JsonObject, JsonValue, ParsedEnvelope } from "./types.js";
import { isJsonObject } from "./types.js";

/**
 * The envelope contract every `--json` command must honour:
 *
 *   { "success": true,  "data": <any> }
 *   { "success": false, "error": { "code": <string>, "error": <string> } }
 *
 * OfficeCTRL names the human-readable failure text `error.error`; a generic
 * `error.message` is accepted as well so scenarios can also validate other
 * envelope-speaking tools. Everything else in `data` is command-specific and
 * is checked with assertions. `data` may accompany a failure (e.g. partial
 * batch results), so its presence is not an error there.
 */
export function validateEnvelope(value: JsonValue): EnvelopeProblem[] {
  const problems: EnvelopeProblem[] = [];
  if (!isJsonObject(value)) {
    problems.push({ path: "$", detail: `expected a JSON object, got ${describe(value)}` });
    return problems;
  }
  const object = value as JsonObject;
  if (typeof object.success !== "boolean") {
    problems.push({ path: "success", detail: `expected a boolean, got ${describe(object.success)}` });
    return problems;
  }

  if (object.success === false) {
    const error = object.error;
    if (error === undefined) {
      // `batch` reports per-item failures inside `data.results` and omits the
      // envelope-level error object; such a payload is still a valid failure.
      const data = object.data;
      if (!(isJsonObject(data) && Array.isArray(data.results))) {
        problems.push({
          path: "error",
          detail: "a failed envelope must include an error object (or batch-style data.results)",
        });
      }
      return problems;
    }
    if (typeof error === "string") {
      problems.push({ path: "error", detail: "error must be an object with code and a message, not a bare string" });
      return problems;
    }
    if (!isJsonObject(error)) {
      problems.push({ path: "error", detail: `expected an object, got ${describe(error)}` });
      return problems;
    }
    const message =
      typeof error.error === "string" ? error.error : typeof error.message === "string" ? error.message : undefined;
    if (message === undefined || message.length === 0) {
      problems.push({ path: "error", detail: "missing or empty failure text (expected 'error.error' or 'error.message')" });
    }
    if (error.code !== undefined && typeof error.code !== "string") {
      problems.push({ path: "error.code", detail: `expected a string, got ${describe(error.code)}` });
    }
  }

  if (object.success === true && object.error !== undefined && object.error !== null) {
    problems.push({ path: "error", detail: "a successful envelope must not carry an error" });
  }

  return problems;
}

/**
 * Parse stdout as an envelope. Real commands occasionally print a banner or a
 * warning before the JSON, so the parser takes the outermost object/array span
 * instead of insisting that stdout is pure JSON.
 */
export function parseEnvelope(stdout: string): ParsedEnvelope {
  const trimmed = stdout.trim();
  if (trimmed === "") {
    return { ok: false, problems: [], parseError: "stdout is empty" };
  }
  const candidates = [trimmed];
  const firstBrace = trimmed.indexOf("{");
  const lastBrace = trimmed.lastIndexOf("}");
  if (firstBrace >= 0 && lastBrace > firstBrace && firstBrace !== 0) {
    candidates.push(trimmed.slice(firstBrace, lastBrace + 1));
  }

  let parsed: JsonValue | undefined;
  let lastError = "";
  for (const candidate of candidates) {
    try {
      parsed = JSON.parse(candidate) as JsonValue;
      break;
    } catch (error) {
      lastError = error instanceof Error ? error.message : String(error);
    }
  }
  if (parsed === undefined) {
    return { ok: false, problems: [], parseError: `stdout is not JSON: ${lastError}` };
  }

  const problems = validateEnvelope(parsed);
  const envelope = isJsonObject(parsed) && typeof parsed.success === "boolean" ? (parsed as Envelope) : undefined;
  return { ok: problems.length === 0 && envelope !== undefined, envelope, problems };
}

export function describe(value: JsonValue | undefined): string {
  if (value === undefined) {
    return "undefined";
  }
  if (value === null) {
    return "null";
  }
  if (Array.isArray(value)) {
    return `array(${value.length})`;
  }
  return typeof value;
}
