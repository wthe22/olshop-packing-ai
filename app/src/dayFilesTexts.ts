// The Day screen's words for the date's files: one changed outside the program or missing, and its
// input PDFs missing or changed (day.md).

import { count } from "./count";

export const dayFilesTexts = {
  // A file of the date changed outside the program, read as it is, or missing, and the answers,
  // each with what it does.
  fileChanged: (file: string, missing: boolean) =>
    missing ? `${file} is missing` : `${file} was changed outside the app: it is used as it is`,
  readOnly: "Read only",
  readOnlyTitle: "Show the files as they are and save nothing to this date until the app starts again",
  filesReadOnly: "Read only until the app starts again: no changes to this date can be saved.",
  // `label-pages.csv`, `order-contents.csv` or `problems.toml` missing: every change is refused.
  filesRefused: "Nothing of this date can be saved until the missing file is back.",
  // A batch's input PDFs missing from the date's input folder or changed since they were saved, a
  // fold of its card's foot; it opens the file names under what each kind means.
  inputProblems: (missing: number, changed: number) =>
    `${count(missing + changed, "input PDF", "input PDFs")} ${missing === 0 ? "changed" : changed === 0 ? "missing" : "missing or changed"}`,
  inputsMissing: (n: number) => `Missing: an amend cannot use ${n === 1 ? "it" : "them"}`,
  inputsChanged: (n: number) => `Changed since saved: used as ${n === 1 ? "it is" : "they are"}`,
};
