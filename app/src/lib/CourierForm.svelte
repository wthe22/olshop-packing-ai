<script lang="ts">
  // A courier's name and the pattern its tracking ID fits, as *New courier* asks them (the logo
  // prompt, the questions, the Parse rules page's **+ New courier**); editing a courier there asks
  // the name only (`asks` `none`). The pattern is a regex the whole tracking ID fits, drafted from
  // the tracking ID found on the label when there is one, with a line saying whether it fits.
  // Sending is the caller's; an error it gives back is shown and the form stays. On a page (`page`)
  // it is a card whose foot band holds its buttons (**Reset** puts the boxes back; no **Cancel**: the
  // page's **View** leaves it, as does Esc) and says while there are unsaved changes.
  import { onMount, untrack, type Snippet } from "svelte";
  import type { NewCourier } from "./api/couriers";
  import { draftForm, fits } from "./courierForm";
  import { texts } from "../texts";

  let {
    name = "",
    token = null,
    left,
    asks,
    submit,
    cancel,
    page = false,
    dirty = $bindable(false),
    onSubmit,
    onCancel,
  }: {
    name?: string;
    // The tracking ID found on the label; null: no label, or none found.
    token?: string | null;
    // At the left of the buttons (**Delete**).
    left?: Snippet;
    // Whether the pattern is asked: `required` for a logo (no pattern, no name), `optional` on the
    // Parse rules page's **Add**, `none` for a new name only.
    asks: "required" | "optional" | "none";
    submit: string;
    cancel: string;
    // Drawn in place of a page's table, not in a dialog.
    page?: boolean;
    // Whether the boxes differ from what the form opened with.
    dirty?: boolean;
    // The error to show, or null when it was written.
    onSubmit: (edit: NewCourier) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const words = texts.couriers;
  let typedName = $state(untrack(() => name));
  const drafted = untrack(() => (token === null ? "" : draftForm(token)));
  let typedForm = $state(drafted);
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

  $effect(() => {
    dirty = typedName !== untrack(() => name) || typedForm !== drafted;
  });

  onMount(() => nameInput?.focus());

  // **Reset**: the boxes back as the form opened.
  function reset() {
    typedName = untrack(() => name);
    typedForm = drafted;
    error = null;
  }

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
    error = await onSubmit({ name: typedName.trim(), tracking_id: formText === "" ? null : formText });
    busy = false;
  }
</script>

<svelte:window onkeydowncapture={onKey} />

<form
  class:form-card={page}
  onsubmit={(event) => {
    event.preventDefault();
    send();
  }}
>
  <div class="fields">
    <label>
      <span>{words.name}</span>
      <input bind:this={nameInput} bind:value={typedName} maxlength="40" />
    </label>
    {#if asks !== "none"}
      <label>
        <span>{words.trackingId}</span>
        <input class="form" bind:value={typedForm} spellcheck="false" />
      </label>
      <span class="hint" class:off={fit === null || (token !== null && fit === false)}>{hint}</span>
    {/if}
  </div>
  {#if error}<p class="refused">{error}</p>{/if}
  {#if page}
    <div class="foot">
      {#if left}{@render left()}{/if}
      <span class="grow"></span>
      {#if dirty}<span class="unsaved">{texts.parseRules.unsaved}</span>{/if}
      <button type="button" disabled={!dirty || busy} onclick={reset}>{texts.parseRules.reset}</button>
      <button
        class="primary"
        type="submit"
        disabled={!ready || !dirty}
        title={dirty ? undefined : texts.parseRules.nothingChanged}>{submit}</button
      >
    </div>
  {:else}
    <div class="buttons">
      {#if left}{@render left()}<span class="grow"></span>{/if}
      <button class="primary" type="submit" disabled={!ready}>{submit}</button>
      <button type="button" onclick={onCancel}>{cancel}</button>
    </div>
  {/if}
</form>

<style>
  form:not(.form-card),
  .fields {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  /* A box as long as a name can be (40 letters), not the width of a big screen. */
  label {
    display: grid;
    grid-template-columns: 7rem minmax(0, 28rem);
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

  form:not(.form-card) > .refused {
    margin: 0.4rem 0 0;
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
