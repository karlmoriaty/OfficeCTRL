import { readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { parseScenario, ScenarioError, type Scenario } from "./scenario.js";

/** Expand files and directories (one level, `*.json`) into parsed scenarios. */
export function loadScenarios(paths: string[]): Scenario[] {
  const files: string[] = [];
  for (const path of paths) {
    const absolute = resolve(path);
    const stats = statSync(absolute);
    if (stats.isDirectory()) {
      const entries = readdirSync(absolute, { withFileTypes: true })
        .filter((entry) => entry.isFile() && entry.name.endsWith(".json"))
        .map((entry) => join(absolute, entry.name))
        .sort();
      files.push(...entries);
    } else {
      files.push(absolute);
    }
  }
  if (files.length === 0) {
    throw new Error("no scenario files found");
  }
  return files.map((file) => {
    let raw: unknown;
    try {
      raw = JSON.parse(readFileSync(file, "utf8"));
    } catch (error) {
      throw new ScenarioError(basename(file), [
        `cannot read JSON: ${error instanceof Error ? error.message : String(error)}`,
      ]);
    }
    return parseScenario(raw, basename(file));
  });
}
