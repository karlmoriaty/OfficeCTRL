import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Capability, Format } from "./schema.js";

/**
 * Drift check between the generated catalog and the hand-published reference
 * pages. `docs/reference/*.md` each carry an element tree copied from
 * `officectrl help <format>`; the catalog is built from the schema JSON. Both
 * describe the same surface, so a name in one and not the other means one of
 * them rotted.
 *
 * The help tree spells group elements the way the CLI prints them
 * (`table-row`, `fieldChar`) while the schema uses the canonical element name
 * (`row`, `fieldChar`); names are compared case-insensitively after dropping a
 * leading `table-`, which is the only systematic difference.
 */

export const REFERENCE_FORMATS: readonly Format[] = ["docx", "xlsx", "pptx"];

export interface FormatDrift {
  format: Format;
  documented: string[];
  modeled: number;
  errors: string[];
  warnings: string[];
}

export interface DriftReport {
  ok: boolean;
  formats: FormatDrift[];
}

/** Walk up from the working directory to the repo that holds both sides. */
export function defaultRepoRoot(): string {
  let current = process.cwd();
  for (;;) {
    if (existsSync(join(current, "docs", "reference")) && existsSync(join(current, "schemas", "help"))) {
      return current;
    }
    const parent = dirname(current);
    if (parent === current) {
      throw new Error("could not find docs/reference and schemas/help above the current directory");
    }
    current = parent;
  }
}

export function normalizeElementName(name: string): string {
  return name.replace(/^table-/, "").toLowerCase();
}

/** Extract the element names from the ```text tree under `## Elements`. */
export function parseElementTree(markdown: string): string[] | undefined {
  const heading = /^## Elements[ \t]*$/m.exec(markdown);
  if (heading === null) {
    return undefined;
  }
  const rest = markdown.slice(heading.index + heading[0].length);
  const fence = /```text\r?\n([\s\S]*?)\r?\n```/.exec(rest);
  if (fence === null) {
    return undefined;
  }
  const names: string[] = [];
  for (const raw of (fence[1] ?? "").split(/\r?\n/)) {
    const line = raw.trim();
    if (line.length === 0 || /^Elements for \w+:$/.test(line) || /^Run 'officectrl help/.test(line)) {
      continue;
    }
    names.push(line);
  }
  return names;
}

export function checkReferenceDocs(
  catalog: readonly Capability[],
  docs: ReadonlyArray<{ format: Format; markdown: string }>,
): DriftReport {
  const provided = REFERENCE_FORMATS.filter((format) => docs.some((doc) => doc.format === format));
  const formats = provided.map((format): FormatDrift => {
    const markdown = docs.find((doc) => doc.format === format)?.markdown ?? "";
    const documented = parseElementTree(markdown);
    const entry: FormatDrift = { format, documented: documented ?? [], modeled: 0, errors: [], warnings: [] };
    if (documented === undefined) {
      entry.errors.push("no '## Elements' tree with a ```text block was found");
      return entry;
    }

    const modeled = catalog.filter((capability) => capability.format === format);
    entry.modeled = modeled.length;
    const modeledByKey = new Map(modeled.map((capability) => [normalizeElementName(capability.element), capability.element]));
    const documentedKeys = new Set<string>();
    for (const name of documented) {
      const key = normalizeElementName(name);
      documentedKeys.add(key);
      if (!modeledByKey.has(key)) {
        entry.errors.push(`documented element '${name}' is not in the catalog`);
      }
    }
    for (const [key, element] of modeledByKey) {
      if (!documentedKeys.has(key)) {
        entry.warnings.push(`catalog element '${element}' is missing from the docs tree`);
      }
    }
    return entry;
  });

  return { ok: formats.every((format) => format.errors.length === 0), formats };
}

export function formatDrift(report: DriftReport): string {
  const lines: string[] = [];
  for (const format of report.formats) {
    lines.push(
      `${format.format.padEnd(5)} ${format.documented.length} documented, ${format.modeled} modeled${
        format.errors.length === 0 ? "" : ` - ${format.errors.length} error(s)`
      }`,
    );
    for (const error of format.errors) {
      lines.push(`  error  ${error}`);
    }
    for (const warning of format.warnings) {
      lines.push(`  warn   ${warning}`);
    }
  }
  lines.push(report.ok ? "ok: every documented element exists in the catalog" : "reference docs drift from the catalog");
  return lines.join("\n");
}
