<script lang="ts">
  // A list of the Parse rules page (parse-rules.md), edited in place in its tab: its rows, and the foot
  // band with *Unsaved changes*, **Reset** and **Save**. The Order ID and the ship-by date are rules
  // tried in order (`RuleRows`), the packing list a box each heading, the separators of item names a box each, the images that are not couriers
  // their hashes (`LogoRows`, opened from the label profiles' list). Empty rows are left out; sending
  // is the caller's, and an error it gives back is shown over the foot. Read-only, every box and button
  // is off. The caller draws it anew after **Save** and **Reset**, which puts it back as the file has it.
  import { untrack } from "svelte";
  import type { IdRule, ItemNamesEdit, ListEdit, ListKind, Logo, LogoTarget, ShipByRule } from "./api/parseRules";
  import type { LogoAnswer } from "./api/batch";
  import { fits } from "./courierForm";
  import { access } from "./readOnly.svelte";
  import { idRows, idRules, isHash, logoEntries, shipByRows, shipByRules } from "./ruleRows";
  import { texts } from "../texts";
  import ListBoxes from "./ListBoxes.svelte";
  import LogoRows from "./LogoRows.svelte";
  import RuleRows from "./RuleRows.svelte";

  let {
    kind,
    words: shownWords = [],
    orderIds = [],
    shipBy = [],
    logos: shownLogos = [],
    dirty = $bindable(false),
    onSubmit,
    onReset,
    onLeave,
    targets = [],
    onMove = null,
  }: {
    kind: ListKind | "item_names";
    // The list as written now: the one of `kind` is used.
    words?: string[];
    orderIds?: IdRule[];
    shipBy?: ShipByRule[];
    logos?: Logo[];
    // Whether the rows differ from the list as written.
    dirty?: boolean;
    // The error to show, or null when it was written.
    onSubmit: (edit: ListEdit | ItemNamesEdit) => Promise<string | null>;
    onReset: () => void;
    // Esc: the form left, where it opens beside a list.
    onLeave?: () => void;
    // **Move to** beside each logo: where it can go, and the move; none: no **Move to**.
    targets?: LogoTarget[];
    onMove?: ((hash: string, to: LogoAnswer) => void) | null;
  } = $props();

  const t = texts.parseRules;
  let words = $state(untrack(() => [...shownWords]));
  let rows = $state(untrack(() => (kind === "ship_by" ? shipByRows(shipBy) : idRows(orderIds))));
  let logos = $state(untrack(() => shownLogos.map((logo) => ({ ...logo }))));
  let error = $state<string | null>(null);
  let busy = $state(false);

  function edit(): ListEdit | ItemNamesEdit {
    if (kind === "order_id") return { kind, entries: idRules(rows) };
    if (kind === "ship_by") return { kind, entries: shipByRules(rows) };
    if (kind === "not_courier") return { kind, entries: logoEntries(logos) };
    if (kind === "item_names") return { kind, entries: words.filter((word) => word !== "") };
    return { kind, entries: [...words] };
  }
  const opened = JSON.stringify(untrack(edit));
  $effect(() => {
    dirty = JSON.stringify(edit()) !== opened;
  });

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const fine = (): boolean => {
    if (kind === "order_id") return rows.every((row) => !notRegex(row.value));
    if (kind === "not_courier") return logos.every((logo) => logo.hash.trim() === "" || isHash(logo.hash));
    return true;
  };
  const ready = $derived(!busy && dirty && fine());

  // Esc leaves the form only, before the page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape" || !onLeave) return;
    event.preventDefault();
    event.stopPropagation();
    onLeave();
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
  class="form-card"
  onsubmit={(event) => {
    event.preventDefault();
    send();
  }}
>
  <fieldset class="fields" disabled={access.readOnly}>
    {#if kind === "item_names"}
      <span class="strong">{t.separators}</span>
      {#if words.length === 0}<span class="note">{t.noSeparators}</span>{/if}
    {/if}
    {#if kind === "packing_list" || kind === "item_names"}
      <ListBoxes bind:entries={words} label={t.lists[kind].title} quoted={kind === "item_names"} />
    {:else if kind === "not_courier"}
      <span class="note">{t.lists[kind].hint}</span>
      <LogoRows bind:rows={logos} {targets} {onMove} />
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
      title={!dirty ? t.nothingChanged : !ready && !busy ? t.notReady : undefined}>{texts.couriers.save}</button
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

  .strong {
    font-weight: 600;
  }

  .note {
    color: var(--text-muted);
    font-size: 0.88rem;
  }
</style>
