<script lang="ts">
  // The logo prompt: one unseen logo of the batch, the
  // logo as printed, how many pages and orders carry it, the label page it is on, and the answers;
  // or one instant tag no courier holds, with its page, asked without *Not a courier*. Only the view lives
  // here; the flow is in `logoPrompt.ts` and nothing is written by this component. **New courier**
  // swaps the answers for the courier form, the label page still shown above it.
  import type { LogoAnswer } from "./api/batch";
  import type { CourierEdit } from "./api/couriers";
  import type { Asked } from "./logoPrompt";
  import { texts } from "../texts";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";

  let {
    logo,
    couriers,
    busy = false,
    onAnswer,
    onNewCourier,
    onSkipAll,
  }: {
    logo: Asked;
    // The courier names of `parser.toml`, in file order: one button each.
    couriers: string[];
    // An answer is on its way; the buttons wait.
    busy?: boolean;
    onAnswer: (answer: LogoAnswer) => void;
    // The courier made, then named the answer; the error to show, or null.
    onNewCourier: (edit: CourierEdit) => Promise<string | null>;
    onSkipAll: () => void;
  } = $props();

  // The logo or tag the courier form is open for, by its hash or tag: the next one asked opens on
  // the answers.
  let making = $state<string | null>(null);
  const key = $derived("hash" in logo ? logo.hash : logo.tag);
</script>

<Dialog title={"hash" in logo ? texts.logo.title : texts.logo.tagTitle(logo.tag)} width="46rem">
  <div class="logo">
    {#if !("hash" in logo)}
      <code class="hash">{logo.tag}</code>
    {:else if logo.picture}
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

  {#if making === key}
    <CourierForm
      token={"hash" in logo ? logo.tracking_id : null}
      asks={"hash" in logo ? "required" : "none"}
      submit={texts.couriers.add}
      cancel={texts.couriers.back}
      onSubmit={onNewCourier}
      onCancel={() => (making = null)}
    />
  {:else}
  <div class="answers">
    {#each couriers as name (name)}
      <button disabled={busy} onclick={() => onAnswer({ kind: "courier", name })}>{name}</button>
    {/each}
    <button disabled={busy} onclick={() => (making = key)}>{texts.couriers.newCourier}</button>
    <span class="grow"></span>
    {#if "hash" in logo}
      <button disabled={busy} onclick={() => onAnswer({ kind: "not_courier" })}>
        {texts.logo.notCourier}
      </button>
    {/if}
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
