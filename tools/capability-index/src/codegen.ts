import type { Capability, PropertySpec } from "./schema.js";
import { FORMATS } from "./schema.js";

/**
 * Emits the committed catalog module. Output is deterministic (entries sorted
 * by format then element, properties kept in schema order) so regenerating an
 * unchanged schema tree produces an empty diff.
 */
export function emitCatalog(capabilities: readonly Capability[]): string {
  const sorted = [...capabilities].sort((left, right) => {
    const byFormat = FORMATS.indexOf(left.format) - FORMATS.indexOf(right.format);
    return byFormat !== 0 ? byFormat : left.element.localeCompare(right.element);
  });

  const lines: string[] = [];
  lines.push("// Typed catalog of the capability schemas in schemas/help.");
  lines.push("// Rebuild with `npm run generate`; the audit fails if this file drifts.");
  lines.push('import type { Capability } from "../schema.js";');
  lines.push("");
  lines.push("export const CATALOG: readonly Capability[] = [");
  for (const capability of sorted) {
    lines.push(...emitCapability(capability));
  }
  lines.push("];");
  lines.push("");
  lines.push(`export const CATALOG_SIZE = ${sorted.length};`);
  lines.push("");
  return `${lines.join("\n")}\n`;
}

function emitCapability(capability: Capability): string[] {
  const lines: string[] = [];
  lines.push("  {");
  lines.push(`    format: ${quote(capability.format)},`);
  lines.push(`    element: ${quote(capability.element)},`);
  if (capability.parent.length > 0) {
    lines.push(`    parent: [${capability.parent.map(quote).join(", ")}],`);
  } else {
    lines.push("    parent: [],");
  }
  if (capability.container) {
    lines.push("    container: true,");
  } else {
    lines.push("    container: false,");
  }
  lines.push(`    operations: [${capability.operations.map(quote).join(", ")}],`);
  lines.push(`    stablePaths: [${capability.stablePaths.map(quote).join(", ")}],`);
  if (capability.properties.length === 0) {
    lines.push("    properties: [],");
  } else {
    lines.push("    properties: [");
    for (const property of capability.properties) {
      lines.push(`      ${emitProperty(property)},`);
    }
    lines.push("    ],");
  }
  lines.push("  },");
  return lines;
}

function emitProperty(property: PropertySpec): string {
  const parts = [`name: ${quote(property.name)}`, `type: ${quote(property.type)}`];
  if (property.values !== undefined) {
    parts.push(`values: [${property.values.map(quote).join(", ")}]`);
  }
  if (property.aliases !== undefined) {
    parts.push(`aliases: [${property.aliases.map(quote).join(", ")}]`);
  }
  parts.push(`operations: [${property.operations.map(quote).join(", ")}]`);
  return `{ ${parts.join(", ")} }`;
}

function quote(value: string): string {
  return JSON.stringify(value);
}
