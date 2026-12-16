<script lang="ts">
  // The logo prompt: one unseen logo of the batch, the
  // logo as printed, how many pages and orders carry it, the label page it is on, and the answers.
  // Only the view lives here; the flow is in `logoPrompt.ts` and nothing is written by this component. A
  // logo is named by a label profile's button; **New courier** swaps the answers for the courier
  // form, the label page still shown above it, and the logo goes to the new courier's profile.
  import type { LogoAnswer } from "./api/batch";
  import type { NewCourier } from "./api/couriers";
  import type { Asked } from "./logoPrompt";
  import { texts } from "../texts";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";

  let {
    logo,
    profiles,
    busy = false,
    onAnswer,
    onNewCourier,
    onSkipAll,
  }: {
    logo: Asked;
    // The names of the label profiles that are on, in file order: one button each.
    profiles: string[];
    // An answer is on its way; the buttons wait.
    busy?: boolean;
    onAnswer: (answer: LogoAnswer) => void;
    // The courier and its profile made, then the profile named the answer; the error to show, or null.
    onNewCourier: (edit: NewCourier) => Promise<string | null>;
    onSkipAll: () => void;
  } = $props();

  // The logo the courier form is open for, by its hash: the next one asked opens on the answers.
  let making = $state<string | null>(null);
</script>

<Dialog title={texts.logo.title} width="46rem">
  <div class="logo">
    {#if logo.picture}
      <img src={logo.picture} alt="" />
    {:else}
      <!-- No page carried the image: the hash is what can still be recognised. -->
      <code class="hash">{logo.hash}</code>
    {/if}
    <span class="counts">{texts.logo.counts(logo.pages, logo.orders)}</span>
  </div>

  {#if logo.page}
    <img class="page" src={logo.page} alt={texts.logo.page} />
  {/if}

  {#if making === logo.hash}
    <CourierForm
      token={logo.tracking_id}
      asks="required"
      submit={texts.couriers.add}
      cancel={texts.couriers.back}
      onSubmit={onNewCourier}
      onCancel={() => (making = null)}
    />
  {:else}
  <div class="answers">
    {#each profiles as name (name)}
      <button disabled={busy} onclick={() => onAnswer({ kind: "profile", name })}>{name}</button>
    {/each}
    <button disabled={busy} onclick={() => (making = logo.hash)}>{texts.couriers.newCourier}</button>
    <span class="grow"></span>
    <button disabled={busy} onclick={() => onAnswer({ kind: "not_courier" })}>
      {texts.logo.notCourier}
    </button>
    <button disabled={busy} onclick={() => onAnswer({ kind: "skip" })}>
      {texts.logo.dontKnow}
    </button>
    <button disabled={busy} onclick={onSkipAll}>{texts.logo.skipAll}</button>
  </div>
  {/if}
</Dialog>

<style>
  .logo {
    display: flex;
    align-items: center;
    gap: 1rem;
    min-height: 4rem;
    margin-bottom: 1rem;
  }

  .logo img {
    max-width: 15rem;
    max-height: 5rem;
    /* The logo as printed, on the white it was composited onto. */
    background: #ffffff;
    border: 1px solid var(--border-soft);
    border-radius: 4px;
  }

  /* The whole label, scaled to fit, so the logo is seen where it is printed. */
  .page {
    display: block;
    max-width: 100%;
    max-height: 50vh;
    margin: 0 auto 1rem;
    background: #ffffff;
    border: 1px solid var(--border-soft);
    border-radius: 4px;
  }

  .hash {
    padding: 0.5rem 0.75rem;
    font-size: 0.9rem;
    background: var(--surface-2);
    border-radius: 4px;
  }

  .counts {
    margin-left: auto;
    white-space: nowrap;
    color: var(--text-muted);
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  .grow {
    flex: 1;
  }
</style>
