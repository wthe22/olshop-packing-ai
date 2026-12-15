// The texts of the file list on New batch (new-batch.md › Choosing the files, Reading): a file's
// mark on its row and what to do when it is opened, the line under the list while a file cannot be
// read, and a stopped read; part of `texts` (`texts.readProblems`).

import { count, listed } from "./count";

export const readTexts = {
  // A file's short mark on its row.
  mark: {
    not_pdf: "Not a PDF",
    locked: "Password protected",
    damaged: "Damaged PDF",
    same_file: (file: number) => `Same file as file ${file}`,
    used_in: (batch: number) => `Used in batch ${batch}`,
    other: "Not read",
  },
  // What to do, under the mark when it is opened.
  help: {
    not_pdf: "The file is no PDF. Take it off.",
    locked: "Open it in a PDF reader, save a copy without the password, and add that copy.",
    damaged: "It may be damaged or still downloading. Download it again.",
    same_file: "The same file is listed twice. Take one off.",
    used_in: "A saved batch of this date read this file. Take it off.",
  },
  // After a read: a file holding the same orders as others, and one whose orders were all saved.
  sameOrders: (files: number[]) => `Same orders as file ${listed(files)}`,
  savedIn: (batches: number[]) => `Used in batch ${listed(batches)}`,
  // The line under the list while a file cannot be read; *Read labels* is grey.
  blocked: (files: number) =>
    `${count(files, "file", "files")} cannot be read. Take ${files === 1 ? "it" : "them"} off to read the labels.`,
  readBlocked: "Take off the files marked in red first",
  // Dropped files that are no PDF: they are not listed.
  notAdded: (names: string[]) => `Not a PDF, not added: ${names.join(", ")}`,
  // A read that stopped for something about no one file.
  stopped: "Not read.",
  // A rules file that does not load.
  rules: {
    title: (file: string) => `${file} has a mistake`,
    // A parser.toml from before this version's new parts.
    addTitle: (file: string) => `${file} needs new lines`,
    line: (line: number) => `Line ${line}`,
    help: "Fix this line, then read again.",
    addHelp: "Save the file, then read again.",
    show: "Show",
  },
  // A row's marker when its file has more than one mark.
  problems: (n: number) => count(n, "problem", "problems"),
  details: "Details",
};
