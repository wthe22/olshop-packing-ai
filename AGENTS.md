# Rules for coding agents

This file holds the hard rules; the guides hold the rest. Read `docs/development/README.md` (the build's
rules, the repository, versions), then `docs/development/plan/README.md` (the status and the handoffs; its
first unfinished task, its file in `docs/development/plan/`, is the work), then the guide for the work:

| Work | Guide |
|---|---|
| Any code, and every subagent you start (name it in the instruction) | `docs/development/code-rules.md` |
| A change the owner sees | `docs/development/ui-rules.md` |
| A change to stored data: a file, a field, a rules file | `docs/development/schema-rules.md` |
| Tests and coverage | `docs/development/testing.md`, `crate-tests.md`, `coverage.md` |
| Docs: which folder, IDs, writing | `docs/README.md` |
| The system being built | `docs/software-design/` (the workflow, the stored data, the decisions) |
| A one-time setup step | `docs/development/setup.md` |

## Hard rules

- **Build everything the owner asked for, now.** Every request of the owner's, and every part of it written
  into the design, is built in full in the session that receives it. Nothing goes into `docs/development/plan/`
  as later work, and no phase waits for another, unless the owner says so in words. A handoff never ends a
  session while requested work is unbuilt.
- **Ask at once.** A choice only the owner can make is asked in chat the moment it is found (options and a
  recommended default), before building on it, never picked silently; the answer goes into `decisions/`.
  `questions/` only keeps a question the owner leaves unanswered. An answer about how a feature still in
  work looks or behaves is kept in that feature's entry in the
  [UI log](docs/development/ui-log.md) and gets its D- number when the owner accepts the built feature;
  an answer about stored data is numbered at once.
- **Fit, not rules.** What the owner said about a screen, a flow, a wording or a schema is an idea that
  fitted a need at one place, not a rule; a feature still in work has nothing fixed. Every design and every
  review starts from what the job needs at this place. An earlier idea or decision fits, does not fit or no
  longer fits, said with what it was for, never "goes against"; a better idea is never held back because of
  an earlier choice. A rule in the guides is applied where its need is, not wherever its words match. The
  hard rules on this page stay: they are needs the owner has everywhere.
- **Nothing the owner did not approve.** Never add a stored file, a field, a record, a mechanism or a
  feature the owner did not ask for or approve. A tool an agent needs for its own work stays the agent's:
  never stored in the owner's data, never shipped, never written into the design. When a goal seems to need
  new data or machinery, ask at once, with the simplest option as the default.
- **Few outcomes.** However many cases there are, the owner has only a few outcomes to remember, the
  words of [outcomes.md](docs/software-design/workflow/outcomes.md): saved; a **block**; a **problem**
  (its **Fix**, or **Ignore and continue**); a **warning**; **left out**; **refused**, with nothing
  changed. Every case ends in one of these: a new case is a row on that page, never a new word. A
  question the app already asks (**Save anyway** or **Cancel**, a change that did not finish) is reused
  as it is. A guard is welcome; a guard
  with an outcome of its own is not. A new outcome, a new state, a stored answer, or a rule that squares
  two things with each other is the owner's choice: asked at once, with "none" as the default. Before
  asking, check whether the program can simply not do the thing that needs it, and whether a decision in
  force already gives the plain rule. A case that practically never happens stops: no question, no field.
- **Few choices.** Every option, setting and question the program puts in front of the owner is a cost.
  One is added only when it stands on its own: its answer changes nothing about what another choice
  means, and the owner can answer it without thinking through what follows. A case that fails this gets
  one fixed, dull behaviour instead of a choice. A choice that only matters with another one is a sign
  the two are one thing, or that neither is needed.
- **One migration per change of stored data.** A change to the shape of stored data ships with every other
  requested change to that data, in one build with its migration. The app never migrates on its own, and
  read-only writes nothing ([D-APP-33](docs/software-design/decisions/app.md)). A schema changes only in an
  alpha build: from a version's first beta on, a needed change goes to the next version's alpha
  ([D-APP-67](docs/software-design/decisions/versions.md)). Within the alphas a file's schema number is
  raised once; a later alpha's change keeps it and has no migration of its own.
- **Confidential:** `samples/`, `work/` and `tmp/` are real data. Never commit them; never copy a real ID,
  name, phone number or address into code, tests, docs or commit messages. Use made-up values
  (`JY0000001234`, `580000000000000001`).
- **Checks:** `bash tools/check.sh` before every commit, and before an alpha nothing more; before a beta, an
  rc and a release `bash tools/check.sh --coverage`. After work on the app, `bash tools/make-portable.sh` so
  the owner can test `var/`; a failed check or build is said, and the work is not called ready. Never weaken a check or add to a baseline. A task report states:
  size gate passed, no new lint suppression, coverage not lower, and no new outcome, state or choice (or
  which one, with the owner's yes).
- **Another session may be editing:** run `git status` and `git log --oneline -5` before editing a file, never
  touch a file another session owns, and commit by path (`git commit -m "…" -- <your files>`).
- **Commit and push** to `origin main` after each finished task, deleting the task from the plan.
- **Hand off** whenever the next step is the owner's: a committed handoff in the status block of
  `docs/development/plan/README.md` (what to review, where to write answers, what to do with each answer).
- **Words:** the owner is "the owner", never he/she/they/it/you; the dropship supplier is "the supplier",
  never its real name.
