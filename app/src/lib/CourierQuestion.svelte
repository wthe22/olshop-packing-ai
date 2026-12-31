<script lang="ts">
  // The courier question: orders whose clues name no courier, what the clues say, the first
  // order's label page, and a button for each courier. The courier picked is for these orders in
  // this batch only; *New courier* writes one into the parse rules and picks it; **Try disabled profiles**, when
  // a profile is off, shows those that fit in the buttons' place. Only the view lives here; the
  // answers are sent by the caller.
  import type { NewCourier } from "./api/couriers";
  import type { Question } from "./fixSteps";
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
    step,
    onSkip,
    onClose,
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
    // Which question of the fix this is: "2 of 5".
    step: string;
    onSkip: () => void;
    onClose: () => void;
    // *Try disabled profiles*; none when every profile is on.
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
        {words.where(asked.file, asked.at.page, asked.at.page)} ·
        <span class="whole">{words.courier.orders(asked.order_ids.length)}</span>
      </p>
      <p>{words.courier.clues(asked.logos, asked.forms)}</p>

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
              class:clue={asked.logos.includes(name) || asked.forms.includes(name)}
              disabled={busy}
              onclick={() => onPick(name)}>{name}</button
            >
          {/each}
        </div>
        <!-- On a line of their own, a group's gap below the couriers, so a long list never puts them
             among the couriers. -->
        <div class="couriers apart">
          <button disabled={busy} onclick={() => (making = question.key)}>{words.newCourier}</button>
          {#if tryDisabled !== null}
            {@const find = tryDisabled.find}
            {@const none = trying.none(question.key)}
            <button
              disabled={busy || trying.busy || none}
              title={none ? words.disabled.none : undefined}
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
        <span class="step">{step}</span>
        <button disabled={busy} onclick={onClose}>{texts.findings.close}</button>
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

  .whole {
    white-space: nowrap;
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

  .couriers.apart {
    margin-top: calc(var(--gap-group) - 0.6rem);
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
