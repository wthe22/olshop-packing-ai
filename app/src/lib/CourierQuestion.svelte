<script lang="ts">
  // The courier question: orders whose clues name no courier, what the clues say, the first
  // order's label page, and a button for each courier. The courier picked is for these orders in
  // this batch only; *New courier* writes one into `parser.toml` and picks it; **Try disabled**, when
  // a profile is off, shows those that fit in the buttons' place. Only the view lives here; the
  // answers are sent by the caller.
  import type { NewCourier } from "./api/couriers";
  import type { Question } from "./readQuestions";
  import { DisabledTry, type TryDisabled } from "./disabledTry.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";
  import DisabledFits from "./DisabledFits.svelte";
  import QuestionPage from "./QuestionPage.svelte";
  import { texts } from "../texts";

  let {
    question,
    couriers,
    taken = [],
    busy,
    error,
    onPick,
    onNewCourier,
    onSkip,
    onSkipAll,
    onAbort,
    tryDisabled = null,
  }: {
    question: Extract<Question, { kind: "courier" }>;
    // The courier names of `parser.toml`, in file order: one button each.
    couriers: string[];
    // The couriers' IDs, which a *New courier* cannot be given.
    taken?: readonly string[];
    busy: boolean;
    error: string | null;
    onPick: (courier: string) => void;
    onNewCourier: (edit: NewCourier) => Promise<string | null>;
    onSkip: () => void;
    onSkipAll: () => void;
    onAbort: () => void;
    // *Try disabled*; none when every profile is on.
    tryDisabled?: TryDisabled | null;
  } = $props();

  const words = texts.questions;
  const asked = $derived(question.asked);
  // The question the courier form is open for, by its key: the next one opens on the buttons.
  let making = $state<string | null>(null);
  const trying = new DisabledTry();
  const fits = $derived(tryDisabled === null ? null : trying.fits(question.key));
</script>

<Dialog title={words.courier.title(asked.order_ids.length)} width="52rem">
  <div class="question">
    <QuestionPage at={asked.at} />
    <div class="answers">
      <p class="where">
        {words.where(asked.file, asked.at.page, asked.at.page)} · {words.courier.orders(asked.order_ids.length)}
      </p>
      <p>{words.courier.clues(asked.logo, asked.forms)}</p>

      {#if making === question.key}
        <CourierForm
          token={asked.tracking_id}
          {taken}
          asks={asked.tracking_id === null ? "optional" : "required"}
          submit={texts.couriers.add}
          cancel={words.back}
          onSubmit={onNewCourier}
          onCancel={() => (making = null)}
        />
      {:else if tryDisabled !== null && fits !== null}
        <DisabledFits
          {fits}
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
      {:else}
        <div class="couriers">
          {#each couriers as name (name)}
            <button
              class:clue={name === asked.logo || asked.forms.includes(name)}
              disabled={busy}
              onclick={() => onPick(name)}>{name}</button
            >
          {/each}
        </div>
        <!-- On a line of their own, so a long list of couriers never puts them among the couriers. -->
        <div class="couriers">
          <button disabled={busy} onclick={() => (making = question.key)}>{words.newCourier}</button>
          {#if tryDisabled !== null}
            {@const find = tryDisabled.find}
            {@const none = trying.none(question.key)}
            <button
              disabled={busy || trying.busy || none}
              title={none ? words.disabled.none : words.disabled.title}
              onclick={() => trying.run(question.key, find)}>{words.disabled.button}</button
            >
          {/if}
        </div>
        <span class="hint">{words.thisBatch}</span>
        {#if trying.none(question.key)}<span class="hint">{words.disabled.none}</span>{/if}
        {#if error}<p class="refused">{error}</p>{/if}
      {/if}

      <div class="leave">
        <button disabled={busy} onclick={onSkip}>{words.skip}</button>
        <button disabled={busy} onclick={onSkipAll}>{words.skipAll}</button>
        <span class="grow"></span>
        <button disabled={busy} title={words.abortTitle} onclick={onAbort}>{words.abort}</button>
      </div>
    </div>
  </div>
</Dialog>

<style>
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

  .couriers {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  /* A courier a clue names stands out among the buttons. */
  .couriers .clue {
    border-color: var(--accent-border);
    font-weight: 600;
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .refused {
    color: var(--danger);
    font-size: 0.88rem;
  }

  .leave {
    display: flex;
    gap: 0.5rem;
    margin-top: auto;
    padding-top: 0.75rem;
    border-top: 1px solid var(--border-soft);
  }

  .grow {
    flex: 1;
  }
</style>
