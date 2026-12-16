<script lang="ts">
  // A courier's name and tracking-ID form, as the logo prompt's *New courier* asks them, and on the
  // Parse rules page (`full`) also the caption it is read after and the words it prints. The form
  // is a regex the whole tracking ID fits, drafted from the tracking ID found on the label when
  // there is one, with a line saying whether it fits. Sending is the caller's; an error it gives
  // back is shown and the form stays.
  import { onMount, untrack, type Snippet } from "svelte";
  import type { CourierEdit } from "./api/couriers";
  import { draftForm, fits } from "./courierForm";
  import { texts } from "../texts";
  import ListBoxes from "./ListBoxes.svelte";

  let {
    name = "",
    form = null,
    token = null,
    caption = null,
    printed = [],
    full = false,
    more,
    left,
    asks,
    submit,
    cancel,
    onSubmit,
    onCancel,
  }: {
    name?: string;
    // The form as written now; null: none yet, drafted from `token` when there is one.
    form?: string | null;
    // The tracking ID found on the label; null: no label, or none found.
    token?: string | null;
    // The caption it is read after and the words it prints, as written now; sent back as they are
    // unless `full` shows them.
    caption?: string | null;
    printed?: string[];
    full?: boolean;
    // Under the boxes (the logos), and at the left of the buttons (**Delete**).
    more?: Snippet;
    left?: Snippet;
    // Whether the form is asked: `required` for a logo (no form, no name), `optional` in Settings.
    asks: "required" | "optional";
    submit: string;
    cancel: string;
    // The error to show, or null when it was written.
    onSubmit: (edit: CourierEdit) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const words = texts.couriers;
  let typedName = $state(untrack(() => name));
  let typedForm = $state(untrack(() => form ?? (token === null ? "" : draftForm(token))));
  let typedCaption = $state(untrack(() => caption ?? ""));
  let typedWords = $state(untrack(() => [...printed]));
  let error = $state<string | null>(null);
  let busy = $state(false);
  let nameInput: HTMLInputElement | undefined = $state();

  const fit = $derived(typedForm.trim() === "" ? undefined : fits(typedForm.trim(), token ?? ""));
  const hint = $derived.by(() => {
    if (fit === null) return words.notRegex;
    if (token === null || fit === undefined) return words.formHint;
    return fit ? words.fits(token) : words.fitsNot(token);
  });
  const ready = $derived(
    typedName.trim() !== "" && (asks !== "required" || typedForm.trim() !== "") && !busy,
  );

  onMount(() => nameInput?.focus());

  // Esc leaves the form only, before the question or page it was opened from sees the key.
  function onKey(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    onCancel();
  }

  async function send() {
    if (!ready) return;
    busy = true;
    const formText = typedForm.trim();
    const captionText = typedCaption.trim();
    error = await onSubmit({
      name: typedName.trim(),
      tracking_id: formText === "" ? null : formText,
      tracking_caption: full ? (captionText === "" ? null : captionText) : caption,
      text: full ? typedWords.map((word) => word.trim()).filter((word) => word !== "") : printed,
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
    <input bind:this={nameInput} bind:value={typedName} maxlength="40" />
  </label>
  <label>
    <span>{words.trackingId}</span>
    <input class="form" bind:value={typedForm} spellcheck="false" />
  </label>
  <span class="hint" class:off={fit === null || (token !== null && fit === false)}>{hint}</span>
  {#if full}
    <label>
      <span>{words.readAfter}</span>
      <input bind:value={typedCaption} />
    </label>
    <span class="hint">{words.readAfterHint}</span>
    <div class="field">
      <span>{words.prints}</span>
      <ListBoxes bind:entries={typedWords} label={words.prints} />
    </div>
    <span class="hint">{words.printsHint}</span>
  {/if}
  {@render more?.()}
  {#if error}<p class="refused">{error}</p>{/if}
  <div class="buttons">
    {#if left}{@render left()}<span class="grow"></span>{/if}
    <button class="primary" type="submit" disabled={!ready}>{submit}</button>
    <button type="button" onclick={onCancel}>{cancel}</button>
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

  input {
    box-sizing: border-box;
    width: 100%;
  }

  input.form {
    font-family: var(--font-mono);
  }

  .hint {
    margin-left: 7.75rem;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .hint.off,
  .refused {
    color: var(--danger);
  }

  .refused {
    margin: 0.4rem 0 0;
    font-size: 0.88rem;
  }

  .field {
    align-items: start;
  }

  .field > span {
    padding-top: 0.35rem;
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
