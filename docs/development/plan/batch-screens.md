# Batch screens: reading in place, the sort rule after reading, the summary in the app

The owner's findings of 2026-11-27, written into the design: [D-UI-17 to D-UI-19](../../software-design/decisions/ui-screens.md)
and [D-RULES-7](../../software-design/decisions/rules.md). Archive mode itself is open
([Q-APP-27](../../software-design/questions/app.md)) and is not built here. Built now for v0.8; the journal removal is v0.9 (the owner's split, 2026-11-29).

Tasks in order; each is one commit, under the code rules ([code-rules.md](../code-rules.md): one job per
module, size ceiling, no over-generalising, extract on the third copy, comments only for the not obvious,
proper types). Tests: known-answer fixtures through read → plan → save → verify as the backbone, tables for
fixed truths, coverage not lower; the screens are screenshot-checked at 125 % against Day, Plan and Settings.
Nothing the owner did not approve (AGENTS.md).

## U5 — Finish

- The user guide and its pictures; `bash tools/check.sh --coverage`; `bash tools/make-portable.sh`; the
  handoff in the status of [README.md](README.md).
