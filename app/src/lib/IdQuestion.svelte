<script lang="ts">
  // The Order ID or tracking-ID question: the label page beside the answers. The ID is typed for
  // this batch only, or a form is added that finds it on every read, drafted from the ID typed: an
  // Order ID form, or the form of the courier the label (or its logo) names; with no courier named,
  // *New courier* makes one with its form.
  // A tracking ID question has **Try disabled profiles** when a profile is off: those that fit in its place.
  // Only the view lives here; the flow is in `fixSteps.ts` and the answers are sent by the caller.
  import { untrack } from "svelte";
  import type { NewCourier } from "./api/couriers";
  import type { Question } from "./fixSteps";
  import { draftForm, fits } from "./courierForm";
  import { DisabledTry, type TryDisabled } from "./disabledTry.svelte";
  import { takeEscape } from "./escape";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";
  import DisabledFits from "./DisabledFits.svelte";
  import QuestionPage from "./QuestionPage.svelte";
  import { texts } from "../texts";

  let {
    question,
    taken = [],
    busy,
    error,
    onUse,
    onForm,
    onNewCourier,
    step,
    onSkip,
    onClose,
    tryDisabled = null,
  }: {
    question: Extract<Question, { kind: "order_id" | "tracking_id" }>;
    // The couriers' IDs, which a *New courier* cannot be given.
    taken?: readonly string[];
    busy: boolean;
    error: string | null;
    onUse: (value: string) => void;
    // The form written, read after the caption (anywhere when empty); the error to show, or null.
    onForm: (caption: string, form: string) => Promise<string | null>;
    onNewCourier: (edit: NewCourier) => Promise<string | null>;
    // Which question of the fix this is: "2 of 5".
    step: string;
    onSkip: () => void;
    onClose: () => void;
    // *Try disabled profiles*; none when every profile is on, and on the Order ID question.
    tryDisabled?: TryDisabled | null;
  } = $props();

  const words = texts.questions;
  const asked = $derived(question.asked);
  const field = $derived(question.kind === "order_id" ? words.orderId : words.trackingId);
  const courier = $derived(question.kind === "tracking_id" ? question.asked.courier : null);
  const last = $derived(question.kind === "order_id" ? question.asked.last : question.asked.at.page);

  // What is open: the typed ID, the form, or a new courier.
  let mode = $state<"type" | "form" | "courier">("type");
  let typed = $state(untrack(() => question.asked.guess ?? ""));
  let form = $state("");
  // The words the ID is read after; empty: anywhere on the label.
  let caption = $state("");
  let formError = $state<string | null>(null);
  let saving = $state(false);
  const trying = new DisabledTry();
  const disabledFits = $derived(tryDisabled === null ? null : trying.fits(question.key));

  // Another question opens on its typed ID, drafted from its guess.
  let shownKey = $state(untrack(() => question.key));
  $effect(() => {
    if (question.key !== shownKey) {
      shownKey = question.key;
      mode = "type";
      typed = question.asked.guess ?? "";
      formError = null;
    }
  });

  // The ID the form is drafted from and checked against: the one typed, which starts on the guess.
  const token = $derived(typed.trim() === "" ? null : typed.trim());
  const fit = $derived(form.trim() === "" ? undefined : fits(form.trim(), token ?? ""));
  const hint = $derived.by(() => {
    if (fit === null) return words.form.notRegex;
    if (token === null || fit === undefined) return words.form.hint;
    return fit ? words.form.fits(token) : words.form.fitsNot(token);
  });

  // The courier's form as it is, with a draft for the ID typed added when it does not fit it.
  function openForm() {
    const draft = token === null ? "" : draftForm(token);
    const old = courier?.form ?? null;
    if (old === null) form = draft;
    else if (token === null || fits(old, token) !== false) form = old;
    else form = `${old}|${draft}`;
    caption = "";
    formError = null;
    mode = "form";
  }

  async function saveForm() {
    if (form.trim() === "" || fit === null) return;
    saving = true;
    formError = await onForm(caption.trim(), form.trim());
    saving = false;
    if (formError === null) mode = "type";
  }
</script>

<svelte:window onkeydowncapture={(event) => takeEscape(event, mode === "form" ? () => (mode = "type") : null)} />

<Dialog
  title={question.kind === "order_id" ? words.orderId.title : words.trackingId.title(question.asked.order_id)}
  width="52rem"
