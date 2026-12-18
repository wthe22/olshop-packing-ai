<script lang="ts">
  // The logo prompt: one unseen logo of the batch, laid out as the read questions are: the label page
  // it is on at the left; at the right the logo as printed, how many pages and orders carry it, and the
  // answers. Only the view lives here; the caller sends the answers and nothing is written by this
  // component. A logo is named by a label profile's button, the couriers on lines of their own;
  // **New courier** swaps the answers for the courier form, the label page still beside it, and the
  // logo goes to the new courier's profile. **Try disabled**, when a profile is off, shows those that
  // fit the label in the answers' place. The foot is the questions': *I don't know*, the step, the end.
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
    // The label profiles that are on, then each courier with none, whose answer makes its *Default*:
    // one button each, each courier's A–Z.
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

<Dialog title={texts.logo.title} width="52rem">
  <div class="question">
    {#if logo.page}
      <img class="page" src={logo.page} alt={texts.logo.page} />
    {:else}
      <div class="page blank" aria-hidden="true"></div>
    {/if}
    <div class="answers">
      <div class="logo">
        {#if logo.picture}
          <img src={logo.picture} alt="" />
        {:else}
          <!-- No page carried the image: the hash is what can still be recognised. -->
          <code class="hash">{logo.hash}</code>
        {/if}
        <span class="counts">{texts.logo.counts(logo.pages, logo.orders)}</span>
      </div>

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
        {#if shown.length > 0}
          <div class="row">
            {#each shown as profile (`${profile.courier} ${profile.name}`)}
              <button
                disabled={busy}
                onclick={() => onAnswer({ kind: "profile", courier: profile.courier, name: profile.name })}
                >{label(profile)}</button
              >
            {/each}
          </div>
        {/if}
        <!-- On a line of their own, a group's gap below the couriers, so a long list never puts them
             among the couriers. -->
        <div class="row" class:apart={shown.length > 0}>
          <button disabled={busy} onclick={() => (making = logo.hash)}>{texts.couriers.newCourier}</button>
          <button disabled={busy} onclick={() => onAnswer({ kind: "not_courier" })}>
            {texts.logo.notCourier}
          </button>
          {#if tryDisabled !== null}
            {@const find = tryDisabled.find}
            {@const none = trying.none(logo.hash)}
            <button
              disabled={busy || trying.busy || none}
              title={none ? texts.questions.disabled.none : texts.questions.disabled.title}
              onclick={() => trying.run(logo.hash, find)}>{texts.questions.disabled.button}</button
            >
          {/if}
        </div>
        {#if trying.none(logo.hash)}<p class="none">{texts.questions.disabled.none}</p>{/if}
      {/if}

      <div class="leave">
        <button disabled={busy} onclick={() => onAnswer({ kind: "skip" })}>{texts.logo.dontKnow}</button>
        <span class="step">{step ?? ""}</span>
        <button disabled={busy} onclick={onEnd}>{endLabel}</button>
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

  /* The whole label, as tall as the dialog allows, on the white it is printed on. */
  .page {
    display: block;
    width: 100%;
    aspect-ratio: 298 / 420;
    max-height: 60vh;
    object-fit: contain;
    background: #ffffff;
    border: 1px solid var(--border-soft);
    border-radius: 4px;
  }

  .blank {
    background: var(--surface-2);
  }

  .answers {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    min-height: 100%;
  }

  .logo {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 1rem;
  }

  /* The logo scaled into a box of one size, so the answers stand in the same place from one logo to
     the next. */
  .logo img {
    width: 15rem;
    height: 5rem;
    object-fit: contain;
    /* The logo as printed, on the white it was composited onto. */
    background: #ffffff;
    border: 1px solid var(--border-soft);
    border-radius: 4px;
  }

  .hash {
    display: inline-flex;
    align-items: center;
    box-sizing: border-box;
    height: 5rem;
    padding: 0.5rem 0.75rem;
    font-size: 0.9rem;
    background: var(--surface-2);
    border-radius: 4px;
  }

  .counts {
    color: var(--text-muted);
    white-space: nowrap;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .row.apart {
    margin-top: calc(var(--gap-group) - 0.6rem);
  }

  .none {
    margin: 0;
    color: var(--text-muted);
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

  /* Which logo of the fix this is, between I don't know and the end. */
  .step {
    flex: 1;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
</style>
