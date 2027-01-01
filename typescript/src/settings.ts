/** Settings for load and export, as plain objects (ports python/src/relate_gram/settings.py). An absent key means the default. */

/** How an export chooses element identifiers (ADR-002 section 2.1). */
export type IdentityMode = "auto" | "generate" | "property";

export interface LoadSettings {
  nodeIdProperty?: string;
  relationshipIdProperty?: string;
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
  maxDiagnostics: number;
  fileName: string | null;
}

export function resolveLoadSettings(s: LoadSettings = {}): ResolvedLoadSettings {
  return {
    nodeIdProperty: s.nodeIdProperty ?? null,
    relationshipIdProperty: s.relationshipIdProperty ?? null,
    maxDiagnostics: s.maxDiagnostics ?? DEFAULT_MAX_DIAGNOSTICS,
    fileName: s.fileName ?? null,
  };
}
