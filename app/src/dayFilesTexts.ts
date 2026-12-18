// The Day screen's words for the date's files: one changed outside the program or missing, its input
// PDFs missing or changed, and **Read labels again** (day.md, *Read labels again*).

import { count } from "./count";

export const dayFilesTexts = {
  // A file of the date changed outside the program, read as it is, or missing, and the answers,
  // each with what it does.
  fileChanged: (file: string, missing: boolean) =>
    missing ? `${file} is missing` : `${file} was changed outside the program: it is used as it is`,
  readAgain: "Read labels again",
  readAgainTitle: "Write orders.csv and order-contents.toml again from the stored input PDFs",
  readOnly: "Read only",
  readOnlyTitle: "Show the files as they are and save nothing to this date until the program starts again",
  filesReadOnly: "Read only until the program starts again: nothing of this date is saved.",
  // A batch's input PDFs missing from the date's input folder or changed since they were saved, a
  // fold of its card's foot; it opens the file names under what each kind means.
  inputProblems: (missing: number, changed: number) =>
    `${count(missing + changed, "input PDF", "input PDFs")} ${missing === 0 ? "changed" : changed === 0 ? "missing" : "missing or changed"}`,
  inputsMissing: (n: number) => `Missing: an amend cannot use ${n === 1 ? "it" : "them"}`,
  inputsChanged: (n: number) => `Changed since saved: used as ${n === 1 ? "it is" : "they are"}`,
  // **Read labels again**, asked first, then its progress in the dialog.
  askReadAgain: {
    title: "Read labels again?",
    body: "Every batch of this date is read again from its stored input PDFs, and orders.csv and order-contents.toml are written again. The group PDFs, Sent marks and Printed ticks stay.",
    ok: "Read",
  },
  readingAgain: "Reading labels",
  readPage: (pdf: number, pdfs: number, page: number, pages: number) =>
    `Reading labels: PDF ${pdf} of ${pdfs}, page ${page} of ${pages}`,
  readAgainFailed: (errors: string[]) =>
    `The labels were not read again: the group PDFs do not match. Nothing was written. ${errors.join(" ")}`,
};
