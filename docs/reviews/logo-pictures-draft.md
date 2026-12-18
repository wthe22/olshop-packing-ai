# The logos' pictures: the draft

Review 3 of the logos' pictures ([D-APP-70](../software-design/decisions/app.md),
[schema rules](../development/schema-rules.md)): the owner's answers to Q1 to Q3 applied, Q4 asked again.
This is not the design and it is not built. The design in force is
[parser.toml](../software-design/rules-file/parser.md).

**The jobs:** see which logo a hash is, on Parse rules and in the courier question; spot a logo answered
wrongly and move it.

**The owner's answers to review 1** (2026-12-18):

- Q1, one logo row for several hashes or one row per hash: "i think each with its own hash. you cant
  reliably implement the feature to detect if its the same picture anyway right?"
- Q2, an older logo's picture: "sure. next read". It is taken when a read next carries the logo.

**The owner's answers to review 2** (2026-12-18):

- Q1, the masked logo: "sure". It stays kept as it is; the logo question keeps the byte hash.
- Q2, Check fills pictures: "take for now, we can adjust it in the future if not needed anymore".
- Q3, the courier question: "if drawing the box is always possible then good. but what do you mean by
  needs nothing saved?". The read already knows where the logo sits on the page, so the box is drawn from
  that as the question opens; no picture file is needed for it. It is possible whenever a logo is the clue,
  a logo kept by its appearance hash too. A clue from words (keywords, a tracking ID's form) has no image to
  box and says so in words.
- Q4 was not clear; it is [asked again](#questions).

## The files

Each kept hash gets one picture, a PNG named by the hash, in a folder `logos\` beside `parser.toml`. A
removed hash's picture stays ([Q4](#questions)). `parser.toml` does not change.

```
packing-data\
  parser.toml               unchanged: each logo a hash and a description
  config.toml
  logos\                    new: one picture per hash kept when a label printed it
    3a5f0c2e9b81d4f7.png    J&T Express's logo, as the label printed it
    753ccbd14749befa.png    J&T Cargo's masked logo, kept by its appearance hash
    c0ffee0000000001.png    a channel strip (Not couriers)
    c0ffee0000000002.png    the same strip under its other byte hash: the same picture again
  2026-10-07\ …
```

- **What a picture is:** the image as the label printed it, drawn on white, at most 240 px on its long side.
  It is the picture the logo question already shows. It is 3 to 20 KB, about 150 to 250 KB for the
  owner's 12 kept logos.
- **Who writes it:** the program only, from a label page, once per hash; it is never drawn again. The
  owner never types or picks a picture. An image that cannot be drawn alone is cut from the page's own
  picture, as the logo question shows it.
- **A copy:** a picture is a copy of an image a label printed, kept so Parse rules can show it. Its home is
  the input PDFs; a read rebuilds it. The hash's row lives in `parser.toml` alone.

### The cases, filled in

| Case | `parser.toml` | `logos\` | Parse rules shows |
|---|---|---|---|
| A logo answered in the logo question | `{ hash = "3a5f0c2e9b81d4f7" }` under J&T Express · Default | `3a5f0c2e9b81d4f7.png`, written by the answer | the picture beside its hash |
| A logo kept before this build, printed again | unchanged | `<hash>.png`, written by the first read that carries it | the picture |
| A logo kept before this build, not printed since (1 of the owner's 12 in 42 dates) | unchanged | none | *No picture yet* |
| The masked logo, kept by its appearance hash | `{ hash = "753ccbd14749befa" }` | `753ccbd14749befa.png`, named by the hash kept, not by its bytes | the picture |
| One strip under two byte hashes (a real case: 390 pages on 40 dates) | two rows under Not couriers | two files, the same picture | two rows, each with the picture |
| A logo answered wrongly, then **Move to** | the row moves to the other profile | unchanged | the picture on its new profile |
| A logo forgotten with × and **Save**, a profile deleted, or a hash taken out by hand | the row is gone | its picture stays ([Q4](#questions)) | nothing; the picture shows again if the hash is kept again |
| A hash typed with **+ Add** | the new row | none | *No picture yet*, until a read carries it |

## Who writes, who reads

| Change | Writes |
|---|---|
| The logo question's answer (a courier's button, *Not a courier*, **New courier**) | `logos\<hash>.png` from the page, then `parser.toml`, both under the data folder's lock the answer already takes |
| A read (**Read labels**, a read again) that meets a kept hash with no picture | `logos\<hash>.png`. A read that holds the lock already writes under it; otherwise it tries the lock once, without waiting, and if another copy holds it, the picture is left for the next read. Never when the app is read-only ([D-APP-33](../software-design/decisions/app.md)) |
| **Check** of a date (one date, or each in **Check all**) that meets a kept hash with no picture | the same as a read: the one thing Check writes ([D-APP-52](../software-design/decisions/date-files.md#d-app-52--check-data-is-a-page-of-its-own-what-differs-from-the-labels-and-fix) says Check writes nothing; the owner's Q2) |
| Parse rules: **Save**, **Move to**, × | `parser.toml` only |

Every write into `logos\`, the cleanup of a `.partial` included, holds the lock.

| Screen | Reads |
|---|---|
| Parse rules › Label profiles and *Not couriers*, **Edit**: each logo row | its picture, or *No picture yet* |
| Parse rules › Label profiles, **View**: the table's *Logos* column | the pictures of each profile (today a count; see [can wait](#can-wait-until-the-build)) |
| A read, a Check of a date | which pictures exist: `logos\` is listed once, 12 to 16 names |
| The courier question | nothing from `logos\`: a box round each image on the page whose logo names a courier, drawn on the page as the logo question boxes its logo ([D-UI-51](../software-design/decisions/ui-screens.md)) |

A saved batch keeps the `parser.toml` it was read with. It does not keep the pictures: they change nothing
in a read.

[D-APP-70](../software-design/decisions/app.md) names the courier question too. It shows the logo itself by
the box on the page (Q3), not by a stored picture.

## A write that stops halfway

- A picture is written as `<hash>.png.partial`, then renamed. A `.partial` left behind is deleted at the
  next write into `logos\`.
- The logo question writes the picture first and `parser.toml` last, so `parser.toml` decides. A picture
  with no hash in `parser.toml` is never shown. A hash with no picture shows *No picture yet* until a read
  carries it.

## Against today

- `parser.toml`, the date files and `config.toml` do not change. `logos\` is new.
- **No migration:** `logos\` starts empty. A version before this one ignores it, since dates are found by
  their folder's name. No `Migration` mark in the changelog.
- The owner's 12 kept logos: 11 were printed in the last 42 dates, so each gets its picture at the first
  read that carries it. Four of them print on 40 or more of the 42 dates; the rarest printed on 7. The 12th
  shows *No picture yet* until it is printed again, or a Check meets it on an older date.
- [data/README.md](../software-design/data/README.md) gets a row for `logos\` in its table, of the kind
  *Copy*, rebuilt by a read. *One writer* names a read and a Check that take a picture: the one write each
  makes, which tries the lock once and never waits. Today that section says reading needs no lock.
- Check's one write goes into [D-APP-52](../software-design/decisions/date-files.md#d-app-52--check-data-is-a-page-of-its-own-what-differs-from-the-labels-and-fix)
  and [check-data.md](../software-design/ui/check-data.md), which say Check writes nothing.
- The courier question's box goes into [new-batch.md](../software-design/ui/new-batch.md) and
  [D-UI-51](../software-design/decisions/ui-screens.md), which box only the logo question's logo today.

**The other shape, not picked:** each logo's picture inside `parser.toml`, as text (`picture = "iVBOR…"`).
It is one file, but `parser.toml` grows from about 6 KB to about 300 KB and can no longer be read or edited
by hand. Every saved batch's copy of the rules would also carry the pictures.

## Questions

Q1 to Q3 are answered ([above](#the-logos-pictures-the-draft)).

**Q4. When a logo leaves Parse rules, does its picture file go too?** Say the owner removes a channel strip
with × by mistake, saves, then types its hash back with **+ Add**. If the file was kept, the strip's picture
shows again at once. If it was deleted, the row shows *No picture yet* until a read carries the strip.
The usual way back is the next read's logo question, which takes the picture from the page anyway, so
there the choice changes nothing. Deleting saves a few KB, but then **Save** writes into `logos\` too, and a
hash taken out of `parser.toml` by hand still leaves its file.
**Recommendation:** keep the file: a logo added back shows its picture at once, and **Save** stays a write
of `parser.toml` only.

### Can wait until the build

- The profiles' table in **View**: small pictures in the *Logos* column in place of the count. Drawn on the
  default: the pictures, at most 4 in a row, then *+2*.

On the owner's question in Q1: the app can tell when two images look the same. That is how it knows the
masked logo, by its appearance hash. With one row per hash, it never needs to: two byte hashes of one strip
are two rows showing the same picture.
