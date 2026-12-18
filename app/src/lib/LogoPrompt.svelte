<script lang="ts">
  // The logo prompt: one unseen logo of the batch, the
  // logo as printed, how many pages and orders carry it, the label page it is on, and the answers.
  // Only the view lives here; the caller sends the answers and nothing is written by this component. A
  // logo is named by a label profile's button; **New courier** swaps the answers for the courier
  // form, the label page still shown above it, and the logo goes to the new courier's profile.
  // **Try disabled**, when a profile is off, shows those that fit the label in the answers' place.
  import type { LogoAnswer, LogoView, ProfileOn } from "./api/batch";
  import type { NewCourier } from "./api/couriers";
  import { byCourier } from "./api/parseRules";
  import { texts } from "../texts";
  import { DisabledTry, type TryDisabled } from "./disabledTry.svelte";
  import CourierForm from "./CourierForm.svelte";
  import Dialog from "./Dialog.svelte";
  import DisabledFits from "./DisabledFits.svelte";

  let {
    logo,
    profiles,
    taken = [],
    busy = false,
    onAnswer,
    onNewCourier,
    endLabel,
    onEnd,
    step = null,
    tryDisabled = null,
  }: {
    logo: LogoView;
    // The label profiles that are on: one button each, each courier's A–Z.
    profiles: ProfileOn[];
    // The couriers' IDs, which a *New courier* cannot be given.
    taken?: readonly string[];
    // An answer is on its way; the buttons wait.
    busy?: boolean;
    onAnswer: (answer: LogoAnswer) => void;
    // The courier and its profile made, then the profile named the answer; the error to show, or null.
    onNewCourier: (edit: NewCourier) => Promise<string | null>;
    // The last button: *Close* ends a fix on New batch, *Skip all* the naming on Check data.
    endLabel: string;
    onEnd: () => void;
    // Which logo of the fix this is: "Logo 1 of 3"; none on Check data.
    step?: string | null;
    // *Try disabled*; none when every profile is on.
    tryDisabled?: TryDisabled | null;
  } = $props();

  const trying = new DisabledTry();
  const fits = $derived(tryDisabled === null ? null : trying.fits(logo.hash));

  // The logo the courier form is open for, by its hash: the next one asked opens on the answers.
  let making = $state<string | null>(null);

  // Each courier's buttons together, in the order the couriers come, its profiles A–Z.
  const shown = $derived(byCourier(profiles, (profile) => profile.courier));

  // A profile's button: its courier, and its own name when another profile of that courier is on.
  const label = (profile: ProfileOn) =>
    texts.logo.profile(
      profile.courier_name,
      profile.name,
      profiles.filter((other) => other.courier === profile.courier).length === 1,
    );
</script>

<Dialog title={texts.logo.title} width="46rem">
  <div class="logo">
    {#if logo.picture}
      <img src={logo.picture} alt="" />
    {:else}
      <!-- No page carried the image: the hash is what can still be recognised. -->
      <code class="hash">{logo.hash}</code>
    {/if}
    <span class="counts">{#if step}{step} · {/if}{texts.logo.counts(logo.pages, logo.orders)}</span>
  </div>

  {#if logo.page}
    <img class="page" src={logo.page} alt={texts.logo.page} />
  {/if}

  {#if making === logo.hash}
    <CourierForm
      token={logo.tracking_id}
      {taken}
      asks="required"
      submit={texts.couriers.add}
      cancel={texts.couriers.back}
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
  <div class="answers">
    {#each shown as profile (`${profile.courier} ${profile.name}`)}
      <button
        disabled={busy}
        onclick={() => onAnswer({ kind: "profile", courier: profile.courier, name: profile.name })}
        >{label(profile)}</button
      >
    {/each}
    <button disabled={busy} onclick={() => (making = logo.hash)}>{texts.couriers.newCourier}</button>
    {#if tryDisabled !== null}
      {@const find = tryDisabled.find}
      {@const none = trying.none(logo.hash)}
      <button
        disabled={busy || trying.busy || none}
        title={none ? texts.questions.disabled.none : texts.questions.disabled.title}
        onclick={() => trying.run(logo.hash, find)}>{texts.questions.disabled.button}</button
      >
    {/if}
    <span class="grow"></span>
    <button disabled={busy} onclick={() => onAnswer({ kind: "not_courier" })}>
      {texts.logo.notCourier}
    </button>
    <button disabled={busy} onclick={() => onAnswer({ kind: "skip" })}>
      {texts.logo.dontKnow}
    </button>
    <button disabled={busy} onclick={onEnd}>{endLabel}</button>
  </div>
  {#if trying.none(logo.hash)}<p class="none">{texts.questions.disabled.none}</p>{/if}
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

  .none {
    margin: 0.5rem 0 0;
    color: var(--text-muted);
    font-size: 0.88rem;
  }
</style>
