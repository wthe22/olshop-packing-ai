<script lang="ts">
  // Sort: the label groups in order with their counts and order contents, the sort rule to pick and
  // *Edit* to change it, and *Use* to untick a group for this batch only; *Save batch* writes the batch.
  // An amend uses the same screen, titled *Amend batch `<b>`*, with *Save batch `<b>` again* and a
  // bottom *Cancel amend*. The top button is *Back* on both and it never asks or discards: it
  // returns to the PDF selection page the batch came from — a new batch's file list, or the
  // amend's selection page — with the files still listed (only that page's *Cancel* and
  // *Cancel amend* discard).
  import { onMount, untrack } from "svelte";
  import * as batch from "../lib/api/batch";
  import { listen } from "@tauri-apps/api/event";
  import { texts } from "../texts";
  import { ruleChoices } from "./planFlow";
  import PlanInputs from "./PlanInputs.svelte";
  import PlanReminders from "./PlanReminders.svelte";
  import PlanRow from "./PlanRow.svelte";
  import SaveProgress from "./SaveProgress.svelte";
  import { findingsOf, type Findings } from "./saveCheck";
  import ReadFindings from "./ReadFindings.svelte";
  import { findingsOf as readFindings } from "./findings";
  import DayTitle from "./DayTitle.svelte";
  import ReadSaved from "./ReadSaved.svelte";

  let {
    day,
    today,
    batchNumber,
    read,
    onSaved,
    onFailed,
    onBack,
    onEditRule,
    onCancel,
    saveAtOnce = () => false,
  }: {
    // The open date, which the batch is saved into, shown over the bar; and today.
    day: string;
    today: string;
    batchNumber: number;
    read: batch.ReadResult;
    onSaved: (result: batch.SaveResult) => void;
    // The save stopped on an error, shown here.
    onFailed: () => void;
    // *Back* (top): return to the PDF selection page — a new batch's file list, or the amend's
    // selection page — with the files still listed and the draft kept (a new *Read labels*
    // replaces it). Never asks and writes nothing.
    onBack: () => void;
    // *Edit*: the Sort rules screen on this batch's rule; a save rebuilds the plan.
    onEditRule: () => void;
    // *Cancel amend* (bottom): leave the batch for the Day screen and discard its draft. Never
    // asks, because an amend writes nothing before *Save batch `<b>` again*.
    onCancel: () => void;
    // Whether to save as the screen opens: an interrupted save is tried again.
    saveAtOnce?: () => boolean;
  } = $props();

  // The batch number for the header and the amend's title: the amended batch for an amend,
  // else the next batch number.
  const batchNo = $derived(read.amend ?? batchNumber);
  const amending = $derived(read.amend !== null);

  // The read result is fixed for the life of the screen; the view is then updated by `plan`.
  // (`untrack`: the screen starts from it once; it is not a value the read keeps in step.)
  let view = $state.raw<batch.PlanView>(untrack(() => read.plan));
  let expanded = $state<string[]>([]);
  let error = $state<string | null>(null);

  let saving = $state(false);
  let saveError = $state<string | null>(null);
  // The check before saving's progress (the `save-progress` event: the stage and a progress bar)
  // and the findings dialog it shows when the save stopped.
  let saveProgress = $state<batch.SaveProgress | null>(null);
  let findings = $state<Findings | null>(null);

  // The changes are made one after another as they were pressed: each answer is the plan with all of them.
  let changes: Promise<void> = Promise.resolve();
  const change = (make: () => Promise<batch.PlanView>): Promise<void> =>
    (changes = changes.then(async () => {
      error = null;
      try {
        view = await make();
      } catch (e) {
        error = String(e);
      }
    }));

  // **Sort rule**: the plan built again from another rule; a tick made here goes.
  const chooseRule = (name: string) => change(() => batch.chooseRule(name));

  async function toggleUse(row: batch.PlanRow, checked: boolean) {
    if (row.kind === "generated") return;
    const { index } = row;
    await change(() => batch.plan([{ kind: "set_skipped", index, skipped: !checked }]));
  }

  function toggleExpanded(key: string) {
    expanded = expanded.includes(key)
      ? expanded.filter((item) => item !== key)
      : [...expanded, key];
  }

  // *Save batch*: write the batch and go to the Day screen. While it runs its stage and a progress bar
  // are shown (the `save-progress` event) in a dialog that takes every other press. When the check before saving
  // finds something and this is not the dialog's *Save anyway*, the findings dialog opens and the
  // draft is kept.
  async function save(saveAnyway = false) {
    saving = true;
    saveError = null;
    saveProgress = null;
    findings = null;
    const unlisten = await listen<batch.SaveProgress>("save-progress", (event) => {
      saveProgress = event.payload;
    });
    try {
      await changes;
      const result = await batch.saveBatch(saveAnyway);
      findings = findingsOf(result);
      if (result.saved) onSaved(result);
    } catch (e) {
      saveError = String(e);
      onFailed();
    }
    unlisten();
    saving = false;
    saveProgress = null;
  }

  onMount(() => {
    if (saveAtOnce()) void save();
  });

  // *Back*: return to the PDF selection page with the files still listed —
  // the draft is kept and a new *Read labels* replaces it, so a tick made here is lost.
  // It is not a discard and it never asks.
  function back() {
    onBack();
  }

  const rowKey = (row: batch.PlanRow) => (row.kind === "generated" ? "generated" : String(row.index));
