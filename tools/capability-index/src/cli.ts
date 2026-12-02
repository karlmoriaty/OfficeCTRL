#!/usr/bin/env node
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { find, search, summarize, byFormat } from "./capability.js";
import { formatAudit, audit } from "./audit.js";
import { emitCatalog } from "./codegen.js";
import { loadSchemas, type LoadedSchemas } from "./load.js";
import { REFERENCE_FORMATS, checkReferenceDocs, defaultRepoRoot, formatDrift } from "./reference-docs.js";
import { checkPropertyDocs, formatPropertyDocs, loadPropertyGuides } from "./property-docs.js";
import type { Capability, Format } from "./schema.js";

const VERSION = "0.1.0";
const USAGE = `capability-index — typed catalog for the officectrl capability schemas.

usage:
  capability-index generate [--root <schemas/help>] [--out <file>]
  capability-index audit    [--root <schemas/help>] [--json]
  capability-index docs     [--root <repo>] [--json]
  capability-index list     [--format docx|xlsx|pptx]
  capability-index show     <format> <element>
  capability-index search   <term>
  capability-index version
`;

export function defaultRoot(): string {
  let current = process.cwd();
  for (;;) {
    const candidate = join(current, "schemas", "help");
    if (existsSync(candidate)) {
      return candidate;
    }
    const parent = dirname(current);
    if (parent === current) {
      throw new Error("could not find schemas/help above the current directory");
    }
    current = parent;
  }
}

function toolSourceDir(): string {
  return fileURLToPath(new URL("../../src/generated/", import.meta.url));
}

