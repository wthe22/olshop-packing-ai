# Decisions: data versions

How a copy of the app reads data another version wrote. The schema version itself is
[D-APP-3](app.md); the rule is written in [data › Types, versions and names](../data/README.md#types-versions-and-names).

## D-APP-34 — A copy reads its own major version and passes over what it does not know

**Decision.** A `schema` is `X.Y`. A copy reads a file of its own X whatever its Y, and passes over what it
does not know: a key of a TOML file, a column of `orders.csv`. A
change an older copy of the same X handles by passing over it (or another change that is safe for it) keeps
X and may raise Y. A change that needs another way of reading, or that changes what data means (a field's
type or meaning, a field it needs removed), raises X.

- A file of a **higher X** is not read: the copy says it is of a newer format and asks for this copy to be
  updated. A date whose files are of a newer X opens with *This date was saved by a newer Packing (v0.9.0,
  schema 4.0); this copy reads 3.x. Update this copy to work on it.* and nothing is written to it.
- A file of a **lower X** is not read by the app ([D-APP-33](app.md), [D-APP-46](#d-app-46--data-of-v080-beta4-and-older-is-neither-read-nor-named)).
- A key or column a newer copy wrote in a date's files is **passed over** when it reads. A copy writes no date
  whose files hold one, nor any file of a newer Y: the date opens for viewing only, and the Day screen notes
  *This date holds data of a newer Packing (v0.9.0) that this copy does not know. Update this copy to work on it.*
- **Nothing is ever lost** but by an action whose purpose is to remove it (a delete, a revert, an amend). What
  a copy does not know stays where it is: `parser.toml`, `config.toml` and
  `packing-app.toml` are edited key by key, and an edited table (an account, a label group) keeps its other
  keys and the owner's comments.
- What a copy does not know in data of **its own version or older** is not expected, so it is named, quietly:
  a key of the three TOML files in Settings › *Data* (*Unknown settings*: the file, the line, the key); a key or
  column of a date's files as a muted note on the Day screen (*day.toml line 12: label_batches[].colour is not
  known to this version; this date opens for viewing only.*). Data of a newer version is expected to hold such keys and is not named.

**Why.** The owner's rules: copies of different versions share a data folder, and data stays readable by every
copy that can read it safely; a copy that cannot says so instead of calling sound data damaged. The program
never drops data silently; what it does not expect, it names without getting in the way.

**Applies to.** [data](../data/README.md#types-versions-and-names), [files](../data/files.md), [save](../data/save.md), [rules files](../rules-file/README.md#loading),
[messages](../ui/messages.md#opening), [Settings](../ui/settings.md).

## D-APP-35 — `day.toml`, and `orders.csv` names its version in its last column

**Decision.** A date's batches are in `day.toml`, the glossary's word for one date, not `session.toml`.
`orders.csv` carries its schema as its last column: the header `schema:2.2`, every cell of it empty. A reader
finds the columns by their headers and passes over that one; a new column goes before it. Each file has its own version and changes it only when its own shape changes: `day.toml` is `3.2` (a batch's pages left out, [D-APP-59](app.md)),
`orders.csv` is `2.2` (no `account`, `courier_clue` or `seller_skus` column; `2.2` lets an order stand once per batch, [D-UI-37](ui-screens.md)), and `order-contents.toml` is `1.1` (an item has its `sku`).

**Why.** The owner's choice: *session* is a word of v0.1; the CSV tells its version alone and still opens in
Excel as before, the version out of the way at the end.

**Applies to.** [files](../data/files.md), [data](../data/README.md).

## D-APP-46 — Data of v0.8.0-beta.4 and older is neither read nor named

**Decision.** The app reads a date by its three files only. A date folder's `journal.jsonl` (v0.8.0-beta.4
and older) and its `input/` and `output/` (v0.7) are neither read nor named: the app has no question,
note or line for them, and no tool in `tools/` converts them. A date holding only such files shows as a
date with nothing saved; one whose `day.toml` is of the old shape is damage like any other
([messages › Opening](../ui/messages.md)). Data of v0.1 and v0.4 is still named and never read. It replaces
D-APP-36 (Update's backups and `tools/update-backup.py`) and D-APP-45 (`tools/migrate-journal.py`).

**Why.** The owner's words (2026-12-01): every data folder is migrated; the Python scripts go, and with
them the app's checks and messages that named them.

**Applies to.** [Start](../ui/start.md), [Day](../ui/day.md), [accounts › Data of older
versions](../app/accounts.md#data-of-older-versions), [development](../../development/README.md).

## D-APP-49 — The changelog lists every build since the previous minor or major release

**Decision.** `app/CHANGELOG.md`, built into the program, has one entry per build, newest first: its version
and date, its marks, then a heading for each page or output it changed (*Search*, *Summary PDFs*, *Data
files*, from a fixed list in a fixed order), and under it each change: its kind (*New*, *Improved*, *Fixed*,
*Changed* or *Removed*), *To do* when it asks the owner for a step, once, without which something is missing
or wrong (its headline names the step), and a short headline of what the owner sees, with nothing under it
(releases up to 0.11.0 keep their detail). Only a change the owner would notice has a line. Something that
works differently or is gone is only its kind, *Changed* or *Removed*.

*Migration* marks a **version**, never a change: the version before it cannot open what it saves, the data
folder's files once this version wrote them, or any copy or backup of them. That is exactly when a build
raises the X of a file it saves (`day.toml`, `orders.csv`, `order-contents.toml`, `parser.toml`,
`config.toml`, `packing-app.toml`): an older copy does not read a file of a higher X
([D-APP-34](#d-app-34--a-copy-reads-its-own-major-version-and-passes-over-what-it-does-not-know)). A raise of
Y is not a migration: the version before still opens the date, for viewing only. A release is marked when any
of its builds was. Its card shows a red *Migration* chip and a warning line, *Dates saved by this version do
not open in v0.9.0-alpha.6 or earlier*, with what to do: copy the data folder with the version you have
before you update, and update every PC together. The changelog's note records each saved file's X and the
version that raised it last; a test compares them with the code, so raising an X without marking its version
cannot pass. A version that stops reading old data says so on its card (*Data of v0.8.0-beta.4 and older no
longer opens*), with no chip.

Every alpha, beta and rc build adds its own
entry. A release (`0.9.0`) replaces its version's alpha, beta and rc entries with one entry that sums them
up, written afresh. A build shows the entries of its own minor version only (a `0.9.x` build: `0.9.0-alpha.1`
to `0.9.x`), so the changelog covers the changes since the previous minor or major release, and after a
release only the release entries. It starts with `0.9.0-alpha.1`, the build after v0.8.0.

**Why.** The owner's words (2026-12-01): show the changes since the previous minor release in the app, each
version bump of the alpha and beta builds, and at a stable release one summary of them all. The tags,
the owner's words (2026-12-02): tags like breaking, UI, backend or database, to see what changed without
reading the whole changelog. Then (2026-12-08): the changelog was "a complete mess", hard to understand,
"really hard just to know which page or what functionality is changed", the scope unclear; it must be
proper, useful, correct and easy to understand, the layout and tags improved, and before a release a list of
builds, after it only the changes between releases. So the page heading names the scope, which *UI*,
*Backend* and *Data* did not, a change has one kind, and *Breaking* stayed the owner's flag; every entry was
rewritten. The owner left the tags to the agent's judgment. Then (2026-12-09, in a session of the manager
app): *Breaking* "is not what i have in mind. i want an indicator that migration is required, when
migration cause backups to be unreadable by previous version". *Breaking* had held three meanings: the
owner must act, something relied on works differently, and data the version before cannot use; only the
last cannot be undone, and the flag did not single it out. It was retired, each meaning given its own
place: *Migration* on the version, *To do* on the change, and the kind alone for the rest. The owner
accepted that proposal. Then (2026-12-25): "i think the changelog is still too verbose. no one will like to
read it", so a change is its headline alone and no legend stands above the builds.

**Applies to.** [Settings › The changelog](../ui/settings.md#the-changelog),
[development](../../development/README.md).

## D-APP-50 — An input in `day.toml` names its shops

**Decision.** Each input of `day.toml` has `shops`: the shop names of the orders written from it, each once,
sorted; empty when no order of it names a sender. An input PDF holds one shop, except one this app wrote
from several, which lists each. Like an input's `order_count` and `couriers`, it counts the orders written
(an order left out names no shop of it), and the app writes it with every change from the date's orders.
The Summary screen and the summary PDFs show an input's shops beside its file name. `day.toml` is `3.1`: an
older copy of this X passes the key over ([D-APP-34](#d-app-34--a-copy-reads-its-own-major-version-and-passes-over-what-it-does-not-know)).
A date saved as `3.0` reads with its shops taken from its orders, and holds them in `day.toml` once it is
migrated ([D-APP-51](#d-app-51--dates-saved-by-an-older-schema-are-migrated-only-when-the-owner-says-so)).

**Why.** The owner's words (2026-12-02): the summary does not say which shop an input PDF belongs to; keep the
shop names at the PDF's level, so the summary reads them from the input and not from every order. A PDF has
one shop unless this app generated it.

**Applies to.** [files](../data/files.md), [summary](../ui/summary.md), [summary PDF](../labels/summary-pdf.md),
[day summary](../labels/day-summary.md).

## D-APP-51 — Dates saved by an older schema are migrated only when the owner says so

**Changed by [D-APP-71](date-files.md#d-app-71--a-date-is-six-files-fix-puts-values-right-and-never-what-was-printed):** a `day.toml` of 3.x and a `config.toml` of 1.x are asked about and migrated the same way, with a `parser.toml` of 1.x ([D-APP-64](app.md)).

**Decision.** At start, and when a data folder is chosen, the app reads the first line of every `day.toml`.
A date whose schema has this copy's X and a lower Y is saved by an older version. Before any date opens the
window asks: **Migrate** or **Open read-only**. Nothing is written before the answer,
and a migration never runs on its own. **Migrate** writes the dates again as this copy writes them, one after
the other under the data folder's lock, each as an ordinary commit (`day.toml` changes; `orders.csv` and
`order-contents.toml` are written whole as at any commit), showing *Migrating dates: 12 of 300* and never
holding the window. A date that cannot be migrated (damaged, a file changed outside the program, another
copy writing) stays as it was; the window names it with its reason and asks again. **Open read-only** opens
every date as it is and writes nothing ([D-APP-33](app.md)); the older format reads as before
([D-APP-34](#d-app-34--a-copy-reads-its-own-major-version-and-passes-over-what-it-does-not-know)), so a date not
migrated is still looked at. Read-only mode never asks. The question is plain and short: a line why
(*Migrate them to make them compatible with this version*) and a general note (*older versions of Packing
may not be able to open or change them*), with no versions or file names. **Details**, closed at first,
holds a plain line per change (*Added the shop names of each input PDF*) and each date with its schema now
and the one it becomes; a migration that left dates opens it, each with its reason.

**Why.** The owner's words (2026-12-02): on open the app always shows a notice before migrating, says which
files are affected, offers to migrate or to open read-only, and never migrates by itself. The owner's
words of 2026-12-10 replace the exact line of 2026-12-09 on what the older version can do afterwards
(*Afterwards that version opens them for viewing only*): not easily understandable, too complicated to say
something simple; the card says why to migrate and a general warning, and the details, hidden at first,
are brief: a mini changelog of what changes, clear and in few words.

**Applies to.** [Start](../ui/start.md#older-dates), [program › Start](../app/program.md#start),
[D-APP-33](app.md).

## D-APP-67 — A saved file's schema changes only in an alpha

**Decision.** A breaking change to a saved file's schema (a raise of its X, with its migration) is built only
in an alpha build of a version. From its first beta on, a version changes no schema at all: a change found
then is planned for the next version, built in its alpha, with every other change to that file in one
migration. Only the owner's words in chat make an exception.

Within a version's alphas a file's schema number is raised once, from the last release's; a later alpha's
change to that file keeps the number and has no migration of its own, because the owner's data migrates
only from the first beta. A date written by an earlier alpha is read as it is, or migrated again from a copy
of the released version's data.

**Why.** The owner's words (2026-12-17): "breaking schema changes are only allowed on alpha versions.
normally beta or higher shouldnt change schema. if any schema changes is needed, it would be strongly
recommended to do it at the next version, usually at alpha". It came with the warnings kept as text in
`day.toml`, found in v0.10.0-beta.2 and left for v0.11 ([Q-APP-31](../questions/app.md)). The second
paragraph: the owner's words (2026-12-20), "dont bump version. i would prefer to bump version once only
while still in alpha. prod only migrates at beta (so far)".

**Applies to.** [development › Rules](../../development/README.md#rules), [AGENTS.md](../../../AGENTS.md).
