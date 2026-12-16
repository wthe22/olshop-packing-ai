<script lang="ts">
  // A list form of the Parse rules page (parse-rules.md): the list's line, a box each entry (a
  // caption and a form each for the Order ID after a caption), and **Save** and **Cancel**. Empty
  // boxes are left out; sending is the caller's, and an error it gives back is shown and the form
  // stays.
  import { onMount, untrack } from "svelte";
  import type { Captioned, ListEdit, ListKind } from "./api/parseRules";
  import { fits } from "./courierForm";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import ListBoxes from "./ListBoxes.svelte";

  let {
    kind,
    words: shownWords = [],
    pairs: shownPairs = [],
    onSubmit,
    onCancel,
  }: {
    kind: ListKind;
    // The list as written now: words for every list but the Order ID after a caption, pairs for it.
    words?: string[];
    pairs?: Captioned[];
    // The error to show, or null when it was written.
    onSubmit: (edit: ListEdit) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const t = texts.parseRules;
  let words = $state(untrack(() => [...shownWords]));
  let pairs = $state(untrack(() => shownPairs.map((pair) => ({ ...pair }))));
  let error = $state<string | null>(null);
  let busy = $state(false);
  let form: HTMLFormElement | undefined = $state();

  const notRegex = (entry: string) => entry.trim() !== "" && fits(entry.trim(), "") === null;
  const ready = $derived(
    !busy &&
      (kind === "order_id_forms" ? words.every((entry) => !notRegex(entry)) : true) &&
      pairs.every((pair) => !notRegex(pair.form)),
  );

  onMount(() => form?.querySelector("input")?.focus());

  // Esc leaves the form only, before the page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }

  function edit(): ListEdit {
    if (kind === "order_id_captioned") return { kind, entries: pairs };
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
  {#if kind === "order_id_captioned"}
    <div class="pairs">
      <span class="head">{t.caption}</span>
      <span class="head">{t.form}</span>
      <span></span>
      {#each pairs as pair, at (at)}
        <input bind:value={pair.caption} aria-label={t.caption} />
        <input class="form" bind:value={pair.form} spellcheck="false" aria-label={t.form} />
        <button
          type="button"
          class="icon"
          title={t.remove}
          aria-label={t.remove}
          onclick={() => pairs.splice(at, 1)}><Icon name="close" size={16} /></button
        >
        {#if notRegex(pair.form)}<span></span><span class="off">{t.notRegex}</span><span></span>{/if}
      {/each}
    </div>
    <button type="button" class="ghost add" onclick={() => pairs.push({ caption: "", form: "" })}
      >{t.addEntry}</button
    >
  {:else}
    <ListBoxes bind:entries={words} regex={kind === "order_id_forms"} label={t.lists[kind].title} />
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

  .pairs {
    display: grid;
    grid-template-columns: 1fr 1fr auto;
    align-items: center;
    gap: 0.35rem 0.5rem;
  }

  .head {
    color: var(--text-muted);
    font-size: 0.8rem;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
  }

  input.form {
    font-family: var(--font-mono);
  }

  .off,
  .refused {
    color: var(--danger);
    font-size: 0.88rem;
  }

  .refused {
    margin: 0.4rem 0 0;
  }

  .add {
    align-self: flex-start;
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
</style>
