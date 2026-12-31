// The Settings screen's texts, part of `texts` (`texts.settings`).

import type { Question } from "./lib/confirm.svelte";
import { formatDay } from "./dates";

export const settingsTexts = {
  title: "Settings",

  appearance: "Appearance",
  theme: "Theme",
  themes: {
    light: "Light",
    dark: "Dark",
    system: "System",
  },

  data: "Data",
  dataFolder: "Data folder",
  change: "Change",
  // The title of the window that picks the new folder.
  pickFolder: "Choose the data folder",
  open: "Open",
  // A row only when a file holds keys this version does not know; each on its own line, "parser.toml, line
  // 12: sort_rules[1].enabeld".
  unknownKeys: "Unknown settings",
  unknownKeysHint: "They are kept in their files and not used.",
  askChange: (folder: string, old: string): Question => ({
    title: "Change the data folder?",
    body: `The data folder will change to ${folder}. Data in ${old} will not be moved.`,
    ok: "Change",
  }),

  about: "About",
  tagline:
    "Sorts the day's input PDFs into group PDFs to print, and makes a summary for picking and packing.",
  version: "Version",
  built: "Built",
  // `2026-12-30 10:52` as "Wed, 30 Dec 2026 10:52".
  builtTime: (built: string) => `${formatDay(built.slice(0, 10))}${built.slice(10)}`,
  pdfium: "PDFium",
  // A row per stored file: the schema this copy writes, then, muted, the oldest version whose file it
  // reads ("3.1 (v0.8.0 or later)"), and the older schemas it migrates with the versions that saved
  // them ("3.0 (v0.8.0)"), or None when it can migrate none.
  support: "Version support",
  supportColumns: { file: "File", version: "Version", migration: "Migrates from" },
  orLater: (version: string) => `(v${version} or later)`,
  // The versions that saved an older schema this copy migrates: `(v0.8.0 – v0.9.0-alpha.6)`.
  savedBy: (from: string, to: string) => (from === to ? `(v${from})` : `(v${from} – v${to})`),
  noMigration: "None",
  changelog: "Changelog",
  viewChangelog: "View Changelog",
  noChanges: "No changes are listed for this version.",
  // The badge of the build that is running.
  thisVersion: "This version",
  // Under the head of a Migration version: the version before it, when the changelog lists one.
  migrationLine: (before: string | null) =>
    `Dates saved by this version do not open in ${before === null ? "earlier versions" : `v${before} or earlier`}.`,
  migrationAdvice: "Back up the data folder before updating, and update all PCs at the same time.",
  // After a change that asks the owner for a step, once (`To do` in the changelog's file).
  toDo: "Action needed",
  // Under the head of a version that no longer opens data of an older one.
  droppedLine: (version: string) => `Data saved by v${version} or earlier no longer opens.`,
} as const;
