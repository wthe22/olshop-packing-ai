<script lang="ts">
  // Plan: the label groups in order with their counts and order contents, and the per-batch
  // changes (*Use*, move, add, rename, the label orders); *Save batch* writes the batch and its
  // summary PDF. An
  // amend uses the same screen, titled *Redo batch `<b>`*, with *Save batch `<b>` again* and a
  // bottom *Cancel amend*. The top button is *Back* on both and it never asks or discards: it
  // returns to the PDF selection page the batch came from — a new batch's file list, or the
  // amend's selection page — with the files still listed (only that page's *Cancel* and
  // *Cancel amend* discard).
  import { untrack } from "svelte";
  import * as batch from "../lib/api/batch";
  import type { SortKey } from "../lib/api/rules";
  import { listen } from "@tauri-apps/api/event";
  import { texts } from "../texts";
  import { planButtons, ruleChoices, warningsByFile } from "./planFlow";
  import AddGroupForm from "./AddGroupForm.svelte";
  import LabelOrderEditor from "./LabelOrderEditor.svelte";
  import { describe } from "./labelOrder";
  import PlanInputs from "./PlanInputs.svelte";
  import PlanRow from "./PlanRow.svelte";
  import SaveProgress from "./SaveProgress.svelte";
  import { findingsOf, type Findings } from "./saveCheck";
  import { earlierLines, leftOutLines } from "./repeats";
  import DayTitle from "./DayTitle.svelte";

  let {
    day,
    today,
    batchNumber,
    read,
    onSaved,
    onBack,
    onChangeRepeats,
    onEditRule,
    onCancel,
  }: {
    // The open date, which the batch is saved into, shown over the bar; and today.
    day: string;
    today: string;
    batchNumber: number;
    read: batch.ReadResult;
    onSaved: (result: batch.SaveResult) => void;
    // *Back* (top): return to the PDF selection page — a new batch's file list, or the amend's
    // selection page — with the files still listed and the draft kept (a new *Read labels*
    // replaces it). Never asks and writes nothing.
    onBack: () => void;
    // *Change* beside the copies left out: back to Repeated orders.
    onChangeRepeats: () => void;
    // *Edit sort rule*: the Sort rules screen on this batch's rule; a save rebuilds the plan.
    onEditRule: () => void;
    // *Cancel amend* (bottom): leave the batch for the Day screen and discard its draft. Never
    // asks, because an amend writes nothing before *Save batch `<b>` again*.
    onCancel: () => void;
  } = $props();

  // The batch number for the header and the amend's title: the amended batch for an amend,
  // else the next batch number.
  const batchNo = $derived(read.amend ?? batchNumber);
  const amending = $derived(read.amend !== null);
  // The top button (*Back* on both) and the amend's bottom *Cancel amend*, from the pure helper.
  //
  const buttons = $derived(planButtons(read.amend));

  // The read result is fixed for the life of the screen; the view is then updated by `plan`.
  // (`untrack`: the screen starts from it once; it is not a value the read keeps in step.)
  let view = $state<batch.PlanView>(untrack(() => read.plan));
  let showWarnings = $state(false);
  let showLeftOut = $state(false);
  const leftOut = $derived(leftOutLines(read.repeats));
  // What *Check* on the file list found on the dates before: a warning, also here.
  let showEarlier = $state(false);
  const earlier = $derived(read.earlier ? earlierLines(read.earlier) : []);
  const warningGroups = $derived(warningsByFile(read.warnings));
  let expanded = $state<string[]>([]);
  // The batch's label order opened for a change under its line.
  let changingOrder = $state(false);
  let error = $state<string | null>(null);

  let saving = $state(false);
  let saveError = $state<string | null>(null);
  // The check before saving's progress (the `save-progress` event: the stage and a progress bar)
  // and the findings dialog it shows when the save stopped.
  let saveProgress = $state<batch.SaveProgress | null>(null);
  let findings = $state<Findings | null>(null);

  let showAdd = $state(false);

  async function apply(edits: batch.PlanEdit[]) {
    error = null;
    try {
      view = await batch.plan(edits);
    } catch (e) {
      error = String(e);
    }
  }

  // **Sort rule**: the plan built again from another rule; the changes made here go.
  async function chooseRule(name: string) {
    error = null;
    try {
      view = await batch.chooseRule(name);
    } catch (e) {
      error = String(e);
    }
  }

  function toggleUse(row: batch.PlanRow, checked: boolean) {
    if (row.kind === "generated") return;
    apply([{ kind: "set_skipped", index: row.index, skipped: !checked }]);
  }

  function move(row: batch.PlanRow, up: boolean) {
    if (row.kind === "generated") return;
    apply([{ kind: up ? "move_up" : "move_down", index: row.index }]);
  }

  function rename(row: batch.PlanRow, name: string) {
    if (row.kind === "generated") return;
    apply([{ kind: "rename", index: row.index, name }]);
  }

  // A group's own label order, or `null` for the batch's.
  function setOrder(row: batch.PlanRow, order: SortKey[] | null) {
    if (row.kind === "generated") return;
    apply([{ kind: "set_group_order", index: row.index, order }]);
  }

  function toggleExpanded(key: string) {
    expanded = expanded.includes(key)
      ? expanded.filter((item) => item !== key)
      : [...expanded, key];
  }

  // *Add* on the add form: the new entry goes at the plan's own add position. `false` leaves the
  // form open; the error line above the table says why.
  async function addGroup(code: string, name: string, condition: string): Promise<boolean> {
    await apply([
      {
        kind: "add",
        at: view.add_at,
        code,
        name,
        condition,
      },
    ]);
    return error === null;
  }

  function toggleAdd() {
    showAdd = !showAdd;
  }

  // *Save batch*: write the batch and go to the Day screen. While it runs the
  // stage and a progress bar are shown (the `save-progress` event). When the check before saving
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
      const result = await batch.saveBatch(saveAnyway);
      findings = findingsOf(result);
      if (result.saved) onSaved(result);
    } catch (e) {
      saveError = String(e);
    }
    unlisten();
    saving = false;
    saveProgress = null;
  }

  // *Back*: return to the PDF selection page with the files still listed —
  // the draft is kept and a new *Read labels* replaces it, so the per-batch changes are lost.
  // It is not a discard and it never asks.
  function back() {
    onBack();
  }

  const rowKey = (row: batch.PlanRow) => (row.kind === "generated" ? "generated" : String(row.index));
