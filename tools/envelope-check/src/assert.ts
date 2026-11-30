import type { AssertionFailure, JsonValue } from "./types.js";
import { preview, resolveAll } from "./paths.js";

/**
 * The assertion vocabulary available to scenario authors. Exactly one operator
 * is allowed per assertion; the path selects the value (or values, with `[*]`)
 * it applies to.
 *
 *   { "path": "success", "equals": true }
 *   { "path": "data.results[0].children[*].text", "matches": "^\\d+$" }
 *   { "path": "data.count", "close": 42, "tolerance": 0.001 }
 */
export type Assertion =
  | { path: string; exists: true }
  | { path: string; absent: true }
  | { path: string; equals: JsonValue }
  | { path: string; oneOf: JsonValue[] }
  | { path: string; close: number; tolerance?: number }
  | { path: string; matches: string; flags?: string }
  | { path: string; contains: string }
  | { path: string; length: number };

const OPERATORS = ["exists", "absent", "equals", "oneOf", "close", "matches", "contains", "length"] as const;

export function assertionOperator(assertion: Assertion): string {
  const found = OPERATORS.filter((operator) => operator in assertion);
  if (found.length !== 1) {
    throw new Error(
      found.length === 0
        ? `assertion on '${assertion.path}' has no operator`
        : `assertion on '${assertion.path}' combines ${found.join(", ")}`,
    );
  }
  return found[0] as string;
}

export function applyAssertion(root: JsonValue, assertion: Assertion): AssertionFailure[] {
  const operator = assertionOperator(assertion);
  const matches = resolveAll(root, assertion.path);

  if (operator === "absent") {
    if (matches.length === 0) {
      return [];
    }
    return [{ path: assertion.path, detail: `expected no value, found ${preview(matches[0] as JsonValue)}` }];
  }
  if (operator === "exists") {
    if (matches.length === 0) {
      return [{ path: assertion.path, detail: "path does not exist" }];
    }
    return [];
  }
  if (matches.length === 0) {
    return [{ path: assertion.path, detail: `path does not exist (wanted ${operator})` }];
  }

  const failures: AssertionFailure[] = [];
  for (const value of matches) {
    const detail = checkValue(value, assertion);
    if (detail !== undefined) {
      failures.push({ path: assertion.path, detail });
    }
  }
  return failures;
}

function checkValue(value: JsonValue, assertion: Assertion): string | undefined {
  if ("equals" in assertion) {
    return deepEqual(value, assertion.equals)
      ? undefined
      : `expected ${preview(assertion.equals)}, got ${preview(value)}`;
  }
  if ("oneOf" in assertion) {
    return assertion.oneOf.some((candidate) => deepEqual(value, candidate))
      ? undefined
      : `expected one of ${preview(assertion.oneOf as JsonValue)}, got ${preview(value)}`;
  }
  if ("close" in assertion) {
    if (typeof value !== "number") {
      return `expected a number, got ${preview(value)}`;
    }
    const tolerance = assertion.tolerance ?? 1e-9;
    const delta = Math.abs(value - assertion.close);
    return delta <= tolerance
      ? undefined
      : `expected ${assertion.close} ±${tolerance}, got ${value} (off by ${delta})`;
  }
  if ("matches" in assertion) {
    if (typeof value !== "string") {
      return `expected a string, got ${preview(value)}`;
    }
    const pattern = compile(assertion.matches, assertion.flags);
    if (pattern.ok === false) {
      return pattern.detail;
    }
    return pattern.regex.test(value) ? undefined : `${preview(value)} does not match /${assertion.matches}/`;
  }
  if ("contains" in assertion) {
    if (typeof value === "string") {
      return value.includes(assertion.contains) ? undefined : `${preview(value)} does not contain ${preview(assertion.contains)}`;
    }
    if (Array.isArray(value)) {
      return value.some((item) => deepEqual(item, assertion.contains))
        ? undefined
        : `${preview(value)} does not contain ${preview(assertion.contains)}`;
    }
    return `expected a string or array, got ${preview(value)}`;
  }
  if ("length" in assertion) {
    if (Array.isArray(value) || typeof value === "string") {
      return value.length === assertion.length
        ? undefined
        : `expected length ${assertion.length}, got ${value.length}`;
    }
    return `expected a string or array, got ${preview(value)}`;
  }
  return "unknown assertion operator";
}

function compile(source: string, flags: string | undefined): { ok: true; regex: RegExp } | { ok: false; detail: string } {
  try {
    return { ok: true, regex: new RegExp(source, flags) };
  } catch (error) {
    return { ok: false, detail: `invalid regex '${source}': ${error instanceof Error ? error.message : String(error)}` };
  }
}

export function deepEqual(left: JsonValue, right: JsonValue): boolean {
  if (left === right) {
    return true;
  }
  if (Array.isArray(left) || Array.isArray(right)) {
    if (!Array.isArray(left) || !Array.isArray(right) || left.length !== right.length) {
      return false;
    }
    return left.every((item, index) => deepEqual(item, right[index] as JsonValue));
  }
  if (typeof left === "object" && left !== null && typeof right === "object" && right !== null) {
    const leftKeys = Object.keys(left).sort();
    const rightKeys = Object.keys(right).sort();
    if (leftKeys.length !== rightKeys.length) {
      return false;
    }
    return leftKeys.every((key, index) => key === rightKeys[index] && deepEqual(left[key] as JsonValue, right[key] as JsonValue));
  }
  return false;
}
