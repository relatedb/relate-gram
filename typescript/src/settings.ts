/** Settings for load and export, as plain objects (ports python/src/relate_gram/settings.py). An absent key means the default. */

/** What a load does with a tag on a tagged string (ADR-006 section 2.3). */
export type TagPolicy = "warn" | "error";

/** How an export chooses element identifiers (ADR-002 section 2.1). */
export type IdentityMode = "auto" | "generate" | "property";

export interface LoadSettings {
  nodeIdProperty?: string;
  relationshipIdProperty?: string;
  /** Default `"warn"`. */
  tags?: TagPolicy;
  /** Cap on the errors and positions a report lists (ADR-007 section 2.2). Default 100. */
  maxDiagnostics?: number;
  /** The file's name, used only to check its kind (ADR-003 section 2.1). */
  fileName?: string;
}

export interface ExportSettings {
  /** Default `"auto"`. */
  identity?: IdentityMode;
  nodeIdProperty?: string;
  relationshipIdProperty?: string;
}

export const DEFAULT_MAX_DIAGNOSTICS = 100;

/** A `LoadSettings` with every default filled in. */
export interface ResolvedLoadSettings {
  nodeIdProperty: string | null;
  relationshipIdProperty: string | null;
  tags: TagPolicy;
  maxDiagnostics: number;
  fileName: string | null;
}

export function resolveLoadSettings(s: LoadSettings = {}): ResolvedLoadSettings {
  return {
    nodeIdProperty: s.nodeIdProperty ?? null,
    relationshipIdProperty: s.relationshipIdProperty ?? null,
    tags: s.tags ?? "warn",
    maxDiagnostics: s.maxDiagnostics ?? DEFAULT_MAX_DIAGNOSTICS,
    fileName: s.fileName ?? null,
  };
}
