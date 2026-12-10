// The Day screen's words for a file of the date changed outside the program or missing, and for
// **Read labels again** (day.md, *Read labels again*).

export const dayFilesTexts = {
  // A file of the date changed outside the program or missing, and the answers, each
  // with what it does.
  fileChanged: (file: string, missing: boolean) =>
    missing ? `${file} is missing` : `${file} was changed outside the program`,
  readAgain: "Read labels again",
  readAgainTitle: "Write orders.csv and order-contents.toml again from the stored label PDFs",
  accept: "Accept",
  acceptTitle: "Take the changed file as it is; the next save to this date writes it again",
  readOnly: "Read only",
  readOnlyTitle: "Show the files as they are and save nothing to this date until the program starts again",
  filesReadOnly: "Read only until the program starts again: nothing of this date is saved.",
  // **Read labels again**, asked first, then its progress in the dialog.
  askReadAgain: {
    title: "Read labels again?",
    body: "Every batch of this date is read again from its stored label PDFs, and orders.csv and order-contents.toml are written again. The group PDFs, Sent marks and Printed ticks stay.",
    ok: "Read",
  },
  readingAgain: "Reading labels",
  readBatch: (batch: number, number: number, of: number) => `batch ${batch} (${number} of ${of})`,
  readPage: (batch: string, page: number, pages: number) =>
    `Reading labels: ${batch}, page ${page} of ${pages}`,
  readAgainFailed: (errors: string[]) =>
    `The labels were not read again: the group PDFs do not match. Nothing was written. ${errors.join(" ")}`,
};
