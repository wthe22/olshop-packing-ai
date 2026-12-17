<script lang="ts">
  // The label profiles that are off which fit the label of a question, in the answers' place: each
  // with how many of the orders asked it names and the tracking ID it reads, **Use** (this batch
  // only) and **Enable** (in parser.toml from now on), the line saying so above them; **Back** returns
  // to the question's answers, beside them when one fits.
  import type { DisabledFit } from "./api/read";
  import { texts } from "../texts";

  let {
    fits,
    busy,
    onUse,
    onEnable,
    onBack,
  }: {
    fits: DisabledFit[];
    busy: boolean;
    onUse: (fit: DisabledFit) => void;
    onEnable: (fit: DisabledFit) => void;
    onBack: () => void;
  } = $props();

  const words = texts.questions.disabled;
</script>

<div class="fits">
  <span class="hint">{words.hint}</span>
  {#each fits as fit (`${fit.courier} ${fit.name}`)}
    <div class="fit">
      <p>
        <strong>{texts.parseRules.profileTitle(fit.courier_name, fit.name)}</strong>
        {words.fits(fit.orders, fit.asked)}
      </p>
      {#if fit.tracking_id}<p class="muted">{words.reads(fit.tracking_id)}</p>{/if}
      <div class="row">
        <button class="primary" disabled={busy} onclick={() => onUse(fit)}>{texts.questions.use}</button>
        <button disabled={busy} onclick={() => onEnable(fit)}>{words.enable}</button>
        {#if fits.length === 1}<button disabled={busy} onclick={onBack}>{texts.questions.back}</button>{/if}
      </div>
    </div>
  {/each}
  {#if fits.length > 1}
    <div class="row back">
      <button disabled={busy} onclick={onBack}>{texts.questions.back}</button>
    </div>
  {/if}
</div>

<style>
  .fits {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }

  .fit {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  /* Several fits: each set apart from the one before, so its buttons are plainly its own. */
  .fit + .fit {
    padding-top: 0.6rem;
    border-top: 1px solid var(--border);
  }

  p {
    margin: 0;
  }

  .muted {
    color: var(--text-muted);
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .row {
    display: flex;
    gap: 0.5rem;
  }

  /* Under several fits, set apart from the last as they are from each other: it is none of theirs. */
  .back {
    padding-top: 0.6rem;
    border-top: 1px solid var(--border);
  }
</style>
