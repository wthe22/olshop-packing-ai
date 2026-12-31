<script lang="ts">
  // The foot band of a form that takes a table's place (Parse rules, Shops): *Unsaved changes*, **Reset** and
  // **Save**; over it why the form was not written, and beside **Save**, or on hover, why it is off.
  import { onMount, type Snippet } from "svelte";
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { formToSave } from "./leaving";
  import { access } from "./readOnly.svelte";

  let {
    dirty,
    fresh = false,
    ready = true,
    wrong = null,
    error,
    busy = false,
    save = texts.couriers.save,
    left,
    onSave,
    onReset,
  }: {
    dirty: boolean;
    // A new one, which can be saved as it opened.
    fresh?: boolean;
    // Whether every box is right, in a form that shows at the box what is wrong.
    ready?: boolean;
    // What is wrong with the first box that is; null when every box is right.
    wrong?: string | null;
    error: string | null;
    // While **Save** is being written.
    busy?: boolean;
    // The words of **Save**.
    save?: string;
    // At the left of the band (**Delete**).
    left?: Snippet;
    // The form written, as its **Save** does, for the question asked before it is left; whether it was.
    onSave: () => Promise<boolean>;
    onReset: () => void;
  } = $props();

  const words = texts.parseRules;
  const changed = $derived(dirty || fresh);
  const right = $derived(ready && wrong === null);
  const whyOff = $derived(
    access.readOnly ? startTexts.dayLine : !changed ? words.nothingChanged : !right ? words.notReady : undefined,
  );

  onMount(() => formToSave({ ready: () => right && !busy && !access.readOnly, save: () => onSave() }));
</script>

{#if error}<p class="refused">{error}</p>{/if}
<div class="foot">
  {#if left}{@render left()}{/if}
  <span class="grow"></span>
  {#if dirty && wrong}<span class="wrong">{wrong}</span>{:else if dirty}<span class="unsaved">{words.unsaved}</span>{/if}
  <button type="button" disabled={!dirty || busy || access.readOnly} onclick={onReset}>{words.reset}</button>
  <button
    class="primary"
    type="submit"
    disabled={!changed || !right || busy || access.readOnly}
    title={whyOff}>{save}</button
  >
</div>

<style>
  .wrong {
    margin-right: 0.5rem;
    color: var(--danger);
    font-size: 0.9rem;
  }
</style>
