// Settings › *Version support*: each stored file with the schema this copy writes, the version since
// which this copy reads that file as it was saved (the one that raised its major number last, from the
// changelog's record), and the older schemas this copy migrates.

import type { About } from "./api/start";
import type { SchemaRecord } from "./changelog";

export interface Support {
  // `day.toml`.
  file: string;
  // The schema this copy writes, `3.1`.
  schema: string;
  // A file saved by this version or a later one opens; an older one does not. `0.8.0`.
  since: string;
  // Oldest first, `3.0`; empty when this copy migrates none.
  migrates: string[];
}

// The rows in the order the program lists its files. A file the record lacks is an error: the
// changelog's tests hold the record to every saved file.
export function versionSupport(schemas: About["schemas"], record: SchemaRecord[]): Support[] {
  return schemas.map(({ file, schema, migrates }) => {
    const line = record.find((entry) => entry.file === file);
    if (!line) throw new Error(`The changelog's record has no line for ${file}`);
    return { file, schema, since: line.since, migrates };
  });
}
