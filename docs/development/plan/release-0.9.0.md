# Release 0.9.0

The owner reviews the changelog entry of the release before it is made (the owner's words of 2026-12-10:
draft the changelog of v0.8 to v0.9; the owner reviews it). It sums up every 0.9.0 build since 0.8.0,
written afresh in few plain words: what each change gives, not how it was reached, so a change undone
later (Search's Open on the input PDF) is left out.

## When the owner says yes

1. In `app/CHANGELOG.md`, replace every `0.9.0-alpha`, `-beta` and `-rc` entry with the entry below, dated
   the release day, the owner's changes to it made ([D-APP-49](../../software-design/decisions/versions.md)).
2. Set the version to `0.9.0` (`Cargo.toml`, `Cargo.lock`, `app/package.json`, `app/package-lock.json`,
   the mockups and the version line of [../README.md](../README.md)); the next builds are pre-releases of
   the version the owner names.
3. Move the handoffs of the status block to `docs/archive/`, as a release does.
4. `bash tools/check.sh --coverage`, `bash tools/make-portable.sh`, commit, tag `v0.9.0`, push with the
   tag, and send the build as a 7z.

## The entry

```markdown
## 0.9.0 — <release day>

### Start
- [New, To do] Migrate your dates when asked
  The first start lists the dates saved by 0.8 and asks to migrate them. Migrate adds the shop names
  of each input PDF; Open read-only looks without changing anything.
- [Improved] Starts faster with many months of dates
  Only this month's dates are read at start, an older month when you open it.

### Day screen
- [New] Open shows a PDF inside the app
  Group PDFs, summary PDFs and reprints open in the app's own viewer.

### Plan screen
- [New] Change the label order for one batch
  The label order stands above the groups. A change applies to this batch only.

### Group PDFs
- [New] Labels are sorted by the label order
  Each group PDF follows its group's label order, or its sort rule's. A rule without one sorts as
  in 0.8.

### Batch and day summary
- [Improved] Totals as figures, accounts and couriers side by side
  Orders, units and group PDFs at the top; each account and courier with its share.
- [Improved] Items in columns: Units, Item and Variant
  Variants shows a row per variant. Items shows a row per item; click it to see its variants.
- [New] Shops of each input PDF
  The Inputs table has a Shops column.
- [New] How the labels are sorted
  The sort rule and each group show their label order.
- [Fixed] Counts and long codes read right
  "1 order · 1 unit", and a long group code no longer runs into its name.

### Summary page
- [New] Summary of several dates
  Summary in the title bar adds up any dates, for all accounts or one: totals, orders per day as a
  chart, accounts, couriers and items. Save to PDF saves it.

### Summary PDFs
- [Improved] The pick pages are a table as on the screen
  Units, Item and Variant in columns, the item's name on every row.
- [New] Shops of each input PDF, and how the labels are sorted
  As on the screen.
- [Fixed] Counts read right
  "1 order · 1 unit", and a long group code no longer runs into its text.

### Search
- [Improved] Open shows the order's label in the app
  The group PDF opens at the order's page.
- [Changed] Reprint marks count only reprints from the order's date on
  Reprints made before an order was saved again no longer count.

### Accounts
- [Removed] The dates and their order counts
  Accounts shows each account's name and shops. To see an account's orders, use Summary.

### Sort rules
- [New] Label order: how labels are sorted inside each group PDF
  Sort by a field, then by more fields. A group can have its own. Use legacy order fills in the
  order of 0.8.

### Settings
- [New] View Changelog
  What changed in each build, newest first.
- [Improved] Version support
  Each stored file's version, and which older versions this one can migrate.

### PDF viewer
- [New] A PDF viewer inside the app
  Zoom, pages, search and print. Open with default app opens the PC's viewer.

### Data files
- [New] `day.toml` keeps the shop names of each input PDF
  Schema 3.1. Dates of 3.0 get them when migrated.
- [New] Label orders are kept in `config.toml` and `day.toml`
  Files without one read as before.

### Whole app
- [Fixed] Buttons that cannot be pressed look greyed out
```
