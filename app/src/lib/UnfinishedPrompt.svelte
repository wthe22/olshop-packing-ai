<script lang="ts">
  // The card of a change that did not finish (start.md, *A change that did not finish*), as it was left:
  // interrupted, with **View**; one that changed nothing, with **OK**; one that Packing cannot have left so,
  // with **Check Data**. Nothing is written, and no date opens, before the answer.
  import { startTexts } from "../startTexts";
  import { isTampered, type UnfinishedChange } from "./api/start";
  import StartCard from "./StartCard.svelte";

  let {
    version,
    change,
    busy,
    error,
    onView,
    onDismiss,
    onCheck,
    onReadOnly,
  }: {
    version: string;
    change: UnfinishedChange;
    busy: boolean;
    error: string | null;
    onView: () => void;
    onDismiss: () => void;
    onCheck: () => void;
    // The change is left as it is, until **View** or the next start.
    onReadOnly: () => void;
  } = $props();

  const words = startTexts.unfinished;
  const tampered = $derived(isTampered(change));
  const line = $derived.by(() => {
    if (tampered) return words.toCheck(change);
    return change.state === "nothing_changed" ? words.nothingChanged(change) : words.interrupted(change);
  });
</script>

<StartCard title={tampered ? words.tampered : words.title} {version} warning danger={tampered}>
  <p>{line}</p>
  {#if error}
    <p class="error">{error}</p>
  {/if}
  <div class="buttons">
    {#if change.state === "nothing_changed"}
      <button class="primary" disabled={busy} onclick={onDismiss}>{words.ok}</button>
    {:else}
      <button disabled={busy} onclick={onReadOnly}>{words.readOnly}</button>
      {#if tampered}
        <button class="primary" disabled={busy} onclick={onCheck}>{words.check}</button>
      {:else}
        <button class="primary" disabled={busy} onclick={onView}>{words.view(change)}</button>
      {/if}
    {/if}
  </div>
</StartCard>

<style>
  p {
    margin: 0.4rem 0 0;
  }

  .error {
    margin: 0.75rem 0 0;
  }

  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 0.6rem;
    margin-top: 1.5rem;
  }
</style>
