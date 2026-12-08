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
    "Sorts the day's label PDFs into group PDFs to print, with a summary PDF to pick and pack by.",
  version: "Version",
  built: "Built",
  pdfium: "PDFium",
  // One line per stored file: "day.toml schema".
  schema: (file: string) => `${file} schema`,
  changelog: "Changelog",
  changelogHint: "What changed in this version, build by build.",
  viewChangelog: "View Changelog",
  // Above the builds of the changelog: "What changed in v0.9, newest build first, …".
  changelogNote: (minor: string) =>
    `What changed in v${minor}, newest build first, each change under the page or output it touches.`,
  noChanges: "No changes are listed for this version.",
  // The badge of the build that is running.
  thisVersion: "This version",
  // The legend: what each kind of change means, and the Breaking flag.
  legend: "What the tags mean",
  kindHints: {
    New: "added",
    Improved: "works better",
    Fixed: "a fault put right",
    Changed: "works differently",
    Removed: "taken out",
  },
  breakingHint: "you must act, or something you rely on works differently",
} as const;
