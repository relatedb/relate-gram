/** `normalize`: the exported text of loading gram text into an empty in-memory database (ports `relate-gram normalize`). */

import type { Frame } from "@gram-data/frame";
import { Database } from "@relate/relate";
import { exportGram } from "./export.ts";
import { load } from "./load.ts";
import type { ExportSettings, LoadSettings } from "./settings.ts";

/** A load failure (`LoadFailure`) or an export failure (`ExportFailure`) propagates. */
export function normalize(frame: Frame, text: string | Uint8Array, settings?: LoadSettings, exportSettings?: ExportSettings): string {
  const conn = Database.open(":memory:").connect();
  load(frame, conn, text, settings);
  return exportGram(conn, exportSettings);
}
