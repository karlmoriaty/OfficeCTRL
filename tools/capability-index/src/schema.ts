/**
 * Normalisation of one capability schema file (`schemas/help/<format>/<element>.json`).
 * The published schemas are hand-maintained JSON; this module turns them into
 * the small, uniform shape the catalog and the audit consume.
 */

export const FORMATS = ["docx", "xlsx", "pptx"] as const;
export type Format = (typeof FORMATS)[number];

export const OPERATIONS = ["add", "set", "get", "query", "remove"] as const;
export type Operation = (typeof OPERATIONS)[number];

export interface PropertySpec {
  name: string;
  type: string;
  values?: string[];
  aliases?: string[];
  operations: Operation[];
}

export interface Capability {
  format: Format;
  element: string;
  parent: string[];
  container?: boolean;
  operations: Operation[];
  stablePaths: string[];
  properties: PropertySpec[];
}

export type Normalized = { ok: true; capability: Capability } | { ok: false; issues: string[] };

export function isFormat(value: unknown): value is Format {
  return typeof value === "string" && (FORMATS as readonly string[]).includes(value);
}

function stringList(value: unknown, where: string, issues: string[]): string[] {
  if (value === undefined) {
    return [];
  }
  if (!Array.isArray(value) || value.some((item) => typeof item !== "string")) {
    issues.push(`${where} must be an array of strings`);
    return [];
  }
  return [...(value as string[])];
}

/**
 * `aliases` comes in three shapes in the published schemas: a string, a list,
 * or a map from enum value to the aliases valid for it. Flattening all three
 * keeps the catalog usable without losing any accepted spelling.
 */
function aliasList(value: unknown, where: string, issues: string[]): string[] {
  if (value === undefined) {
    return [];
  }
  if (typeof value === "string") {
    return [value];
  }
  if (Array.isArray(value)) {
    return stringList(value, where, issues);
  }
  if (typeof value === "object" && value !== null) {
    const out: string[] = [];
    for (const [key, list] of Object.entries(value as Record<string, unknown>)) {
      out.push(...stringList(list, `${where}.${key}`, issues));
    }
    return out;
  }
  issues.push(`${where} must be a string, an array of strings, or a map of alias lists`);
  return [];
}

function operationsOf(raw: Record<string, unknown>, where: string, issues: string[]): Operation[] {
  const operations: Operation[] = [];
  for (const operation of OPERATIONS) {
    const enabled = raw[operation];
    if (enabled === undefined) {
      continue;
    }
    if (typeof enabled !== "boolean") {
      issues.push(`${where}.${operation} must be a boolean`);
      continue;
    }
    if (enabled) {
      operations.push(operation);
    }
  }
  return operations;
}

export type SharedResolver = (name: string) => Record<string, unknown> | undefined;

function collectInherited(
  extendsValue: unknown,
  source: string,
  shared: SharedResolver | undefined,
  issues: string[],
): Array<[string, unknown]> {
  if (extendsValue === undefined) {
    return [];
  }
  let names: string[];
  if (typeof extendsValue === "string") {
    names = [extendsValue];
  } else if (Array.isArray(extendsValue) && extendsValue.every((item) => typeof item === "string")) {
    names = [...(extendsValue as string[])];
  } else {
    issues.push(`${source}: extends must be a string or an array of strings`);
    return [];
  }
  const merged = new Map<string, unknown>();
  for (const name of names) {
    const properties = shared?.(name);
    if (properties === undefined) {
      issues.push(`${source}: extends unknown shared fragment '${name}'`);
      continue;
    }
    for (const [key, value] of Object.entries(properties)) {
      merged.set(key, value);
    }
  }
  return [...merged.entries()];
}

export function normalizeSchema(raw: unknown, source = "schema", shared?: SharedResolver): Normalized {
  const issues: string[] = [];
  if (typeof raw !== "object" || raw === null || Array.isArray(raw)) {
    return { ok: false, issues: [`${source}: expected a JSON object`] };
  }
  const doc = raw as Record<string, unknown>;
  const format = doc.format;
  if (!isFormat(format)) {
    issues.push(`${source}: format must be one of docx, xlsx, pptx (got ${JSON.stringify(format)})`);
  }
  const element = doc.element;
  if (typeof element !== "string" || !/^[A-Za-z][A-Za-z0-9-]*$/.test(element)) {
    issues.push(`${source}: element must be a camelCase or lower-case identifier (got ${JSON.stringify(element)})`);
  }
  const parentRaw = doc.parent;
  let parent: string[] = [];
  if (parentRaw !== undefined) {
    if (typeof parentRaw === "string") {
      parent = [parentRaw];
    } else if (Array.isArray(parentRaw) && parentRaw.every((item) => typeof item === "string")) {
      parent = [...(parentRaw as string[])];
    } else {
      issues.push(`${source}: parent must be a string or an array of strings`);
    }
  }

  const container = doc.container === true;
  const rawOperations = doc.operations;
  if (rawOperations !== undefined && (typeof rawOperations !== "object" || rawOperations === null || Array.isArray(rawOperations))) {
    issues.push(`${source}: operations must be an object`);
  }
  const operations = operationsOf((rawOperations ?? {}) as Record<string, unknown>, `${source}.operations`, issues);

  const paths = doc.paths;
  let stablePaths: string[] = [];
  if (paths !== undefined) {
    if (typeof paths !== "object" || paths === null || Array.isArray(paths)) {
      issues.push(`${source}: paths must be an object`);
    } else {
      stablePaths = stringList((paths as Record<string, unknown>).stable, `${source}.paths.stable`, issues);
    }
  }

  const properties: PropertySpec[] = [];
  const specs = new Map<string, PropertySpec>();
  const inherited = collectInherited(doc.extends, source, shared, issues);
  const rawProperties = doc.properties;
  if (rawProperties !== undefined && (typeof rawProperties !== "object" || rawProperties === null || Array.isArray(rawProperties))) {
    issues.push(`${source}: properties must be an object when present`);
  } else {
    const merged: Array<[string, unknown]> = [...inherited, ...Object.entries((rawProperties ?? {}) as Record<string, unknown>)];
    for (const [name, rawProperty] of merged) {
      const where = `${source}.properties.${name}`;
      if (typeof rawProperty !== "object" || rawProperty === null || Array.isArray(rawProperty)) {
        issues.push(`${where} must be an object`);
        continue;
      }
      const property = rawProperty as Record<string, unknown>;
      const type = property.type;
      if (typeof type !== "string" || type.trim() === "") {
        issues.push(`${where}.type must be a non-empty string`);
        continue;
      }
      const spec: PropertySpec = {
        name,
        type,
        operations: operationsOf(property, where, issues),
      };
      if (property.values !== undefined) {
        const values = stringList(property.values, `${where}.values`, issues);
        if (values.length > 0) {
          spec.values = values;
        }
      }
      const aliases = aliasList(property.aliases, `${where}.aliases`, issues);
      if (aliases.length > 0) {
        spec.aliases = aliases;
      }
      specs.set(name, spec);
    }
  }
  properties.push(...specs.values());

  if (issues.length > 0) {
    return { ok: false, issues };
  }
  return {
    ok: true,
    capability: {
      format: format as Format,
      element: element as string,
      parent,
      container,
      operations,
      stablePaths,
      properties,
    },
  };
}
