<script lang="ts">
  // Beside a label profile's form (parse-rules.md): every courier with its profiles indented under it,
  // the one open marked and kept in view. Pressing another opens it in the form's place; the page asks
  // first while the form has unsaved changes. A new profile shows as *New profile* under its courier.
  // It stays in view while the page scrolls, no taller than the page's room, scrolling on its own.
  import { courierProfiles, type ParseRules } from "./api/parseRules";
  import { texts } from "../texts";

  let {
    rules,
    courier,
    name,
    onPick,
  }: {
    rules: ParseRules;
    // The profile open: its courier's code, and its name, null for a new one.
    courier: string;
    name: string | null;
    onPick: (courier: string, name: string) => void;
  } = $props();

  const t = texts.parseRules;
  const of = (code: string) => courierProfiles(rules, code);

  let box: HTMLElement | undefined = $state();
  // The page's room: the height of the box the page scrolls in, inside its padding.
  let room = $state<number | null>(null);

  function measure() {
    let page = box?.parentElement ?? null;
    while (page !== null && !["auto", "scroll"].includes(getComputedStyle(page).overflowY)) {
      page = page.parentElement;
    }
    if (page === null) return;
    const style = getComputedStyle(page);
    const inside = page.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
    room = inside > 0 ? inside : null;
  }

  $effect(() => {
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  });

  // The profile open in the middle of the list when it is out of view; the page does not move.
  $effect(() => {
    void [courier, name, room];
    const line = box?.querySelector<HTMLElement>(".chosen");
    if (!box || !line) return;
    const out = line.offsetTop < box.scrollTop || line.offsetTop + line.offsetHeight > box.scrollTop + box.clientHeight;
    if (out) box.scrollTop = line.offsetTop - (box.clientHeight - line.offsetHeight) / 2;
  });
</script>

<nav class="tree" bind:this={box} aria-label={t.profiles} style:max-height={room === null ? null : `${room}px`}>
  {#each rules.couriers as one (one.code)}
    {@const list = of(one.code)}
    <div class="courier">{one.name}</div>
    {#each list as profile (profile.name)}
      <button
        class:chosen={profile.courier_code === courier && profile.name === name}
        class:off={!profile.enabled}
        aria-current={profile.courier_code === courier && profile.name === name ? "true" : undefined}
        onclick={() => onPick(profile.courier_code, profile.name)}
        ><span class="label">{profile.name}</span>{#if !profile.enabled}{" "}<span class="off-tag">{t.disabled}</span
          >{/if}</button
      >
    {/each}
    {#if name === null && one.code === courier}
      <span class="new chosen">{t.newProfile}</span>
    {:else if list.length === 0}
      <span class="none">{t.noProfile}</span>
    {/if}
  {/each}
</nav>

<style>
  /* A card of its own beside the form, kept at the top of the page's scroll box. */
  .tree {
    position: sticky;
    top: 0;
    display: flex;
    flex-direction: column;
    overflow: auto;
    padding: 0.3rem 0 0.5rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* Each line keeps its height: a long list scrolls, never squeezes. */
  .tree > * {
    flex: none;
  }

  .courier {
    padding: 0.45rem 1rem 0.1rem;
    font-weight: 600;
  }

  button,
  .new,
  .none {
    padding: 0.2rem 1rem 0.2rem 2.5rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* A long name ends in … so *Disabled* stays whole. */
  button {
    display: flex;
    align-items: baseline;
    border: none;
    border-radius: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--surface-hover);
  }

  .off {
    color: var(--text-faint);
  }

  .label {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Whole beside the name; the space before it makes the button read *Old Disabled*. */
  .off-tag {
    flex: none;
  }

  /* The profile open, marked by a bar at its left. */
  .chosen,
  .chosen:hover {
    background: var(--accent-soft);
    box-shadow: inset 3px 0 0 var(--accent);
    font-weight: 600;
  }

  .new {
    font-style: italic;
  }

  .none {
    color: var(--text-faint);
  }
</style>
