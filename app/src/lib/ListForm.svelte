<script lang="ts">
  // A list form of the Parse rules page (parse-rules.md): the list's line, its rows, and **Save** and
  // **Cancel**. The Order ID and the ship-by date are rules tried in order (`RuleRows`), the packing
  // list a box each heading. Empty rows are left out; sending is the caller's, and an error it gives
  // back is shown and the form stays.
  import { onMount, untrack } from "svelte";
  import type { IdRule, ListEdit, ListKind, ShipByRule } from "./api/parseRules";
  import { fits } from "./courierForm";
  import { idRows, idRules, shipByRows, shipByRules } from "./ruleRows";
  import { texts } from "../texts";
  import ListBoxes from "./ListBoxes.svelte";
  import RuleRows from "./RuleRows.svelte";

  let {
    kind,
    words: shownWords = [],
    orderIds = [],
    shipBy = [],
    onSubmit,
    onCancel,
  }: {
    kind: ListKind;
    // The list as written now: the one of `kind` is used.
    words?: string[];
    orderIds?: IdRule[];
    shipBy?: ShipByRule[];
    // The error to show, or null when it was written.
    onSubmit: (edit: ListEdit) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const t = texts.parseRules;
  let words = $state(untrack(() => [...shownWords]));
  let rows = $state(untrack(() => (kind === "ship_by" ? shipByRows(shipBy) : idRows(orderIds))));
  let error = $state<string | null>(null);
  let busy = $state(false);
  let form: HTMLFormElement | undefined = $state();

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const ready = $derived(!busy && (kind !== "order_id" || rows.every((row) => !notRegex(row.value))));

  onMount(() => form?.querySelector("input")?.focus());

  // Esc leaves the form only, before the page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }

  function edit(): ListEdit {
    if (kind === "order_id") return { kind, entries: idRules(rows) };
    if (kind === "ship_by") return { kind, entries: shipByRules(rows) };
    return { kind, entries: words };
  }

  async function send() {
    if (!ready) return;
    busy = true;
    error = await onSubmit(edit());
    busy = false;
  }
</script>

<svelte:window onkeydowncapture={onKey} />

<form
  bind:this={form}
  onsubmit={(event) => {
    event.preventDefault();
    send();
  }}
>
  <p class="hint">{t.lists[kind].hint}</p>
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
  {#if error}<p class="refused">{error}</p>{/if}
  <div class="buttons">
    <button class="primary" type="submit" disabled={!ready}>{texts.couriers.save}</button>
    <button type="button" onclick={onCancel}>{texts.couriers.cancel}</button>
  </div>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .hint {
    margin: 0 0 0.25rem;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .refused {
    margin: 0.4rem 0 0;
    color: var(--danger);
    font-size: 0.88rem;
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
</style>
