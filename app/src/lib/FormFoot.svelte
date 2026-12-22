<script lang="ts">
  // The foot band of a form of the Shops page: *Unsaved changes*, **Reset** and **Save**, as on Parse rules,
  // over it why the form was not written, and beside **Save** why it is off while a box is wrong.
  import type { Snippet } from "svelte";
  import { texts } from "../texts";
  import { access } from "./readOnly.svelte";

  let {
    dirty,
    wrong = null,
    error,
    busy = false,
    left,
    onReset,
  }: {
    dirty: boolean;
    // What is wrong with the first box that is; null when every box is right.
    wrong?: string | null;
    error: string | null;
    // While **Save** is being written.
    busy?: boolean;
    // At the left of the band (**Delete**).
    left?: Snippet;
    onReset: () => void;
  } = $props();

  const words = texts.parseRules;
</script>

{#if error}<p class="refused">{error}</p>{/if}
<div class="foot">
  {#if left}{@render left()}{/if}
  <span class="grow"></span>
  {#if dirty && wrong}<span class="wrong">{wrong}</span>{:else if dirty}<span class="unsaved">{words.unsaved}</span>{/if}
  <button type="button" disabled={!dirty || access.readOnly} onclick={onReset}>{words.reset}</button>
  <button
    class="primary"
    type="submit"
    disabled={!dirty || wrong !== null || busy || access.readOnly}
    title={!dirty ? words.nothingChanged : wrong !== null ? words.notReady : undefined}>{texts.couriers.save}</button
  >
</div>

<style>
  .wrong {
    margin-right: 0.5rem;
    color: var(--danger);
    font-size: 0.9rem;
  }
</style>
