<script lang="ts">
  // One label group of the rule, as a row of the rule's card: its code and name, its filter built
  // in the boxes editor or typed as text, the count it takes in the open batch, its label order or
  // the rule's, and the buttons to move and delete it; the last group can instead take the rest.
  // Every change of the filter recounts through `onChange`; the entry itself is the entry the
  // screen holds.
  import { texts } from "../texts";
  import BoxesEditor from "./BoxesEditor.svelte";
  import Icon from "./Icon.svelte";
  import FoldButton from "./FoldButton.svelte";
  import LabelOrderEditor from "./LabelOrderEditor.svelte";
  import { describe } from "./labelOrder";
  import type { SortKey } from "./api/rules";
  import type { Courier } from "./api/couriers";
  import { boxesToFilter, textToTree, type GroupEntry, type MoveOff } from "./groupEntry";
  import { newTree } from "./conditions";

  let {
    entry,
    draftBatch,
    couriers,
    accounts,
    ruleOrder,
    upOff,
    downOff,
    last,
    onChange,
    onMove,
    onRemove,
  }: {
    entry: GroupEntry;
    // The batch being prepared, for its count; `null` when no draft is open.
    draftBatch: number | null;
    // The Courier box's list.
    couriers: Courier[];
    accounts: string[];
    // The rule's label order: said while the group has none of its own, and where its own starts.
    ruleOrder: SortKey[];
    // Why it cannot move that way, if it cannot.
    upOff: MoveOff;
    downOff: MoveOff;
    // The last entry of the list: the one that can take the rest.
    last: boolean;
    // A change landed: recount and re-check every entry (the screen does that).
    onChange: () => void;
    onMove: (delta: number) => void;
    onRemove: () => void;
  } = $props();

  // The filter language's examples, under a typed filter.
  let showHelp = $state(false);
  const boxesOff = $derived(entry.mode === "text" && entry.error !== "");

  async function onBoxes() {
    if (await boxesToFilter(entry)) await onChange();
  }

  function onText() {
    entry.filter = entry.text;
    entry.boxesError = "";
    onChange();
  }

  async function toText() {
    if (entry.mode === "text") return;
    entry.text = entry.filter ?? "";
    entry.mode = "text";
    entry.boxesError = "";
    await onChange();
  }

  async function toBoxes() {
    if (entry.mode === "boxes") return;
    if (await textToTree(entry)) await onChange();
  }

  function setOwnOrder(checked: boolean) {
    entry.labelOrder = checked ? ruleOrder.map((key) => ({ ...key })) : null;
  }

  async function setRest(checked: boolean) {
    if (checked) {
      entry.filter = null;
      entry.boxesError = "";
      entry.error = "";
      onChange();
    } else {
      entry.filter = "";
      entry.text = "";
      entry.tree = newTree();
      entry.mode = "boxes";
      entry.boxesError = "";
      await onBoxes();
    }
  }
</script>

