<script lang="ts">
  // The window's question (`confirm.svelte.ts`): its title, the facts in a box, one short line, a note, the
  // button that does it, the second way to do it when there is one, and *Cancel*. The first button has the
  // focus, so Enter answers it; in a warning *Cancel* has it, and no button stands out. *Cancel* has it too while the
  // first button is off. Escape cancels and
  // closes nothing behind the dialog.
  import { confirmBox } from "./confirm.svelte";
  import { texts } from "../texts";
  import { takeEscape } from "./escape";
  import Dialog from "./Dialog.svelte";

  let okButton = $state<HTMLButtonElement>();
  let cancelButton = $state<HTMLButtonElement>();

  $effect(() => {
    const question = confirmBox.question;
    if (question) (question.warning || question.okOff ? cancelButton : okButton)?.focus();
  });

  // The line in three: before the bold words, those words, and after them.
  function parts(body: string, bold = ""): [string, string, string] {
    const at = bold === "" ? -1 : body.indexOf(bold);
    return at < 0 ? [body, "", ""] : [body.slice(0, at), bold, body.slice(at + bold.length)];
  }
</script>

<svelte:window onkeydowncapture={(event) => takeEscape(event, confirmBox.question ? () => confirmBox.answer("cancel") : null)} />

{#if confirmBox.question}
  {@const { warning = false } = confirmBox.question}
  <Dialog title={confirmBox.question.title} {warning}>
    {#if confirmBox.question.facts}
      <div class="facts">
        {#each confirmBox.question.facts as fact, i (i)}
          <p>{fact}</p>
        {/each}
      </div>
    {/if}
    {#if confirmBox.question.body}
      {@const [before, bold, after] = parts(confirmBox.question.body, confirmBox.question.bold)}
      <p>{before}{#if bold}<b>{bold}</b>{/if}{after}</p>
    {/if}
    {#if confirmBox.question.note}
      <p class="note">{confirmBox.question.note}</p>
    {/if}
    <div class="buttons">
      <button
        class:primary={!warning}
        disabled={confirmBox.question.okOff}
        bind:this={okButton}
        onclick={() => confirmBox.answer("ok")}>{confirmBox.question.ok}</button
      >
      {#if "other" in confirmBox.question}
        <button onclick={() => confirmBox.answer("other")}>{confirmBox.question.other}</button>
      {/if}
      <button bind:this={cancelButton} onclick={() => confirmBox.answer("cancel")}>{confirmBox.question.cancel ?? texts.confirmCancel}</button>
    </div>
  </Dialog>
{/if}

<style>
  p {
    margin: 0;
    color: var(--text-muted);
  }

  b {
    color: var(--text);
    white-space: nowrap;
  }

  .facts {
    margin-bottom: 0.75rem;
    padding: 0.55rem 0.75rem;
    border: 1px solid var(--border-soft);
    border-radius: var(--radius);
    background: var(--surface-2);
    font-variant-numeric: tabular-nums;
  }

  .facts p {
    color: var(--text);
  }

  .facts p + p {
    margin-top: 0.2rem;
  }

  .note {
    margin-top: 0.6rem;
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
    margin-top: 1rem;
  }
</style>
