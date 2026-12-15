<script lang="ts">
  // A courier's name and tracking-ID form, as the logo prompt's *New courier* and Settings ask
  // them. The form is a regex the whole tracking ID fits, drafted from the tracking ID found on the
  // label when there is one, with a line saying whether it fits. Sending is the caller's; an error
  // it gives back is shown and the form stays.
  import { onMount, untrack } from "svelte";
  import type { CourierEdit } from "./api/couriers";
  import { draftForm, fits } from "./courierForm";
  import { texts } from "../texts";

  let {
    name = "",
    form = null,
    token = null,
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
    // Whether the form is asked: `required` for a logo (no form, no name), `optional` in Settings,
    // `none` for an instant tag (its label prints no tracking ID).
    asks: "required" | "optional" | "none";
    submit: string;
    cancel: string;
    // The error to show, or null when it was written.
    onSubmit: (edit: CourierEdit) => Promise<string | null>;
    onCancel: () => void;
  } = $props();

  const words = texts.couriers;
  let typedName = $state(untrack(() => name));
  let typedForm = $state(untrack(() => form ?? (token === null ? "" : draftForm(token))));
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
    error = await onSubmit({
      name: typedName.trim(),
      tracking_id: asks === "none" || formText === "" ? null : formText,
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
  {#if asks !== "none"}
    <label>
      <span>{words.trackingId}</span>
      <input class="form" bind:value={typedForm} spellcheck="false" />
    </label>
    <span class="hint" class:off={fit === null || (token !== null && fit === false)}>{hint}</span>
  {/if}
  {#if error}<p class="refused">{error}</p>{/if}
  <div class="buttons">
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

  label {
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

  .buttons {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }
</style>
