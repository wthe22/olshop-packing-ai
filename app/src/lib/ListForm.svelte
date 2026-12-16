<script lang="ts">
  // A list of the Parse rules page (parse-rules.md), edited in place in its tab: its rows, and the foot
  // band with *Unsaved changes*, **Reset** and **Save**. The Order ID and the ship-by date are rules
  // tried in order (`RuleRows`), the packing list a box each heading. Empty rows are left out; sending
  // is the caller's, and an error it gives back is shown over the foot. Read-only, every box and button
  // is off. The caller draws it anew after **Save** and **Reset**, which puts it back as the file has it.
  import { untrack } from "svelte";
  import type { IdRule, ListEdit, ListKind, ShipByRule } from "./api/parseRules";
  import { fits } from "./courierForm";
  import { access } from "./readOnly.svelte";
  import { idRows, idRules, shipByRows, shipByRules } from "./ruleRows";
  import { texts } from "../texts";
  import ListBoxes from "./ListBoxes.svelte";
  import RuleRows from "./RuleRows.svelte";

  let {
    kind,
    words: shownWords = [],
    orderIds = [],
    shipBy = [],
    dirty = $bindable(false),
    onSubmit,
    onReset,
  }: {
    kind: ListKind;
    // The list as written now: the one of `kind` is used.
    words?: string[];
    orderIds?: IdRule[];
    shipBy?: ShipByRule[];
    // Whether the rows differ from the list as written.
    dirty?: boolean;
    // The error to show, or null when it was written.
    onSubmit: (edit: ListEdit) => Promise<string | null>;
    onReset: () => void;
  } = $props();

  const t = texts.parseRules;
  let words = $state(untrack(() => [...shownWords]));
  let rows = $state(untrack(() => (kind === "ship_by" ? shipByRows(shipBy) : idRows(orderIds))));
  let error = $state<string | null>(null);
  let busy = $state(false);

  function edit(): ListEdit {
    if (kind === "order_id") return { kind, entries: idRules(rows) };
    if (kind === "ship_by") return { kind, entries: shipByRules(rows) };
    return { kind, entries: [...words] };
  }
  const opened = JSON.stringify(untrack(edit));
  $effect(() => {
    dirty = JSON.stringify(edit()) !== opened;
  });

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const ready = $derived(!busy && dirty && (kind !== "order_id" || rows.every((row) => !notRegex(row.value))));

  async function send() {
    if (!ready) return;
    busy = true;
    error = await onSubmit(edit());
    busy = false;
  }
</script>

<form
  class="form-card"
  onsubmit={(event) => {
    event.preventDefault();
    send();
  }}
>
  <fieldset class="fields" disabled={access.readOnly}>
    {#if kind === "packing_list"}
      <ListBoxes bind:entries={words} label={t.lists[kind].title} />
    {:else}
      <RuleRows
        bind:rows
        caption={t.readAfter}
        value={kind === "ship_by" ? t.format : t.pattern}
        regex={kind === "order_id"}
      />
    {/if}
  </fieldset>
  {#if error}<p class="refused">{error}</p>{/if}
  <div class="foot">
    <span class="grow"></span>
    {#if dirty}<span class="unsaved">{t.unsaved}</span>{/if}
    <button type="button" disabled={!dirty || access.readOnly} onclick={onReset}>{texts.parseRules.reset}</button>
    <button
      class="primary"
      type="submit"
      disabled={!ready || access.readOnly}
      title={dirty ? undefined : texts.parseRules.nothingChanged}>{texts.couriers.save}</button
    >
  </div>
</form>

<style>
  /* The boxes as the form's own: no frame of their own. */
  fieldset {
    min-width: 0;
    margin: 0;
    border: none;
  }
</style>