function main(argv: string[]): number {
  const [command, ...rest] = argv;
  if (command === undefined || command === "--help" || command === "-h") {
    process.stdout.write(USAGE);
    return 0;
  }
  if (command === "version" || command === "--version" || command === "-V") {
    process.stdout.write(`capability-index ${VERSION}\n`);
    return 0;
  }

  const json = rest.includes("--json");
  const args = rest.filter((arg) => !arg.startsWith("--"));
  const flag = (name: string): string | undefined => {
    const index = rest.indexOf(name);
    return index >= 0 ? rest[index + 1] : undefined;
  };

  try {
    if (command === "generate") {
      const loaded = loadOk(flag("--root"));
      const out = flag("--out") ?? join(toolSourceDir(), "catalog.ts");
      mkdirSync(dirname(out), { recursive: true });
      writeFileSync(out, emitCatalog(loaded.capabilities));
      const summary = summarize(loaded.capabilities);
      process.stdout.write(
        `wrote ${out}: ${summary.capabilities} capabilities, ${summary.properties} properties\n`,
      );
      return 0;
    }
    if (command === "audit") {
      const root = flag("--root") ?? defaultRoot();
      const loaded = loadSchemas(root);
      const result = audit(loaded.capabilities, loaded.shared);
      if (json) {
        process.stdout.write(
          `${JSON.stringify(
            {
              ok: result.errors.length === 0 && loaded.issues.length === 0,
              capabilities: loaded.capabilities.length,
              shared: loaded.shared.length,
              errors: [...loaded.issues.map((issue) => ({ severity: "error", location: "load", detail: issue })), ...result.errors],
              warnings: result.warnings,
              types: Object.fromEntries(result.types),
            },
            null,
            2,
          )}\n`,
        );
      } else {
        if (loaded.issues.length > 0) {
          process.stderr.write(`${loaded.issues.join("\n")}\n`);
        }
        process.stdout.write(
          `${formatAudit(result, { capabilities: loaded.capabilities.length, shared: loaded.shared.length }, {
            warnLimit: rest.includes("--verbose") ? Number.POSITIVE_INFINITY : undefined,
          })}\n`,
        );
      }
      return result.errors.length === 0 && loaded.issues.length === 0 ? 0 : 1;
    }
    if (command === "docs") {
      const repo = flag("--root") ?? defaultRepoRoot();
      const loaded = loadOk(join(repo, "schemas", "help"));
      const docs = REFERENCE_FORMATS.map((format) => ({
        format,
        markdown: readFileSync(join(repo, "docs", "reference", `${format}.md`), "utf8"),
      }));
      const report = checkReferenceDocs(loaded.capabilities, docs);
      const properties = checkPropertyDocs(loaded.capabilities, loadPropertyGuides(repo));
      const ok = report.ok && properties.ok;
      if (json) {
        process.stdout.write(`${JSON.stringify({ ...report, ok, properties }, null, 2)}\n`);
      } else {
        process.stdout.write(`${formatDrift(report)}\n`);
        process.stdout.write(`${formatPropertyDocs(properties)}\n`);
      }
      return ok ? 0 : 1;
    }
    if (command === "list") {
      const loaded = loadSchemas(defaultRoot());
      const format = flag("--format");
      const entries = format === undefined ? loaded.capabilities : byFormat(loaded.capabilities, format as Format);
      for (const capability of entries) {
        process.stdout.write(
          `${capability.format.padEnd(5)} ${capability.element.padEnd(22)} ${String(capability.properties.length).padStart(3)} props  ${capability.operations.join(",")}\n`,
        );
      }
      return 0;
    }
    if (command === "show") {
      const [format, element] = args;
      if (format === undefined || element === undefined) {
        process.stderr.write("usage: capability-index show <format> <element>\n");
        return 2;
      }
      const loaded = loadSchemas(defaultRoot());
      const capability = find(loaded.capabilities, format, element);
      if (capability === undefined) {
        process.stderr.write(`error: unknown element '${element}' in ${format}\n`);
        return 1;
      }
      process.stdout.write(describe(capability));
      return 0;
    }
    if (command === "search") {
      const term = args[0];
      if (term === undefined) {
        process.stderr.write("usage: capability-index search <term>\n");
        return 2;
      }
      const loaded = loadSchemas(defaultRoot());
      const hits = search(loaded.capabilities, term);
      for (const hit of hits) {
        process.stdout.write(
          `${hit.capability.format}/${hit.capability.element}  ${hit.property.name} (${hit.property.type})\n`,
        );
      }
      process.stdout.write(`\n${hits.length} match(es) for '${term}'\n`);
      return hits.length > 0 ? 0 : 1;
    }
    process.stderr.write(`unknown command '${command}'\n\n${USAGE}`);
    return 2;
  } catch (error) {
    process.stderr.write(`error: ${error instanceof Error ? error.message : String(error)}\n`);
    return 1;
  }
}

function loadOk(root: string | undefined): LoadedSchemas {
  const loaded = loadSchemas(root ?? defaultRoot());
  if (loaded.issues.length > 0) {
    throw new Error(`schema problems:\n${loaded.issues.join("\n")}`);
  }
  return loaded;
}

function describe(capability: Capability): string {
  const lines: string[] = [];
  lines.push(`${capability.format}/${capability.element}`);
  if (capability.parent.length > 0) {
    lines.push(`parent      ${capability.parent.join(", ")}`);
  }
  lines.push(`container   ${capability.container ? "yes" : "no"}`);
  lines.push(`operations  ${capability.operations.join(", ")}`);
  lines.push(`paths       ${capability.stablePaths.join(", ")}`);
  lines.push("");
  for (const property of capability.properties) {
    const extras: string[] = [];
    if (property.aliases !== undefined) {
      extras.push(`aliases: ${property.aliases.join(", ")}`);
    }
    if (property.values !== undefined) {
      extras.push(`values: ${property.values.join("|")}`);
    }
    lines.push(
      `  ${property.name.padEnd(26)} ${property.type.padEnd(10)} [${property.operations.join(",")}]${
        extras.length > 0 ? `  ${extras.join("  ")}` : ""
      }`,
    );
  }
  lines.push("");
  lines.push(`${capability.properties.length} property/properties`);
  return `${lines.join("\n")}\n`;
}

process.exitCode = main(process.argv.slice(2));
