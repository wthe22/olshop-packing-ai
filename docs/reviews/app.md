# APP: the owner's feedback

The owner's findings on batches, the data folder, revert and amend, and the program folder. Open items
only; see [README](README.md).

## R-APP-2 — A full workflow of the program, to verify

**Present.** The steps are written in one place: [the program's workflow](../software-design/workflow/README.md),
every step with its algorithm, the invariants I1–I12 it keeps and the verification matrix.

**Wanted.** The whole workflow in one place — steps, processing logic and algorithms — so the owner can verify
that they are correct.

**Waits for the owner's reading.** A step the owner finds wrong is written here as an item, one each; the
points R1 had to settle are listed in [the plan's status](../development/plan/README.md).

## R-APP-21 — A rework of a date's files

**Present.** [files.md](../software-design/data/files.md): `day.toml` 3.2, `orders.csv` 2.2, `order-contents.toml` 1.1.

**Wanted.** A batch or a date read again after a fix to `parser.toml`, `day.toml` unchanged: what went in
(`day.toml`), where each page was printed (`output-pages.csv`), the read of every page (`input-pages.csv`), its
problems and answers (`problems.toml`), the order
contents (`order-contents.toml`) and the counts (`summary.toml`), apart; the owner's draft is [day-toml-draft.md](day-toml-draft.md).

**Waits for the owner's draft.** The owner is still writing it; nothing of it is planned or built until the
owner says it is ready.
