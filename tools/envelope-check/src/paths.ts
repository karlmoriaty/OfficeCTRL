import type { JsonValue } from "./types.js";

/**
 * Paths address one value inside an envelope without writing code:
 *
 *   success
 *   data.results[0].children[0].text
 *   data.results[*].children[0].path        -> every match
 *   data["weird.key"]
 *
 * A wildcard segment expands to every element; the caller decides whether one
 * match or all matches must satisfy an assertion.
 */

export class PathError extends Error {
  constructor(message: string) {
    super(message);
    this.name = "PathError";
  }
}

interface Segment {
  key?: string;
  index?: number;
  wildcard?: boolean;
}

export function parsePath(path: string): Segment[] {
  if (path.trim() === "") {
    throw new PathError("path is empty");
  }
  const segments: Segment[] = [];
  let i = 0;
  const text = path;
  let expectKey = true;

  while (i < text.length) {
    const ch = text[i];
    if (ch === ".") {
      if (expectKey) {
        throw new PathError(`empty key in path '${path}'`);
      }
      expectKey = true;
      i += 1;
      continue;
    }
    if (ch === "]") {
      throw new PathError(`unexpected ']' in path '${path}'`);
    }
    if (ch === "[") {
      if (expectKey && segments.length > 0) {
        throw new PathError(`missing '.' before '[' in path '${path}'`);
      }
      const close = text.indexOf("]", i);
      if (close < 0) {
        throw new PathError(`unterminated '[' in path '${path}'`);
      }
      const inner = text.slice(i + 1, close).trim();
      i = close + 1;
      if (inner === "*") {
        segments.push({ wildcard: true });
      } else if (
        (inner.startsWith("'") && inner.endsWith("'")) ||
        (inner.startsWith('"') && inner.endsWith('"'))
      ) {
        segments.push({ key: inner.slice(1, -1) });
      } else if (/^\d+$/.test(inner)) {
        segments.push({ index: Number(inner) });
      } else if (inner !== "") {
        segments.push({ key: inner });
      } else {
        throw new PathError(`empty brackets in path '${path}'`);
      }
      expectKey = false;
      continue;
    }
    if (!expectKey) {
      throw new PathError(`missing '.' before '${ch}' in path '${path}'`);
    }
    let end = i;
    while (end < text.length && text[end] !== "." && text[end] !== "[" && text[end] !== "]") {
      end += 1;
    }
    const key = text.slice(i, end);
    if (key === "") {
      throw new PathError(`empty key in path '${path}'`);
    }
    segments.push({ key });
    expectKey = false;
    i = end;
  }

  if (expectKey && text.length > 0) {
    throw new PathError(`path '${path}' ends with '.'`);
  }
  if (segments.length === 0) {
    throw new PathError(`path '${path}' has no segments`);
  }
  return segments;
}

/**
 * Resolve a path to every matching value. A path without wildcards yields at
 * most one value; a path with wildcards may yield many (possibly zero).
 */
export function resolveAll(root: JsonValue, path: string): JsonValue[] {
  const segments = parsePath(path);
  let current: JsonValue[] = [root];

  for (const segment of segments) {
    const next: JsonValue[] = [];
    for (const value of current) {
      if (segment.wildcard) {
        if (Array.isArray(value)) {
          next.push(...value);
        } else if (typeof value === "object" && value !== null) {
          next.push(...Object.values(value));
        }
        continue;
      }
      if (segment.index !== undefined) {
        if (Array.isArray(value)) {
          const item = value[segment.index];
          if (item !== undefined) {
            next.push(item);
          }
        }
        continue;
      }
      if (typeof value === "object" && value !== null && !Array.isArray(value)) {
        const item = value[segment.key as string];
        if (item !== undefined) {
          next.push(item);
        }
      }
    }
    current = next;
    if (current.length === 0) {
      break;
    }
  }
  return current;
}

export function hasWildcard(path: string): boolean {
  return parsePath(path).some((segment) => segment.wildcard === true);
}

/** Compact, deterministic rendering used in failure messages. */
export function preview(value: JsonValue, limit = 120): string {
  const text = JSON.stringify(value);
  if (text === undefined) {
    return "undefined";
  }
  return text.length <= limit ? text : `${text.slice(0, limit - 1)}…`;
}
