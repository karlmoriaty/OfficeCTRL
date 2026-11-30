import type { Capability, Format, Operation, PropertySpec } from "./schema.js";

/**
 * Runtime accessors over the generated catalog. The catalog is plain data, so
 * these helpers work equally well on the generated array and on a subset
 * assembled in tests.
 */

export interface CatalogEntry {
  format: Format;
  element: string;
  parent: string[];
  container?: boolean;
  operations: Operation[];
  stablePaths: string[];
  properties: PropertySpec[];
}

export function find(catalog: readonly Capability[], format: string, element: string): Capability | undefined {
  return catalog.find((entry) => entry.format === format && entry.element === element);
}

export function byFormat(catalog: readonly Capability[], format: Format): Capability[] {
  return catalog.filter((entry) => entry.format === format);
}

export function elementsOf(catalog: readonly Capability[], format: Format): string[] {
  return byFormat(catalog, format)
    .map((entry) => entry.element)
    .sort();
}

export interface PropertyHit {
  capability: Capability;
  property: PropertySpec;
  matchedBy: "name" | "alias";
}

/** Look up a property by canonical name or by any of its documented aliases. */
export function findProperty(catalog: readonly Capability[], format: Format, element: string, name: string): PropertyHit | undefined {
  const capability = find(catalog, format, element);
  if (capability === undefined) {
    return undefined;
  }
  const canonical = capability.properties.find((property) => property.name === name);
  if (canonical !== undefined) {
    return { capability, property: canonical, matchedBy: "name" };
  }
  const aliased = capability.properties.find((property) => property.aliases?.includes(name) === true);
  if (aliased !== undefined) {
    return { capability, property: aliased, matchedBy: "alias" };
  }
  return undefined;
}

export interface SearchHit {
  capability: Capability;
  property: PropertySpec;
}

/** Substring search over element names, property names, aliases and enum values. */
export function search(catalog: readonly Capability[], term: string): SearchHit[] {
  const needle = term.toLowerCase();
  const hits: SearchHit[] = [];
  for (const capability of catalog) {
    for (const property of capability.properties) {
      const haystack = [capability.element, property.name, ...(property.aliases ?? []), ...(property.values ?? [])]
        .join(" ")
        .toLowerCase();
      if (haystack.includes(needle)) {
        hits.push({ capability, property });
      }
    }
  }
  return hits;
}

export interface CatalogSummary {
  capabilities: number;
  properties: number;
  perFormat: Array<{ format: Format; elements: number; properties: number }>;
}

export function summarize(catalog: readonly Capability[]): CatalogSummary {
  const perFormat = (["docx", "xlsx", "pptx"] as const).map((format) => {
    const entries = byFormat(catalog, format);
    return {
      format,
      elements: entries.length,
      properties: entries.reduce((total, entry) => total + entry.properties.length, 0),
    };
  });
  return {
    capabilities: catalog.length,
    properties: catalog.reduce((total, entry) => total + entry.properties.length, 0),
    perFormat,
  };
}
