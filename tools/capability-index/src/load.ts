import { readdirSync, readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { FORMATS, normalizeSchema, type Capability, type Format } from "./schema.js";

export interface LoadedSchemas {
  capabilities: Capability[];
  /** Anything that could not be normalised, with the offending file. */
  issues: string[];
  shared: Array<{ file: string; properties: number }>;
}

const SHARED_DIR = "_shared";

/**
 * Read `schemas/help`, which is laid out as `<root>/<format>/<element>.json`
 * plus a `_shared` directory of property fragments that are pasted into
 * several elements and are therefore not capabilities themselves.
 */
export function loadSchemas(root: string): LoadedSchemas {
  const base = resolve(root);
  const capabilities: Capability[] = [];
  const issues: string[] = [];
  const shared: Array<{ file: string; properties: number }> = [];
  const fragments = new Map<string, Record<string, unknown>>();

  let sharedEntries: import("node:fs").Dirent[];
  try {
    sharedEntries = readdirSync(join(base, SHARED_DIR), { withFileTypes: true });
  } catch {
    sharedEntries = [];
  }
  for (const entry of sharedEntries) {
    if (!entry.isFile() || !entry.name.endsWith(".json")) {
      continue;
    }
    const file = join(base, SHARED_DIR, entry.name);
    const source = relative(base, file).replaceAll("\\", "/");
    const parsed = readJson(file, source, issues);
    if (parsed === undefined) {
      continue;
    }
    const properties = (parsed as { properties?: unknown }).properties;
    if (typeof properties !== "object" || properties === null) {
      issues.push(`${source}: shared fragment needs a properties object`);
      continue;
    }
    fragments.set(entry.name.slice(0, -".json".length), properties as Record<string, unknown>);
    shared.push({ file: source, properties: Object.keys(properties as object).length });
  }

  const resolveShared = (name: string): Record<string, unknown> | undefined =>
    fragments.get(name.replace(/^_shared\//, ""));

  for (const format of FORMATS) {
    let entries;
    try {
      entries = readdirSync(join(base, format), { withFileTypes: true });
    } catch {
      issues.push(`${format}: directory is missing under ${base}`);
      continue;
    }
    for (const entry of entries) {
      if (!entry.isFile() || !entry.name.endsWith(".json")) {
        continue;
      }
      const file = join(base, format, entry.name);
      const source = relative(base, file).replaceAll("\\", "/");
      const parsed = readJson(file, source, issues);
      if (parsed === undefined) {
        continue;
      }
      const normalized = normalizeSchema(parsed, source, resolveShared);
      if (!normalized.ok) {
        issues.push(...normalized.issues);
        continue;
      }
      if (normalized.capability.format !== (format as Format)) {
        issues.push(`${source}: format '${normalized.capability.format}' does not match directory '${format}'`);
        continue;
      }
      capabilities.push(normalized.capability);
    }
  }

  capabilities.sort((left, right) =>
    left.format === right.format ? left.element.localeCompare(right.element) : FORMATS.indexOf(left.format) - FORMATS.indexOf(right.format),
  );
  shared.sort((left, right) => left.file.localeCompare(right.file));
  return { capabilities, issues, shared };
}

function readJson(file: string, source: string, issues: string[]): unknown | undefined {
  try {
    return JSON.parse(readFileSync(file, "utf8"));
  } catch (error) {
    issues.push(`${source}: ${error instanceof Error ? error.message : String(error)}`);
    return undefined;
  }
}
