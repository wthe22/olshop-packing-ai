// The changelog (`app/CHANGELOG.md`): one entry per build, `## <version> — <date>` and its changes as
// `- ` lines; a line indented under a change continues it. What comes before the first heading is
// the file's own note and is not shown.

export interface Release {
  // `0.9.0-alpha.1`.
  version: string;
  // `2026-12-01`.
  date: string;
  changes: string[];
}

const HEADING = /^## (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) — (\d{4}-\d{2}-\d{2})\s*$/;

// Every entry of the file, in its order; a `## ` line that is no entry's heading is an error, so a
// mistyped heading is caught by the tests rather than lost.
export function parseChangelog(text: string): Release[] {
  const releases: Release[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (line.startsWith("## ")) {
      const heading = HEADING.exec(line);
      if (!heading) throw new Error(`Not a changelog heading: ${line}`);
      releases.push({ version: heading[1], date: heading[2], changes: [] });
      continue;
    }
    const release = releases.at(-1);
    if (!release) continue;
    if (line.startsWith("- ")) {
      release.changes.push(line.slice(2).trim());
    } else if (/^\s+\S/.test(line) && release.changes.length > 0) {
      release.changes[release.changes.length - 1] += " " + line.trim();
    }
  }
  return releases;
}

// `0.9` of `0.9.0-alpha.1` (and of `v0.9.0`).
export function minorOf(version: string): string {
  return version.replace(/^v/, "").split(".").slice(0, 2).join(".");
}

// The entries shown in a build of `version`: those of its own minor version, since the previous
// minor or major release.
export function changesSince(releases: Release[], version: string): Release[] {
  const minor = minorOf(version);
  return releases.filter((release) => minorOf(release.version) === minor);
}
