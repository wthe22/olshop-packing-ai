// Settings › *Version support*: each stored file with the schema this copy writes, the version since
// which this copy reads that file as it was saved (the one that raised its major number last, from the
// changelog's record), and the older schemas this copy migrates, each with the versions that saved it.

import type { About } from "./api/start";
import { minorRecord, parseChangelog, schemaRecord, versionBefore } from "./changelog";

// An older schema this copy migrates, and the versions that saved it.
export interface Migrated {
  // `3.0`.
  schema: string;
  // `0.8.0`.
  from: string;
  // `0.9.0-alpha.6`; `from` again when one version saved it.
  to: string;
}

export interface Support {
  // `day.toml`.
  file: string;
  // The schema this copy writes, `3.1`.
  schema: string;
  // A file saved by this version or a later one opens; an older one does not. `0.8.0`.
  since: string;
  // Oldest first; empty when this copy migrates none.
  migrates: Migrated[];
}

// The record names this version for anything older than the changelog: the floor of an older major
// number, which the record no longer has a line for (`parser.toml` 1 after 2 came).
const FLOOR = "0.8.0";

// The rows in the order the program lists its files, from the changelog's text. A file or a raised
// minor number the record lacks is an error: the changelog's tests hold the record to the code.
export function versionSupport(schemas: About["schemas"], changelog: string): Support[] {
  const record = schemaRecord(changelog);
  const minors = minorRecord(changelog);
  const releases = parseChangelog(changelog);
  return schemas.map(({ file, schema, migrates }) => {
    const line = record.find((entry) => entry.file === file);
    if (!line) throw new Error(`The changelog's record has no line for ${file}`);
    // The version that raised `older` to what it is: its minor line's when it has one, else the major
    // line's for `X.0` of this major number, and the record's floor for `X.0` of an older one.
    const major = schema.split(".")[0];
    const sinceOf = (older: string) => {
      const raise = minors.find((entry) => entry.file === file && entry.schema === older);
      if (raise) return raise.since;
      if (!older.endsWith(".0")) throw new Error(`The changelog's record has no line for ${file} ${older}`);
      return older.split(".")[0] === major ? line.since : FLOOR;
    };
    const after = [...migrates.slice(1), schema];
    const migrated = migrates.map((older, at) => {
      const from = sinceOf(older);
      // A release before the changelog's first is the one the record names for anything older.
      const to = versionBefore(releases, sinceOf(after[at])) ?? from;
      return { schema: older, from, to };
    });
    return { file, schema, since: line.since, migrates: migrated };
  });
}
