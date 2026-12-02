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
  changelogHint: "What changed in each build since the last minor version.",
  viewChangelog: "View Changelog",
  // Above the builds of the changelog: "The builds of v0.9, newest first."
  changelogNote: (minor: string) => `The builds of v${minor}, newest first.`,
  noChanges: "No changes are listed for this version.",
  // A build's tag with how many of its changes carry it: "UI 2"; one change: "UI".
  tagCount: (tag: string, count: number) => (count > 1 ? `${tag} ${count}` : tag),
} as const;
