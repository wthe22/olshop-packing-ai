// The Settings screen's texts, part of `texts` (`texts.settings`).

import type { Question } from "./lib/confirm.svelte";

export const settingsTexts = {
  title: "Settings",

  appearance: "Appearance",
  theme: "Theme",
  themeHint: "Light, dark, or the same as Windows.",
  themes: {
    light: "Light",
    dark: "Dark",
    system: "System",
  },

  itemNames: "Item name separators",
  itemNamesHint: 'Item names are cut at the first one found. Write as " | ", " / ".',
  // The example in the line and in the refusals, shown in the box's own type.
  itemNamesExample: '" | ", " / "',
  // In the empty box.
  itemNamesNone: "Whole names",

  data: "Data",
  dataFolder: "Data folder",
  change: "Change",
  open: "Open",
  // A row only when a file holds keys this version does not know; each key on its own line.
  unknownKeys: "Kept, not read",
  unknownKeysHint: "Keys this version does not know. They stay in their file.",
  askChange: (folder: string, old: string): Question => ({
    title: "Change the data folder?",
    body: `New: ${folder}. The data in ${old} stays where it is.`,
    ok: "Change",
  }),

  about: "About",
  tagline:
    "Sorts the day's input PDFs into group PDFs to print, with a summary to pick and pack by.",
  version: "Version",
  built: "Built",
  pdfium: "PDFium",
  // A row per stored file: the schema this copy writes, then, muted, the oldest version whose file it
  // reads ("3.1 (v0.8.0 or later)"), and the older schemas it migrates with the versions that saved
  // them ("3.0 (v0.8.0)"), or None when it can migrate none.
  support: "Version support",
  supportColumns: { file: "File", version: "Version", migration: "Migration" },
  orLater: (version: string) => `(v${version} or later)`,
  // The versions that saved an older schema this copy migrates: `(v0.8.0 – v0.9.0-alpha.6)`.
  savedBy: (from: string, to: string) => (from === to ? `(v${from})` : `(v${from} – v${to})`),
  noMigration: "None",
  changelog: "Changelog",
  changelogHint: "What changed in this version, build by build.",
  viewChangelog: "View Changelog",
  // Above the builds of the changelog: "What changed in v0.9, newest build first, …".
  changelogNote: (minor: string) =>
    `What changed in v${minor}, newest build first, each change under the page or output it touches.`,
  noChanges: "No changes are listed for this version.",
  // The badge of the build that is running.
  thisVersion: "This version",
  // The legend: the Migration mark, the To do flag, and what each kind of change means.
  legend: "What the tags mean",
  migrationHint: "the version before cannot open the dates it saves",
  toDoHint: "a step you must take once",
  kindHints: {
    New: "added",
    Improved: "works better",
    Fixed: "a fault put right",
    Changed: "works differently",
    Removed: "taken out",
  },
  // Under the head of a Migration version: the version before it, when the changelog lists one.
  migrationLine: (before: string | null) =>
    `Dates saved by this version do not open in ${before === null ? "earlier versions" : `v${before} or earlier`}.`,
  migrationAdvice: "Copy the data folder with the version you have before you update, and update every PC together.",
  // Under the head of a version that no longer opens data of an older one.
  droppedLine: (version: string) => `Data of v${version} and older no longer opens.`,
} as const;
