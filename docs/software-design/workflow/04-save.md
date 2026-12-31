# Steps 11–15: from the plan to a saved batch

**Save batch** runs on its own thread with its stage and a progress bar ([Sort](../ui/sort.md#saving)).
Nothing of the date changes until step 14.

## 11. Begin, and store the inputs

The save is a change ([save](../data/save.md#a-change)): `working\{date}_{batch}\` is made in the data folder,
and `operation.toml` written into it whole — the six files as they will be, the inputs to copy, the PDFs
to make and their pages, what it sets aside — then the six files.

Each input of the batch is copied into the working folder as `{batch} Input {pdf} {short hash}.pdf`
([D-APP-10](../decisions/app.md)): through a temporary name, `sync_all`, its size and SHA-256 checked again,
then renamed. A copy that differs stops the save. From here on every page is taken from these copies, never
from the file the owner chose. An amend numbers its inputs as if its batch were undone first.

**Keeps:** I9 — the bytes stored are the bytes hashed and read.

## 12. Make the outputs

Into the working folder, in plan order, the **group PDFs**: each order's written copy, its pages copied
unchanged from the stored inputs and together, in printing order (step 10).

**Stops:** a full disk or a folder that cannot be written; the working folder is deleted and the date is as
before.

**Keeps:** I5 — PDFium copies pages, it does not draw them.

## 13. Verify

`packing-verify` checks the date's files in the working folder against the date's current files, the stored
inputs and the outputs there: V2–V5 of [verification](../app/verification.md).

- **No finding**: go on.
- **A finding** (an error, or a warning alone) stops: the dialog lists errors and warnings apart.
  **Cancel** deletes the working folder and keeps the draft. **Save anyway** adds the
  findings to the batch in the working `problems.toml`, each by its type and the input or group PDF it is
  about ([files](../data/files.md#problemstoml)), and goes on. The Summary screen and the Day card list them.

**Keeps:** proves I1–I5 and I12 on the files themselves.

## 14. Switch ([save](../data/save.md#a-change))

1. The date's files are kept in `replaced\`.
2. **Amend only**: every output and input PDF of the batch's earlier save is set aside in `replaced\`. A
   file Windows refuses to move (a viewer has it open) stops the save: the files moved go back, and the
   message names the file to close.
3. **Rename the working `day.toml` over `day.toml`.** This is the switch: before it nothing is saved,
   after it the batch is saved. When Windows says the rename failed and it was done all the same, the batch
   is saved too: its working folder stays, and the next start asks to finish it.

**Keeps:** I6, I7, I8 — one rename, the files written whole.

## 15. Move the rest in

1. Move every other file of the working folder (the inputs, the outputs, the date files that differ from
   the date's) into the date folder, replacing a file of the same name. A move Windows refuses leaves the
   batch saved: the message names the file, and the next start asks to finish it.
2. **Reminders.** Set `found_date` in [`app.toml`](../data/README.md#apptoml) to this date for each
   [reminder](../ui/reminders.md#found) that is for it and whose order it prints now. When it cannot be written the batch
   stays saved and the message says why.
3. Delete the working folder with `replaced\`.
4. Take the date's summary from the files written. The Day screen shows the batch on top.

**Keeps:** I10.

## Failure model in one table

| Fails at | The date is |
|---|---|
| 3–10 (reading, plan) | As before: nothing was written |
| 11–13 (begin, inputs, outputs, verify; **Cancel**) | As before: the working folder is deleted, or asked about at the next start |
| 14, before the rename | As before. **View** at the next start opens the Sort screen again: **Yes** saves, **No** puts back what was set aside |
| 14 after the rename, before 15's moves | Saved. The next start checks the files and moves them in |