</script>

<main>
  <div class="day-top">
    <DayTitle {day} {today} inBatch />
    <div class="bar">
      <h2>{amending ? texts.plan.amendTitle(batchNo) : texts.plan.batch(batchNo)}</h2>
      <span class="sub">·</span>
      <label class="rule">
        {texts.plan.sortRule}:
        <select
          value={view.sort_rule}
          onchange={async ({ currentTarget }) => {
            await chooseRule(currentTarget.value);
            // A rule the back end refused goes back.
            currentTarget.value = view.sort_rule;
          }}
        >
          {#each ruleChoices(view) as rule (rule)}
            <option value={rule}>{rule}</option>
          {/each}
        </select>
      </label>
      <button onclick={onEditRule}>{texts.plan.editRule}</button>
      <span class="sub">· {texts.plan.counts(read.pages, read.orders, read.already_saved)}</span>
      <span class="grow"></span>
      <button onclick={back}>{texts.plan.back}</button>
    </div>
  </div>

  <PlanInputs shops={read.batch_shops} inputs={read.inputs} />

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if view.no_groups}
    <p class="no-groups">{texts.noGroups}</p>
  {/if}

  <PlanReminders reminders={view.reminders} />

  <table>
    <thead class="column-heads">
      <tr>
        <th class="c-use">{texts.plan.use}</th>
        <th class="c-group">{texts.plan.group}</th>
        <th class="c-orders">{texts.plan.orders}</th>
        <th class="c-runs">{texts.plan.runs}</th>
        <th class="c-file">{texts.plan.fileName}</th>
      </tr>
    </thead>
    <tbody>
      {#each view.rows as row (rowKey(row))}
        <PlanRow
          {row}
          open={expanded.includes(rowKey(row))}
          onToggleUse={(checked) => toggleUse(row, checked)}
          onToggleOpen={() => toggleExpanded(rowKey(row))}
        />
      {/each}
    </tbody>
  </table>

  <!-- The problems ignored, the warnings and what *Check* on the file list found on the dates before,
       last, so their tables never push a daily button down. -->
  <ReadFindings findings={readFindings(read)} inputs={read.inputs} />
  <ReadSaved earlier={read.earlier} numbers={new Map(read.inputs.map((input, at) => [input.path, at + 1]))} />

  <!-- The foot stays in view at the window's bottom while the plan scrolls. -->
  <div class="end">
    <div class="foot">
      <span class="grow"></span>
      {#if amending}
        <button onclick={onCancel}>{texts.plan.cancelAmend}</button>
      {/if}
      <button
        class="primary"
        disabled={view.has_duplicate_names || saving}
        title={view.has_duplicate_names ? texts.plan.saveDuplicate : undefined}
        onclick={() => save()}>{texts.plan.save}</button
      >
    </div>

    {#if saveError}
      <p class="error">{saveError}</p>
    {/if}
  </div>
</main>

<!-- Outside the foot, whose layer lies under the head's: the dialog takes the head's presses too. -->
<SaveProgress
  {saving}
  progress={saveProgress}
  {findings}
  onSaveAnyway={() => save(true)}
  onCancel={() => (findings = null)}
/>

<style>
  main {
    padding: 1rem 1.5rem;
  }

  .bar {
    display: flex;
    align-items: center;
  }

  h2 {
    margin: 0;
    font-size: 1.15rem;
    font-weight: 700;
  }

  .grow {
    flex: 1;
  }

  .rule {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    margin: 0 0.5rem;
  }

  .no-groups {
    margin: 0 0 var(--gap);
    color: var(--text-muted);
    font-weight: 600;
  }

  /* The groups as one card: a head row, then a ruled row per group. */
  table {
    width: 100%;
    table-layout: fixed;
    margin: var(--gap) 0 var(--gap-group);
    border: 1px solid var(--border);
    border-collapse: separate;
    border-spacing: 0;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  table > :global(tbody > tr:last-child > td) {
    border-bottom: none;
  }

  th {
    padding: 0.4rem 0.4rem;
  }

  th:first-child {
    padding-left: 0.75rem;
  }

  /* The column widths sit on the header cells; a row's cells line up under them. */
  th.c-use {
    width: 2.5rem;
  }

  th.c-orders,
  th.c-runs {
    width: 6rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  th.c-file {
    width: 17rem;
  }

  .sub {
    margin-left: 0.75rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    font-weight: 400;
  }

  .end {
    position: sticky;
    bottom: 0;
    margin-top: var(--gap-group);
    padding-bottom: 0.6rem;
    border-top: 1px solid var(--border);
    background: var(--bg);
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding-top: 0.6rem;
  }
</style>
