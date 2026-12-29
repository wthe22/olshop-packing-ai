# The whole repository made faster and simpler

The owner's words (2026-12-29): *"next version will be full repo optimizations. do full code review on the repo,
also check if there are any rules that cause dev problems."* The review was done that day on v0.12.0, by reading
all code of `crates/` and `app/`. Nothing was run or timed for it but the full check: **a speed claim below is a
reading, measured before and after its fix**, on the hard data of [UI rules](../ui-rules.md#a-slow-pc-for-years).

The owner's answer the same day: *"all goes to v0.13. yes, alphas should not be slow. ofcourse. who keeps trash
around"*: every part goes into v0.13, with no v0.12.1; dead code, copies and outdated texts go. The build, the check
and their rules are done, and so are the faults that could harm a day's work. No item adds an outcome, a state, a stored field or a choice. The items marked **yes
needed** wait for a yes of their own. `S/M/L` is the effort. **✓** is a finding a second reader followed through the code. Paths: `cmd/` is
`app/src-tauri/src/commands/`, `lib/` is `app/src/lib/`. Each fault gets the test that fails before its fix.

## 2. The window freezes, or a press does what it should not

| | What happens | Where | Fix | |
|---|---|---|---|---|
| 2.12 ✓ | The window's × loses unsaved rules and shops without a question (**yes needed**) | `app/src/routes/+page.svelte:38` | `mayClose()` asked there too, its question as it is | S |

## 3. Speed, what is waited for most first

| | Slow | Where | Fix | |
|---|---|---|---|---|
| 3.9 | A **Printed** tick runs the whole save protocol for one small file (**yes needed**: [save](../../software-design/data/save.md), D-APP-56) | `crates/batch/src/after.rs:18` | The same checks, then `day.toml` replaced once | M |

## 4. Names

- **Leave alone:** the save protocol and its stop-at-each-step tests, the independent verifier, the one PDFium thread, dates
  walked from disk, texts in their own modules.

## 6. Rules that slow the work

| | The rule | What it costs | Change |
|---|---|---|---|
| 6.3 | One rule in up to seven places: the owner's global file, `AGENTS.md`, the guides, the agent's notes | About 11,000 words read before any code, 15,000 before a screen; a changed rule is changed in one of them | Each rule in one place of the repository, the others a link |
| 6.5 | A screen's whole UI log entry is read before each round (Reminders: 4,300 words) | Read again after each compaction, mostly drawings that were dropped | On top of each entry what holds now, in a few lines; the looks under it |

The 500- and 800-line ceilings stay: they bend one file, `shell.svelte.ts`, which part 2 takes apart.
