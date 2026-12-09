# The changelog's Migration mark in place of Breaking

**Asked:** 2026-12-09, by the owner, in a session of the manager app (`olshop-manager-ai`), which builds the same
there. The owner's words: the *Breaking* tag of this changelog *"is not what i have in mind. i want an indicator that
migration is required, when migration cause backups to be unreadable by previous version. so definition of breaking
there needs rework"*. The owner accepted the proposal below, and asked for it to be written here as a task for a
session in this repository: *"for the other app just write it as a todo task. ill have a session at that repo to do
it"*.

## What *Breaking* holds today, and why it goes

D-APP-49 gives *Breaking* three meanings: the owner must do something, something relied on works differently, and
(by use, alpha.7) data the version before cannot use. Only the last cannot be undone, and the tag does not single it
out. It is retired; each meaning goes to its own place.

## The rules

**Migration** marks a **version**, never a line: the version before it cannot open what it saves, the data folder's
files once this version has written them, or any copy or backup of them. In this app that is exactly when a build
raises the **X** of a file it saves (`DAY_TOML_SCHEMA`, `ORDERS_CSV_SCHEMA`, `ORDER_CONTENTS_SCHEMA`, the record
`SCHEMA`, and any other file with a `schema`): an older copy does not read a file of a higher X (D-APP-34). A raise of
**Y** is not a migration: the version before still opens the date, for viewing only (D-APP-34). A release entry
(`0.9.0`) is marked when any of its test builds was.

- A one-time step without which something is missing or wrong becomes a change flagged **To do**, its headline naming
  the step (the legend: *a step you must take once*).
- Something that works differently or is gone is only its kind, *Changed* or *Removed*, with no flag.

## What to build

1. **`app/src/lib/changelog.ts`:** `BREAKING` and `hasBreaking` go. A change's flag is `To do` (`[New, To do]`). A
   version is marked by a line under its heading, `Migration`, before its first area (or another form the parser
   reads unambiguously); the parser refuses *Breaking* and any unknown word. `versionBefore(version)`: for a test
   build the entry before it, for a release the release before it.
2. **View Changelog** (`ChangelogScreen.svelte`, `settingsTexts.ts`): a red **Migration** chip on a marked card's
   head; under the head one warning line, an icon and *Dates saved by this version do not open in v0.9.0-alpha.N or
   earlier* (from `versionBefore`), with a hint: *Copy the data folder with the version you have before you update,
   and update every PC together.* *To do* amber after its headline. The legend: Migration, To do, the kinds.
3. **The tie to the code:** the changelog's note (or `changelog.ts`) records each saved file's X and the version that
   raised it last; a test reads the Rust constants above and fails when they differ, when a `since` version is not
   marked, or when the newest marked version is not the newest `since`. Raising an X without marking the version
   cannot pass.
4. **The migration question** (D-APP-51): when the migration raises an X, it also names the versions that will no
   longer open the dates (*v0.9.0-alpha.N and earlier cannot open them afterwards*); a Y migration says the version
   before opens them for viewing only.
5. **Every entry retagged**, checked against its build: 0.9.0-alpha.7 (`day.toml` 3.0 to 3.1, a Y raise) is not
   marked; its *Data files* line says that alpha.6 opens migrated dates for viewing only. 0.9.0-alpha.14's *Labels
   follow only the fields of the label order* becomes `[Changed]`. Any change that asks for a one-time step gets *To
   do*. The file's own note says how to write the mark and the flag.
6. **Docs:** D-APP-49 rewritten (the owner's words above, the definition, what replaced *Breaking*);
   `docs/development/README.md` (how to write an entry, how to mark Migration);
   `docs/software-design/ui/settings.md` (the changelog's look); the user guide where it names the tags.
7. The version bump with its entry in the new form, the checks, and a build when the owner says.

## The other direction

A version that stops reading old data (D-APP-46 dropped data of v0.8.0-beta.4 and older) gets a warning line on its
card, *Data of v0.8.0-beta.4 and older no longer opens*, and no chip.
