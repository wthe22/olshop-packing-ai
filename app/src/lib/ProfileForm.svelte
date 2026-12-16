<script lang="ts">
  // A label profile's form on the Parse rules page (parse-rules.md): its name, its courier, its
  // tracking IDs (`RuleRows`), its keywords, its logos by their descriptions with × to forget one,
  // and On or Off. **Delete** at the left for a profile that is written. Sending is the caller's; an
  // error it gives back is shown and the form stays.
  import { onMount, untrack, type Snippet } from "svelte";
  import type { Courier } from "./api/couriers";
  import type { Profile } from "./api/parseRules";
  import { fits } from "./courierForm";
  import { idRows, idRules } from "./ruleRows";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import ListBoxes from "./ListBoxes.svelte";
  import RuleRows from "./RuleRows.svelte";

  let {
    profile,
    couriers,
    left,
    onSubmit,
    onCancel,
  }: {
    // The profile as written now; a new one comes empty.
    profile: Profile;
    couriers: Courier[];
    // At the left of the buttons (**Delete**).
    left?: Snippet;
    // The error to show, or null when it was written.
    onSubmit: (edit: Profile) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const t = texts.parseRules;
  const words = texts.profiles;
  let name = $state(untrack(() => profile.name));
  let courier = $state(untrack(() => profile.courier_code || (couriers[0]?.code ?? "")));
  let rows = $state(untrack(() => idRows(profile.tracking_ids)));
  let keywords = $state(untrack(() => [...profile.keywords]));
  let logos = $state(untrack(() => profile.logos.map((logo) => ({ ...logo }))));
  let enabled = $state(untrack(() => profile.enabled));
  let error = $state<string | null>(null);
  let busy = $state(false);
  let nameInput: HTMLInputElement | undefined = $state();

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const ready = $derived(!busy && name.trim() !== "" && courier !== "" && rows.every((row) => !notRegex(row.value)));

  onMount(() => nameInput?.focus());

  // Esc leaves the form only, before the page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }

  async function send() {
    if (!ready) return;
    busy = true;
    error = await onSubmit({
      name: name.trim(),
      courier_code: courier,
      enabled,
      logos: logos.map((logo) => ({ hash: logo.hash, description: logo.description.trim() })),
      tracking_ids: idRules(rows),
      keywords: keywords.map((word) => word.trim()).filter((word) => word !== ""),
    });
    busy = false;
  }
</script>

<svelte:window onkeydowncapture={onKey} />

<form
  onsubmit={(event) => {
    event.preventDefault();
    send();
  }}
>
  <label>
    <span>{words.name}</span>
    <input bind:this={nameInput} bind:value={name} maxlength="40" />
  </label>
  <label>
    <span>{words.courier}</span>
    <select bind:value={courier}>
      {#each couriers as one (one.code)}<option value={one.code}>{one.name}</option>{/each}
    </select>
  </label>
  <div class="field">
    <span>{words.use}</span>
    <div class="segmented" role="radiogroup" aria-label={words.use}>
      {#each [true, false] as on (on)}
        <button
          type="button"
          role="radio"
          aria-checked={enabled === on}
          class:chosen={enabled === on}
          onclick={() => (enabled = on)}>{on ? words.on : words.off}</button
        >
      {/each}
    </div>
  </div>
  <span class="hint">{words.useHint}</span>

  <span class="part">{words.trackingIds}</span>
  <span class="note">{words.trackingIdsHint}</span>
  <RuleRows bind:rows caption={t.readAfter} value={t.pattern} regex />

  <span class="part">{words.keywords}</span>
  <span class="note">{words.keywordsHint}</span>
  <ListBoxes bind:entries={keywords} label={words.keywords} />

  {#if logos.length > 0}
    <span class="part">{words.logos}</span>
    <span class="note">{words.logosHint}</span>
    <div class="logos">
      {#each logos as logo, at (logo.hash)}
        <input bind:value={logo.description} placeholder={words.logo(at + 1)} aria-label={words.logo(at + 1)} />
        <button
          type="button"
          class="icon"
          title={words.forget}
          aria-label={words.forget}
          onclick={() => logos.splice(at, 1)}><Icon name="close" size={16} /></button
        >
      {/each}
    </div>
  {/if}

  {#if error}<p class="refused">{error}</p>{/if}
  <div class="buttons">
    {#if left}{@render left()}<span class="grow"></span>{/if}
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

  label,
  .field {
    display: grid;
    grid-template-columns: 7rem 1fr;
    align-items: center;
    gap: 0.75rem;
  }

  .field > .segmented {
    justify-self: start;
  }

  input,
  select {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }

  .hint {
    margin-left: 7.75rem;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .part {
    margin-top: 0.6rem;
    font-weight: 600;
  }

  .note {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .logos {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: center;
    gap: 0.35rem 0.5rem;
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

  .grow {
    flex: 1;
  }
</style>
