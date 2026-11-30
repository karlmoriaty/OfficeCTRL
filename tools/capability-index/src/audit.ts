import type { Capability } from "./schema.js";

/**
 * Consistency checks across the whole schema set. Errors are contract
 * violations (two files claim the same element, an enum has no values,
 * duplicates inside one element); warnings are judgement calls that the
 * schema authors should look at but that do not break the catalog.
 */
export interface AuditIssue {
  severity: "error" | "warning";
  location: string;
  detail: string;
}

export interface AuditResult {
  errors: AuditIssue[];
  warnings: AuditIssue[];
  types: Map<string, number>;
  operations: Map<string, number>;
}

const NAME = /^[A-Za-z0-9_.{}\-<>]+$/;
const PLACEHOLDER = /[{}<>]/;

export function audit(capabilities: readonly Capability[], shared: Array<{ file: string; properties: number }>): AuditResult {
  const errors: AuditIssue[] = [];
  const warnings: AuditIssue[] = [];
  const types = new Map<string, number>();
  const operations = new Map<string, number>();
  const seen = new Map<string, string>();

  for (const capability of capabilities) {
    const location = `${capability.format}/${capability.element}`;
    const key = `${capability.format}/${capability.element}`;
    const previous = seen.get(key);
    if (previous !== undefined) {
      errors.push({ severity: "error", location, detail: `duplicate element (also in ${previous})` });
    } else {
      seen.set(key, location);
    }

    if (capability.operations.length === 0) {
      warnings.push({ severity: "warning", location, detail: "no operations enabled" });
    }
    for (const operation of capability.operations) {
      operations.set(operation, (operations.get(operation) ?? 0) + 1);
    }
    if (capability.stablePaths.length === 0 && !capability.container) {
      warnings.push({ severity: "warning", location, detail: "no stable path documented" });
    }

    const names = new Set<string>();
    const aliases = new Map<string, string>();
    for (const property of capability.properties) {
      if (!NAME.test(property.name)) {
        errors.push({ severity: "error", location, detail: `property '${property.name}' has an unsupported name` });
      } else if (PLACEHOLDER.test(property.name)) {
        warnings.push({ severity: "warning", location, detail: `property '${property.name}' is a dynamic placeholder` });
      }
      if (names.has(property.name)) {
        errors.push({ severity: "error", location, detail: `property '${property.name}' appears twice` });
      }
      names.add(property.name);
      types.set(property.type, (types.get(property.type) ?? 0) + 1);
      for (const alias of property.aliases ?? []) {
        if (!NAME.test(alias)) {
          errors.push({ severity: "error", location, detail: `alias '${alias}' of '${property.name}' has an unsupported name` });
        }
        const owner = aliases.get(alias);
        if (owner !== undefined && owner !== property.name) {
          warnings.push({
            severity: "warning",
            location,
            detail: `alias '${alias}' is documented for both '${owner}' and '${property.name}'`,
          });
        }
        aliases.set(alias, property.name);
      }
    }
    for (const property of capability.properties) {
      if (property.type === "enum" && (property.values === undefined || property.values.length === 0)) {
        warnings.push({
          severity: "warning",
          location,
          detail: property.operations.length === 0
            ? `enum property '${property.name}' documents no values and no operations`
            : `enum property '${property.name}' has no values`,
        });
      }
      if (property.type !== "enum" && property.values !== undefined) {
        warnings.push({
          severity: "warning",
          location,
          detail: `property '${property.name}' lists values although its type is '${property.type}'`,
        });
      }
    }
    for (const [alias, owner] of aliases) {
      if (names.has(alias) && alias !== owner) {
        warnings.push({
          severity: "warning",
          location,
          detail: `alias '${alias}' of '${owner}' shadows another property`,
        });
      }
    }
  }

  for (const fragment of shared) {
    if (fragment.properties === 0) {
      warnings.push({
        severity: "warning",
        location: fragment.file,
        detail: "fragment has no properties and is therefore only an inheritance anchor",
      });
    }
  }

  return { errors, warnings, types, operations };
}

export function formatAudit(
  result: AuditResult,
  counts: { capabilities: number; shared: number },
  options: { warnLimit?: number } = {},
): string {
  const lines: string[] = [];
  lines.push(`capabilities  ${counts.capabilities}`);
  lines.push(`shared        ${counts.shared}`);
  lines.push(
    `property types ${[...result.types.entries()]
      .sort((a, b) => b[1] - a[1])
      .map(([type, count]) => `${type}=${count}`)
      .join(" ")}`,
  );
  if (result.operations.size > 0) {
    lines.push(`operations    ${[...result.operations.entries()].map(([op, count]) => `${op}=${count}`).join(" ")}`);
  }
  const warnLimit = options.warnLimit ?? 15;
  for (const issue of result.errors) {
    lines.push(`error ${issue.location}: ${issue.detail}`);
  }
  for (const issue of result.warnings.slice(0, warnLimit)) {
    lines.push(`warn  ${issue.location}: ${issue.detail}`);
  }
  if (result.warnings.length > warnLimit) {
    lines.push(`warn  … ${result.warnings.length - warnLimit} more warning(s); rerun with --verbose to list them`);
  }
  lines.push("");
  lines.push(`${result.errors.length} error(s), ${result.warnings.length} warning(s)`);
  return lines.join("\n");
}
