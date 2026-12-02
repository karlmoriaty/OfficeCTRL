import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Capability, Format } from "./schema.js";

/**
 * Property-level drift check: the hand-written guides (README.md, SKILL.md)
 * show real `officectrl ... --prop key=value` commands, but those keys are not
 * generated from the schemas. This module harvests the keys used in examples
 * and reports ones that no element of the target format declares, catching
 * renames and typos that the element-tree check cannot see.
 */

export const PROPERTY_DOC_FILES = ["README.md", "SKILL.md"] as const;

export interface PropertyReference {
  file: string;
  line: number;
  format: Format;
  key: string;
}

export interface PropertyDocFile {
  file: string;
  references: number;
  /** Logical lines that mention --prop but name no concrete .docx/.xlsx/.pptx file. */
  skipped: number;
  errors: string[];
}

export interface PropertyDocsReport {
  ok: boolean;
  files: PropertyDocFile[];
}

/**
 * Keys that are command modifiers rather than schema properties. `set` accepts
 * `--prop find=...`/`--prop regex=true` as legacy spellings, change-tracking
 * accepts the dotted `revision.*`/`trackChange.*` namespaces, and `mark` adds
 * `note`/`tofix`. None of them are element properties.
 */
const MODIFIER_KEYS = new Set(["find", "replace", "regex", "note", "tofix"]);
const MODIFIER_PREFIXES = ["revision.", "trackChange."];

const FILE_TOKEN = /(?:^|\s)([^\s"'`]+\.(?:docx|xlsx|pptx))(?=\s|$)/i;
const COMMAND = /\bofficectrl\s+(add|set)\b/;
const PROP = /--prop\s+(?:"([^"]*)"|'([^']*)'|(\S+))/g;

/** Join `\`-continued shell lines so a multi-line example is one command. */
function logicalLines(markdown: string): Array<{ line: number; text: string }> {
  const lines = markdown.split(/\r?\n/);
  const joined: Array<{ line: number; text: string }> = [];
  for (let index = 0; index < lines.length; index += 1) {
    const line = index + 1;
    let text = lines[index] ?? "";
    while (/\\\s*$/.test(text) && index + 1 < lines.length) {
      index += 1;
      text = `${text.replace(/\\\s*$/, "")} ${(lines[index] ?? "").trim()}`;
    }
    joined.push({ line, text: text.trim() });
  }
  return joined;
}

function isModifier(key: string): boolean {
  return MODIFIER_KEYS.has(key) || MODIFIER_PREFIXES.some((prefix) => key.startsWith(prefix));
}

/** Harvest `--prop` keys from every concrete writable example in the guide. */
export function parsePropertyReferences(markdown: string, file: string): {
  references: PropertyReference[];
  skipped: number;
} {
  const references: PropertyReference[] = [];
  let skipped = 0;
  for (const { line, text } of logicalLines(markdown)) {
    if (!COMMAND.test(text) || !text.includes("--prop")) {
      continue;
    }
    const match = FILE_TOKEN.exec(text);
    if (match === null) {
      skipped += 1;
      continue;
    }
    const format = match[1]!.slice(match[1]!.lastIndexOf(".") + 1).toLowerCase() as Format;
    for (const prop of text.matchAll(PROP)) {
      const value = (prop[1] ?? prop[2] ?? prop[3] ?? "").trim();
      if (value === "" || value.includes("...") || !value.includes("=")) {
        continue;
      }
      const key = value.slice(0, value.indexOf("=")).trim();
      if (key === "") {
        continue;
      }
      references.push({ file, line, format, key });
    }
  }
  return { references, skipped };
}

function declaredNames(catalog: readonly Capability[]): Map<Format, Set<string>> {
  const byFormat = new Map<Format, Set<string>>();
  for (const capability of catalog) {
    const names = byFormat.get(capability.format) ?? new Set<string>();
    for (const property of capability.properties) {
      names.add(property.name);
      for (const alias of property.aliases ?? []) {
        names.add(alias);
      }
    }
    byFormat.set(capability.format, names);
  }
  return byFormat;
}

/**
 * A dotted key is accepted when its first segment is a declared property:
 * `font.color` and `docDefaults.font` are documented generic families, while a
 * typo such as `fontt.size` still fails because `fontt` is unknown.
 */
function isDeclared(names: Set<string>, key: string): boolean {
  if (names.has(key)) {
    return true;
  }
  const dot = key.indexOf(".");
  return dot > 0 && names.has(key.slice(0, dot));
}

export function checkPropertyDocs(
  catalog: readonly Capability[],
  guides: ReadonlyArray<{ file: string; markdown: string }>,
): PropertyDocsReport {
  const byFormat = declaredNames(catalog);
  const files = guides.map((guide): PropertyDocFile => {
    const { references, skipped } = parsePropertyReferences(guide.markdown, guide.file);
    const entry: PropertyDocFile = { file: guide.file, references: references.length, skipped, errors: [] };
    for (const reference of references) {
      if (isModifier(reference.key)) {
        continue;
      }
      const names = byFormat.get(reference.format);
      if (names === undefined || !isDeclared(names, reference.key)) {
        entry.errors.push(
          `${guide.file}:${reference.line}: --prop '${reference.key}' is not a property of ${reference.format}`,
        );
      }
    }
    return entry;
  });
  return { ok: files.every((file) => file.errors.length === 0), files };
}

/** Load the guides from the repository root; missing files are ignored. */
export function loadPropertyGuides(repo: string): Array<{ file: string; markdown: string }> {
  return PROPERTY_DOC_FILES.filter((file) => existsSync(join(repo, file))).map((file) => ({
    file,
    markdown: readFileSync(join(repo, file), "utf8"),
  }));
}

export function formatPropertyDocs(report: PropertyDocsReport): string {
  const lines: string[] = [];
  for (const file of report.files) {
    lines.push(`property usages in ${file.file}: ${file.references} reference(s)${file.skipped > 0 ? `, ${file.skipped} command(s) without a file` : ""}`);
    for (const error of file.errors) {
      lines.push(`  error: ${error}`);
    }
  }
  lines.push("");
  lines.push(report.ok ? "property usages agree with the schemas" : "property usages drift from the schemas");
  return lines.join("\n");
}
