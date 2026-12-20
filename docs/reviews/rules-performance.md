# How the rules performed

Read from the records of five projects on 2026-12-20: 110 review rounds of the owner's, the rule files'
history, the UI logs.

## Is every review recorded?

| What | Where | Recorded |
|---|---|---|
| Decisions | `software-design/decisions/` | Yes: 138 in force, 170 numbered since October |
| Looks at a screen | [UI log](../development/ui-log.md) | Since 16 Dec, with the owner's words. Earlier ones are counted from commits |
| Looks at a draft, a proposal, a mock-up | nowhere | **No.** From today they go into the UI log |
| The sessions | Claude's own files | 5 of 51 are left here, 5 of about 50 in olshop-manager-ai. Everything before 17 Dec is gone |
| The owner's global rules | one file, no history | Only the copies kept since 18 Dec |

So the numbers below are the last weeks only, and the kinds of fault are a reader's judgement of the
owner's words.

## The rounds

| Project | Rounds read | Sent back most often |
|---|---|---|
| olshop-packing-ai | 50 | Test case PDFs 11 looks · Date files draft 5 · Read page warnings 4 · (UI log: Parse rules 6, Summary picks 5) |
| olshop-manager-ai | 35 | Pictures with tags 16 looks, and 5 at drawings before it |
| aishell, mpx-web, wsh-draft | 25 | mpx-web prototype 5, never finished |

| Why it came back | Rounds | |
|---|---|---|
| The job was misread: the wrong thing shown or grouped | 29 | ██████████████ |
| Looks | 19 | █████████ |
| Words and names | 15 | ███████ |
| The agent's own slips (not checked, wrong model, not committed) | 10 | █████ |
| A question: hard to find, or the agent's own to answer | 8 | ████ |
| Example data not real | 8 | ████ |
| Too complicated | 8 | ████ |
| Too long | 6 | ███ |
| A rule followed where it did not fit | 6 | ███ |
| Shown without its place in the workflow | 5 | ██ |

## What the records show

**1. A rule written right after a fault did not stop the fault.**

| Fault | Rule written | Came back |
|---|---|---|
| Draft too long | 18 Dec, the schema rules | 13 hours later: "for now just build it first. tldr". A 250-line limit followed and was rejected in 13 minutes |
| Example data not real | 16 Dec, "the hardest data" | 3 hours later: "your pictures arent real data, just bunch of mess". Again on 20 Dec: "very unrealistic" |
| Questions hard to find | 18 Dec, numbered questions | 20 Dec: "i didnt notice at all" |
| Text before the first drawing | 18 Dec | 20 Dec: "wall of text at the beginning" |

**2. What did stop a fault was something done before showing, never a sentence.**

| Done before showing | Result |
|---|---|
| The owner's real data used as it is | The next look gave feedback on the screen, not on the example |
| Checked first, then four short points and one question | "sure", one round |
| Several forms of the same content side by side | Picked in one look, twice |
| What lay under the screen drawn again (Pictures with tags, after looks 9 to 14: "all of them looks complicated. i think i need to rethink the architecture") | Accepted two small looks later |
| A draft with its own "what changed" list and small real samples (wsh-draft) | "quite solid" |

**3. The job is misread more than anything else, and the rules were about something else.** Most rules
are about looks, length and words. The reviewer agent looked at the looks first and was told the job by
the builder, whose reading of the job was the fault.

**4. Rules harden and travel.** Six rounds were a rule followed where it did not fit: "150 lines" in
wsh-draft, the Complexity report line in aishell ("those dev rules for other repos didnt really apply
here"), "It goes against" here. No rule file here has got shorter since 2 Dec.

**5. Rules disagree.** The goal is two looks in this project's rules and five in the global rules. "Ask at once" beside "build the best
pick". In olshop-manager-ai also "a visual choice is made from samples" beside "do not ask which layout".

**6. Many looks at the looks meant the thing under it was wrong.** Pictures with tags: the way a main
picture is marked. The Read page: one finding per set of files.

## Changed today

Small edits to lines that were there; no new check, list or file. The last three rows are the owner's
answer of 2026-12-20: "for the rules just adjust them".

| Where | Before | Now |
|---|---|---|
| `AGENTS.md`, UI rules, schema rules, global rules | A draft lists what it "goes against" | **Fit, not rules:** an earlier idea fits, does not fit or no longer fits, said with what it was for |
| The reviewer agent | Looks first; the job as the builder tells it | The job first: it writes the job back from the pictures alone, then compares with the owner's words. It gets the counts of the real data |
| Example data | "The hardest data, every kind at once" | What the owner really sees, sized from counts: the usual case and the hardest on record |
| The goal | Five looks in the global rules | Two; four or more is slop (the owner's words, 16 Dec) |
| The same part sent back twice | Three arrangements | First ask whether what lies under it is wrong, then three arrangements |
| What is asked | "Ask at once" and "build the best pick", apart | Asked: the job, what is stored, an outcome, a state. Counted, never asked: what the data answers. Looks: the best pick |
| The record | Looks at screens | Looks at drafts, proposals and mock-ups too |
| An answer about a feature still in work | A numbered decision the same day (D-UI-54 one day before the next mock-up changed it) | Kept in the feature's entry in the UI log; numbered when the owner accepts the built feature. Stored data is numbered at once |
| The UI rules | 244 lines, one screen's fixes among the rules for every screen | 232 lines. Twelve fixes left the file; each already stood on its screen's page. A rule that stays says what it is for, where that could be named |
| A line limit for docs | "About 150 lines per file at most" | Gone |

## Left alone

- The UI rules got only a little shorter: most of them do hold for every screen. Eleven have no need that
  could be named from the records (the spacing steps, one size per kind, left edges line up, among them);
  they stand as they were.
- Five places where the UI rules and a screen's page say different things are not changed: one thing
  scrolls (Parse rules' list scrolls on its own, the owner's pick); a daily screen shows no rule's working
  (Summary shows each group's filter); a file name never wraps (Summary's inputs show it whole); long work
  shows **Cancel** (Check data has **Stop**); the screens' page still names a 15-inch screen at 125 %.
- olshop-manager-ai's own rule files still have the goal of five looks, the rules of point 5 that disagree,
  and the schema rules in their older form. That is for a session in that project.
- Nothing was added for point 2: each thing in its table already is a rule. The records say the sentence
  alone was not enough, so the reviewer agent now checks for it.
