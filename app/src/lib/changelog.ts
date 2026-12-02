// The changelog (`app/CHANGELOG.md`): one entry per build, `## <version> — <date>` and its changes as
// `- [Tag, Tag] words` lines; a line indented under a change continues it. What comes before the first
// heading is the file's own note and is not shown.

// What a change is, so the owner sees it without reading the line, in the order the tags show. Breaking:
// the owner must do something or works differently; New, Improved, Bug fix: something added, made
// better or put right; UI, Backend, Data: where it changed (a screen; the reading, sorting and PDFs
// behind the screens; the stored files).
export const CHANGE_TAGS = ["Breaking", "New", "Improved", "Bug fix", "UI", "Backend", "Data"] as const;
export type ChangeTag = (typeof CHANGE_TAGS)[number];

export interface Change {
  text: string;
  tags: ChangeTag[];
}

export interface Release {
  // `0.9.0-alpha.1`.
  version: string;
  // `2026-12-01`.
  date: string;
  changes: Change[];
}

const HEADING = /^## (\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?) — (\d{4}-\d{2}-\d{2})\s*$/;
const TAGGED = /^\[([^\]]*)\]\s*(.*)$/;

function isTag(word: string): word is ChangeTag {
  return (CHANGE_TAGS as readonly string[]).includes(word);
}

// A change line's words after `- `: its tags in the fixed order, then its text. A word in the brackets
// that is no tag is an error, so a mistyped tag is caught by the tests rather than lost.
function parseChange(line: string): Change {
  const tagged = TAGGED.exec(line);
  if (!tagged) return { text: line, tags: [] };
  const words = tagged[1].split(",").map((word) => word.trim());
  for (const word of words) {
    if (!isTag(word)) throw new Error(`Not a changelog tag: ${word}`);
  }
  return { text: tagged[2], tags: CHANGE_TAGS.filter((tag) => words.includes(tag)) };
}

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
      release.changes.push(parseChange(line.slice(2).trim()));
    } else if (/^\s+\S/.test(line) && release.changes.length > 0) {
      release.changes[release.changes.length - 1].text += " " + line.trim();
    }
  }
  return releases;
}

// The tags a build's changes carry, each once with how many changes carry it, in the fixed order.
export function tagCounts(changes: readonly Change[]): { tag: ChangeTag; count: number }[] {
  const counts = CHANGE_TAGS.map((tag) => ({
    tag,
    count: changes.filter((change) => change.tags.includes(tag)).length,
  }));
  return counts.filter((entry) => entry.count > 0);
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