<div class="group">
  <div class="head">
    <input
      class="code"
      aria-label={texts.sortRules.code}
      bind:value={entry.code}
      oninput={onChange}
    />
    <input
      class="name"
      aria-label={texts.sortRules.name}
      bind:value={entry.name}
      oninput={onChange}
    />
    <span class="mode-slot">
      {#if entry.filter !== null}
        <div class="mode" role="group">
          <button
            class:chosen={entry.mode === "boxes"}
            title={boxesOff ? texts.sortRules.fixMistake : undefined}
            disabled={boxesOff}
            onclick={toBoxes}>{texts.sortRules.boxes}</button
          >
          <button class:chosen={entry.mode === "text"} onclick={toText}
            >{texts.sortRules.textMode}</button
          >
        </div>
      {/if}
    </span>
    <span class="tools">
      <button
        class="icon"
        title={upOff === "rest" ? texts.sortRules.restStaysLast : texts.sortRules.moveUp}
        aria-label={texts.sortRules.moveUp}
        disabled={upOff !== null}
        onclick={() => onMove(-1)}><Icon name="up" size={16} /></button
      >
      <button
        class="icon"
        title={downOff === "rest" ? texts.sortRules.restStaysLast : texts.sortRules.moveDown}
        aria-label={texts.sortRules.moveDown}
        disabled={downOff !== null}
        onclick={() => onMove(1)}><Icon name="down" size={16} /></button
      >
      <button
        class="icon"
        title={texts.sortRules.delete}
        aria-label={texts.sortRules.delete}
        onclick={onRemove}><Icon name="trash" size={16} /></button
      >
    </span>
    <span class="grow"></span>
    <span class="count">
      {#if !entry.error && draftBatch !== null && entry.count !== null}
        {entry.count}
      {/if}
    </span>
  </div>

  <div class="body">
    {#if entry.filter !== null && entry.mode === "boxes"}
      <BoxesEditor tree={entry.tree} {couriers} {accounts} itemBoxes onEdit={onBoxes} />
    {:else if entry.filter !== null}
      <textarea class="filter-text" rows="3" bind:value={entry.text} oninput={onText}></textarea>
      <FoldButton label={texts.sortRules.helpExamples} open={showHelp} onToggle={() => (showHelp = !showHelp)} />
      {#if showHelp}
        <ul class="help">
          {#each texts.sortRules.examples as example (example)}
            <li><code>{example}</code></li>
          {/each}
        </ul>
      {/if}
    {/if}

    {#if entry.error}
      <p class="error">{entry.error}</p>
    {/if}

    {#if last}
      <label class="rest">
        <input
          type="checkbox"
          checked={entry.filter === null}
          onchange={(event) => setRest(event.currentTarget.checked)}
        />
        {texts.sortRules.takesRest}
      </label>
    {/if}

    <div class="labels">
      <label class="own">
        <input
          type="checkbox"
          checked={entry.labelOrder !== null}
          onchange={(event) => setOwnOrder(event.currentTarget.checked)}
        />
        {texts.labelOrder.ownOrder}
      </label>
      {#if entry.labelOrder !== null}
        <div class="own-order">
          <LabelOrderEditor keys={entry.labelOrder} onChange={(keys) => (entry.labelOrder = keys)} />
        </div>
      {:else}
        <span class="as-rule">{texts.labelOrder.asRule(describe(ruleOrder))}</span>
      {/if}
    </div>
  </div>
</div>

<style>
  /* A row of the rule's card, under a thin rule. */
  .group {
    padding: 0.7rem 1rem 0.8rem;
    border-top: 1px solid var(--border-soft);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  /* The code as the group chips of the Plan and Day screens draw it, wide enough for three capitals. */
  .code {
    width: 3.75rem;
    flex: none;
    border-color: transparent;
    background: var(--chip);
    color: var(--chip-text);
    font-weight: 700;
    text-align: center;
  }

  /* Room for a long name (40 letters), so the buttons after it stay by it, in one column. */
  .name {
    width: 23rem;
    min-width: 6rem;
    flex: 0 1 23rem;
    font-weight: 600;
  }

  .grow {
    flex: 1;
  }

  /* Boxes or Text in a place of one width, there or not, so the buttons after it stand in one column
     from group to group. */
  .mode-slot {
    flex: none;
    width: 7.5rem;
  }

  /* Boxes or Text, side by side; the one shown is raised. */
  .mode {
    display: inline-flex;
    flex: none;
    gap: 2px;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
  }

  .mode button {
    padding: 0.1rem 0.6rem;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .mode button:hover:not(.chosen) {
    border-color: transparent;
    background: var(--surface-hover);
    color: var(--text);
  }

  .mode button.chosen,
  .mode button.chosen:hover {
    border-color: var(--border);
    background: var(--surface);
    color: var(--text);
    font-weight: 600;
    box-shadow: var(--shadow);
  }

  /* As wide as the card head's *In batch n* (the screen sets both widths), so the numbers stand
     in one column under it. */
  .count {
    flex: none;
    width: var(--count-width);
    text-align: right;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  /* Right after Boxes or Text, as the label order's rows have theirs: by what they move. */
  .tools {
    display: inline-flex;
    flex: none;
    gap: 0.1rem;
  }

  /* Under the name, so the code stands alone at the left edge. */
  .body {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.4rem;
    margin: 0.5rem 0 0 4.25rem;
  }

  /* No wider than a line can be read in one glance; a mistake no wider than the boxes it is in. */
  .body > :global(.boxes),
  .filter-text,
  .filter-text ~ .error {
    align-self: stretch;
    max-width: 58rem;
  }

  .error {
    align-self: stretch;
    max-width: 46rem;
  }

  /* As tall as its text: a long filter shows whole. */
  .filter-text {
    field-sizing: content;
    min-height: 4.5rem;
    font-family: var(--font-mono);
  }

  .error {
    margin: 0;
  }

  .rest {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--text-muted);
  }

  .help {
    margin: 0;
    padding: 0.5rem 0.75rem 0.5rem 1.8rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface-2);
  }

  .help code {
    font-family: var(--font-mono);
  }

  /* The label order under the filter: the tick, then the order or the rule's in words. */
  .labels {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.4rem 0.75rem;
    margin-top: 0.5rem;
  }

  /* As the tick that takes the rest. */
  .own {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--text-muted);
  }

  .as-rule {
    color: var(--text-faint);
    font-size: 0.88rem;
  }

  /* The group's own order on the lines under its tick. */
  .own-order {
    flex-basis: 100%;
    padding-left: 1.5rem;
  }
</style>