</script>

<main>
  <DayTitle {day} {today} inBatch />
  <div class="bar">
    <h2>{amending ? texts.plan.amendTitle(batchNo) : texts.plan.batch(batchNo)}</h2>
    <span class="sub">·</span>
    <label class="rule">
      {texts.plan.sortRule}:
      <select value={view.sort_rule} onchange={(event) => chooseRule(event.currentTarget.value)}>
        {#each ruleChoices(view) as rule (rule)}
          <option value={rule}>{rule}</option>
        {/each}
      </select>
    </label>
    <span class="sub">· {texts.plan.counts(read.files, read.pages, read.orders, read.already_saved)}</span>
    <span class="grow"></span>
    <button onclick={back}>{buttons.top}</button>
  </div>

  <PlanInputs shops={read.shop_orders} inputs={read.inputs} />

  {#if leftOut.length > 0}
    <div class="warnings">
      <button class="link" onclick={() => (showLeftOut = !showLeftOut)}>
        {texts.plan.leftOut(leftOut.length)}
      </button>
      <button onclick={onChangeRepeats}>{texts.plan.changeRepeats}</button>
      {#if showLeftOut}
        <ul>
          {#each leftOut as line}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}

  {#if earlier.length > 0}
    <div class="warnings">
      <button class="link" onclick={() => (showEarlier = !showEarlier)}>
        {texts.repeats.earlierPlan(earlier.length)}
      </button>
      {#if showEarlier}
        <ul>
          {#each earlier as line}
            <li>{line}</li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}

  <div class="warnings">
    {#if read.warnings.length === 0}
      <span class="muted">{texts.plan.warningsNone}</span>
    {:else}
      <button class="link" onclick={() => (showWarnings = !showWarnings)}>
        {texts.plan.warnings(read.warnings.length)}
      </button>
      {#if showWarnings}
        {#each warningGroups as group (group.file)}
          <p class="warning-file">{group.file ?? texts.plan.otherWarnings}</p>
          <ul>
            {#each group.lines as line}
              <li>{line}</li>
            {/each}
          </ul>
        {/each}
      {/if}
    {/if}
  </div>

  {#if error}
    <p class="error">{error}</p>
  {/if}

  {#if view.no_groups}
    <p class="no-groups">{texts.noGroups}</p>
  {/if}

  <div class="label-order">
    <div class="order-line">
      <span class="label-head">{texts.labelOrder.head}</span>
      <span class="order-words">{describe(view.label_order)}</span>
      <button onclick={() => (changingOrder = !changingOrder)}
        >{changingOrder ? texts.labelOrder.done : texts.labelOrder.change}</button
      >
    </div>
    {#if changingOrder}
      <div class="order-editor">
        <LabelOrderEditor
          keys={view.label_order}
          onChange={(order) => apply([{ kind: "set_batch_order", order }])}
        />
        <span class="hint">{texts.labelOrder.hint}</span>
      </div>
    {/if}
  </div>

  <table>
    <thead>
      <tr>
        <th class="c-use">{texts.plan.use}</th>
        <th class="c-group">{texts.plan.group}</th>
        <th class="c-orders">{texts.plan.orders}</th>
        <th class="c-runs">{texts.plan.runs}</th>
        <th class="c-file">{texts.plan.fileName}</th>
        <th class="c-tools"></th>
      </tr>
    </thead>
    <tbody>
      {#each view.rows as row (rowKey(row))}
        <PlanRow
          {row}
          batchOrder={view.label_order}
          open={expanded.includes(rowKey(row))}
          onToggleUse={(checked) => toggleUse(row, checked)}
          onMove={(up) => move(row, up)}
          onRename={(name) => rename(row, name)}
          onOrder={(order) => setOrder(row, order)}
          onToggleOpen={() => toggleExpanded(rowKey(row))}
        />
      {/each}
    </tbody>
  </table>

  <div class="add-bar">
    <button onclick={toggleAdd}>{texts.plan.addGroup}</button>
    <button onclick={onEditRule}>{texts.plan.editRule}</button>
  </div>

  {#if showAdd}
    <AddGroupForm onAdd={addGroup} onClose={() => (showAdd = false)} />
  {/if}

  <SaveProgress
    {saving}
    progress={saveProgress}
    {findings}
    onSaveAnyway={() => save(true)}
    onCancel={() => (findings = null)}
  />

  <div class="foot">
    <span class="grow"></span>
    {#if buttons.discard}
      <button onclick={onCancel}>{buttons.discard}</button>
    {/if}
    <button
      class="primary"
      disabled={view.has_duplicate_names || saving}
      onclick={() => save()}>{texts.plan.save}</button
    >
  </div>

  {#if saveError}
    <p class="error">{saveError}</p>
  {/if}
</main>

<style>
  main {
    padding: 1rem 1.5rem;
  }

  .bar {
    display: flex;
    align-items: center;
    margin-bottom: 0.25rem;
  }

  h2 {
    margin: 0;
    font-size: 1.15rem;
    font-weight: 700;
  }

  .grow {
    flex: 1;
  }

  .warnings {
    margin-bottom: 0.75rem;
    font-size: 0.95rem;
  }

  .warnings ul {
    margin: 0.2rem 0 0;
    padding-left: 1.2rem;
  }

  /* The name of the file the warnings under it are about. */
  .warning-file {
    margin: 0.5rem 0 0;
    font-family: var(--font-mono);
    font-size: 0.85rem;
    font-weight: 600;
  }

  .rule {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    margin: 0 0.5rem;
  }

  /*: the plan is the one catch-all entry, so every order goes into one PDF set. */
  /* The batch's label order over the table, in words with *Change*; its head as the table's column
     heads. The editor opens under it. */
  .label-order {
    margin-bottom: 0.75rem;
  }

  .order-line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem 0.75rem;
  }

  .order-words {
    color: var(--text);
  }

  .order-editor {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
    margin-top: 0.6rem;
    padding: 0.7rem 0.8rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
  }

  .label-head {
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .order-editor .hint {
    color: var(--text-faint);
    font-size: 0.88rem;
  }

  .no-groups {
    margin: 0 0 0.75rem;
    color: var(--text-muted);
    font-weight: 600;
  }

  .link {
    padding: 0;
    border: none;
    background: none;
    color: var(--link);
    cursor: pointer;
  }

  /* The groups as one card: a head row, then a ruled row per group. */
  table {
    width: 100%;
    margin-bottom: 0.9rem;
    border: 1px solid var(--border);
    border-collapse: separate;
    border-spacing: 0;
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  table :global(tbody tr:last-child td) {
    border-bottom: none;
  }

  th {
    padding: 0.4rem 0.4rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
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
    width: 4.5rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  th.c-tools {
    width: 7rem;
  }

  .add-bar {
    display: flex;
    gap: 0.75rem;
    margin-bottom: 0.75rem;
  }

  .sub {
    margin-left: 0.75rem;
    color: var(--text-muted);
    font-size: 0.9rem;
    font-weight: 400;
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding-top: 0.5rem;
    border-top: 1px solid var(--border);
  }
</style>
