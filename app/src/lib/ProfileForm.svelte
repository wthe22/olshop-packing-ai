<script lang="ts">
  // A label profile's form on the Parse rules page (parse-rules.md), in place of the profiles' table:
  // on top, apart from the rest, whether it is read (Enabled or Disabled); then its name, its courier,
  // its tracking IDs (`RuleRows`), its keywords and its logos by their hash (`LogoRows`). The foot band: **Delete** at the left for a profile that is written, *Unsaved changes*,
  // **Reset** (the boxes back as written) and **Save**; the form stays after either, and Esc leaves it
  // (**View** on the page). Sending is the caller's; an error it gives back is shown.
  import { onMount, untrack, type Snippet } from "svelte";
  import type { Courier } from "./api/couriers";
  import type { LogoTarget, Profile } from "./api/parseRules";
  import type { LogoAnswer } from "./api/batch";
  import { fits } from "./courierForm";
  import { idRows, idRules, isHash, logoEntries } from "./ruleRows";
  import { texts } from "../texts";
  import ListBoxes from "./ListBoxes.svelte";
  import LogoRows from "./LogoRows.svelte";
  import RuleRows from "./RuleRows.svelte";
  import Switch from "./Switch.svelte";

  let {
    profile,
    fresh = false,
    couriers,
    left,
    dirty = $bindable(false),
    onSubmit,
    onLeave,
    targets = [],
    onMove = null,
  }: {
    // The profile as written now; a new one comes empty.
    profile: Profile;
    // A new one, not written yet: saved as it opens too.
    fresh?: boolean;
    couriers: Courier[];
    // At the left of the buttons (**Delete**).
    left?: Snippet;
    // Whether the form differs from the profile as written.
    dirty?: boolean;
    // The error to show, or null when it was written.
    onSubmit: (edit: Profile) => Promise<string | null>;
    // Esc: the form left.
    onLeave: () => void;
    // **Move to** beside each logo: where it can go, and the move; none: no **Move to**.
    targets?: LogoTarget[];
    onMove?: ((hash: string, to: LogoAnswer) => void) | null;
  } = $props();

  const t = texts.parseRules;
  const words = texts.profiles;
  // The boxes as the profile is written.
  const written = () => ({
    name: profile.name,
    courier: profile.courier_code || (couriers[0]?.code ?? ""),
    rows: idRows(profile.tracking_ids),
    keywords: [...profile.keywords],
    logos: profile.logos.map((logo) => ({ ...logo })),
    enabled: profile.enabled,
  });
  const first = untrack(written);
  let name = $state(first.name);
  let courier = $state(first.courier);
  let rows = $state(first.rows);
  let keywords = $state(first.keywords);
  let logos = $state(first.logos);
  let enabled = $state(first.enabled);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let nameInput: HTMLInputElement | undefined = $state();

  // The profile as the form would send it.
  const edit = (): Profile => ({
    name: name.trim(),
    courier_code: courier,
    enabled,
    logos: logoEntries(logos),
    tracking_ids: idRules(rows),
    keywords: keywords.map((word) => word.trim()).filter((word) => word !== ""),
  });
  const opened = JSON.stringify(untrack(edit));
  $effect(() => {
    dirty = JSON.stringify(edit()) !== opened;
  });

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const ready = $derived(
    !busy &&
      (dirty || fresh) &&
      name.trim() !== "" &&
      courier !== "" &&
      rows.every((row) => !notRegex(row.value)) &&
      logos.every((logo) => logo.hash.trim() === "" || isHash(logo.hash)),
  );

  onMount(() => nameInput?.focus());

  // Esc leaves the form only, before the page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onLeave();
  }

  // **Reset**: every box back as the profile is written.
  function reset() {
    const again = written();
    ({ name, courier, rows, keywords, logos, enabled } = again);
    error = null;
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
  <div class="head">
    <Switch on={enabled} label={words.enabled} onToggle={() => (enabled = !enabled)} />
    <span class="state">
      <strong>{enabled ? words.enabled : words.disabled}</strong>
      {enabled ? words.enabledHint : words.disabledHint}
    </span>
  </div>

  <div class="fields">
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

    <span class="part">{words.trackingIds}</span>
    <span class="note">{words.trackingIdsHint}</span>
    <RuleRows bind:rows caption={t.readAfter} value={t.pattern} regex />

    <span class="part">{words.keywords}</span>
    <span class="note">{words.keywordsHint}</span>
    <ListBoxes bind:entries={keywords} label={words.keywords} />

    <span class="part">{words.logos}</span>
    <span class="note">{words.logosHint}</span>
    <LogoRows bind:rows={logos} {targets} {onMove} />
  </div>

  {#if error}<p class="refused">{error}</p>{/if}
  <div class="foot">
    {#if left}{@render left()}{/if}
    <span class="grow"></span>
    {#if dirty}<span class="unsaved">{t.unsaved}</span>{/if}
    <button type="button" disabled={!dirty || busy} onclick={reset}>{t.reset}</button>
    <button
      class="primary"
      type="submit"
      disabled={!ready}
      title={!dirty && !fresh ? t.nothingChanged : !ready && !busy ? t.notReady : undefined}
      >{texts.couriers.save}</button
    >
  </div>
</form>

<style>
  /* A box as long as a name can be (40 letters), not the width of a big screen. */
  label {
    display: grid;
    grid-template-columns: 7rem minmax(0, 28rem);
    align-items: center;
    gap: 0.75rem;
  }

  input,
  select {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }

  .state {
    color: var(--text-muted);
  }

  .state strong {
    margin-right: 0.3rem;
    color: var(--text);
  }

  .part {
    margin-top: 0.6rem;
    font-weight: 600;
  }

  .note {
    color: var(--text-muted);
    font-size: 0.88rem;
  }
</style>