>
  <div class="question">
    <QuestionPage at={asked.at} />
    <div class="answers">
      <p class="where">{words.where(asked.file, asked.at.page, last)}</p>
      <p>{field.intro}</p>

      {#if tryDisabled !== null && disabledFits !== null}
        <DisabledFits
          fits={disabledFits}
          {busy}
          onUse={(fit) => {
            trying.back();
            tryDisabled.use(fit);
          }}
          onEnable={(fit) => {
            trying.back();
            tryDisabled.enable(fit);
          }}
          onBack={trying.back}
        />
      {:else if mode === "courier"}
        <CourierForm
          {token}
          {taken}
          asks="required"
          submit={texts.couriers.add}
          cancel={words.back}
          onSubmit={onNewCourier}
          onCancel={() => (mode = "type")}
        />
      {:else if mode === "form"}
        <form
          onsubmit={(event) => {
            event.preventDefault();
            saveForm();
          }}
        >
          <label>
            <span>{texts.parseRules.textBefore}</span>
            <input
              bind:value={caption}
              placeholder={texts.parseRules.anywhere}
              spellcheck="false"
              oninput={() => (formError = null)}
            />
          </label>
          <span class="hint">{words.form.textBefore}</span>
          <label>
            <span>{words.form.field}</span>
            <input class="mono" bind:value={form} spellcheck="false" oninput={() => (formError = null)} />
          </label>
          {#if formError}<p class="refused">{formError}</p>{:else}<span
              class="hint"
              class:off={fit === null || (token !== null && fit === false)}>{hint}</span
            >{/if}
          {#if courier}<span class="hint">{words.trackingId.courierForm(courier.name, courier.profile, courier.new_profile)}</span
            >{:else if question.kind === "order_id"}<span class="hint">{words.orderId.formSaved}</span>{/if}
          <div class="row">
            <button
              class="primary"
              type="submit"
              disabled={saving || form.trim() === "" || fit === null}
              title={form.trim() === "" ? words.form.typeFirst : undefined}>{words.save}</button
            >
            <button type="button" onclick={() => (mode = "type")}>{words.back}</button>
          </div>
        </form>
      {:else}
        <form
          onsubmit={(event) => {
            event.preventDefault();
            if (typed.trim() !== "") onUse(typed.trim());
          }}
        >
          <label>
            <span>{field.field}</span>
            <input class="mono" bind:value={typed} spellcheck="false" />
          </label>
          <span class="hint">{words.thisBatch}</span>
          {#if trying.none(question.key)}<span class="hint">{words.disabled.none}</span>{/if}
          {#if error}<p class="refused">{error}</p>{/if}
          <div class="row">
            <button
              class="primary"
              type="submit"
              disabled={busy || typed.trim() === ""}
              title={typed.trim() === "" ? field.typeFirst : undefined}>{words.use}</button
            >
            {#if question.kind === "order_id" || courier}
              <button type="button" disabled={busy} onclick={openForm}>{courier ? words.changeForm : words.addForm}</button>
            {:else}
              <button type="button" disabled={busy} onclick={() => (mode = "courier")}>{words.newCourier}</button>
            {/if}
            {#if tryDisabled !== null}
              {@const find = tryDisabled.find}
              {@const none = trying.none(question.key)}
              <button
                type="button"
                disabled={busy || trying.busy || none}
                title={none ? words.disabled.none : undefined}
                onclick={() => trying.run(question.key, find)}>{words.disabled.button}</button
              >
            {/if}
          </div>
        </form>
      {/if}

      <div class="leave">
        <button disabled={busy} onclick={onSkip}>{words.skip}</button>
        <span class="step">{step}</span>
        <button disabled={busy} onclick={onClose}>{texts.findings.close}</button>
      </div>
    </div>
  </div>
</Dialog>

<style>
  /* The label page on the left, the answers beside it; one above the other in a narrow window. */
  .question {
    display: grid;
    grid-template-columns: minmax(12rem, 18rem) minmax(0, 1fr);
    gap: 1.25rem;
    align-items: start;
  }

  @media (max-width: 700px) {
    .question {
      grid-template-columns: 1fr;
    }
  }

  .answers {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    min-height: 100%;
  }

  p {
    margin: 0;
  }

  .where {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  label {
    display: grid;
    grid-template-columns: 6.5rem 1fr;
    align-items: center;
    gap: 0.75rem;
  }

  input {
    box-sizing: border-box;
    width: 100%;
  }

  .mono {
    font-family: var(--font-mono);
  }

  .hint {
    margin-left: 7.25rem;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .hint.off,
  .refused {
    color: var(--danger);
  }

  .refused {
    margin-left: 7.25rem;
    font-size: 0.88rem;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-left: 7.25rem;
  }

  /* Skip and Close at the foot, apart from the answer. */
  .leave {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: auto;
    padding-top: 0.75rem;
    border-top: 1px solid var(--border-soft);
  }

  /* Which question of the fix this is, between Skip and Close. */
  .step {
    flex: 1;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
</style>
