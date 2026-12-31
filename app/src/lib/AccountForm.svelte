<script lang="ts">
  // One account on the Shops page's *Accounts* tab, edited in place of the table, beside the list of every
  // account: its name, a box each shop and **+ Add shop**. The foot band, as Parse rules' forms: **Delete**
  // at the left for an account that is written, *Unsaved changes* (or what is wrong with the first wrong
  // box), **Reset** and **Save**, which writes this account alone and keeps the form open. Esc leaves the
  // form for the table, as **View** does; the page asks first while there are unsaved changes.
  import { onMount, tick, untrack, type Snippet } from "svelte";
  import type { Account, AccountEdit } from "./api/accounts";
  import { ACCOUNT_LIMIT, draftOf, editOf, firstProblem, problemsOf } from "./accountForm";
  import { texts } from "../texts";
  import { takeEscape } from "./escape";
  import FormFoot from "./FormFoot.svelte";
  import Icon from "./Icon.svelte";

  let {
    account,
    others,
    dirty = $bindable(false),
    left,
    onSave,
    onLeave,
  }: {
    // The account as written; null for a new one.
    account: Account | null;
    // Every other account as written, which this one's name and shops cannot repeat.
    others: Account[];
    dirty?: boolean;
    // At the foot's left (**Delete**).
    left?: Snippet;
    // The error to show, or null once it is written.
    onSave: (edit: AccountEdit) => Promise<string | null>;
    onLeave: () => void;
  } = $props();

  const words = texts.shopsPage;
  let draft = $state(untrack(() => draftOf(account)));
  let error = $state<string | null>(null);
  let busy = $state(false);
  let fields = $state<HTMLElement>();
  const problems = $derived(problemsOf(draft, others));
  const edit = $derived(editOf(account, draft));
  const renamed = $derived(account !== null && draft.name.trim() !== account.name && problems.name === null);

  $effect(() => {
    dirty = edit !== null;
  });

  onMount(() => {
    if (account === null) fields?.querySelector<HTMLInputElement>("input.name")?.focus();
  });

  const addShop = async () => {
    draft.shops.push("");
    await tick();
    const boxes = fields?.querySelectorAll<HTMLInputElement>("input.shop");
    boxes?.[boxes.length - 1]?.focus();
  };

  // The last box stays, empty.
  const removeShop = (at: number) => {
    if (draft.shops.length === 1) draft.shops[0] = "";
    else draft.shops.splice(at, 1);
  };

  const reset = () => {
    draft = draftOf(account);
    error = null;
  };

  // Whether it was written.
  async function save(): Promise<boolean> {
    if (edit === null || firstProblem(problems) !== null || busy) return false;
    busy = true;
    const why = await onSave(edit);
    error = why;
    busy = false;
    return why === null;
  }
</script>

<svelte:window onkeydowncapture={(event) => takeEscape(event, onLeave)} />

<form
  class="form-card"
  onsubmit={(event) => {
    event.preventDefault();
    void save();
  }}
>
  <div class="fields" bind:this={fields}>
    <label>
      <span>{words.name}</span>
      <input
        class="name"
        bind:value={draft.name}
        maxlength={ACCOUNT_LIMIT}
        spellcheck="false"
        aria-invalid={problems.name !== null}
        aria-label={words.accountName}
      />
    </label>
    {#if problems.name}
      <span class="under wrong">{problems.name}</span>
    {:else if renamed}
      <span class="under">{words.renamed}</span>
    {/if}

    <span class="part">{words.shopsHead}</span>
    <span class="note">{words.shopHint}</span>
    <div class="boxes">
      {#each draft.shops as shop, at (at)}
        {@const only = draft.shops.length === 1 && shop === ""}
        <div class="entry">
          <input
            class="shop"
            bind:value={draft.shops[at]}
            spellcheck="false"
            aria-invalid={problems.shops[at] !== null}
            aria-label={words.shopName}
          />
          <button
            type="button"
            class="icon"
            title={only ? words.nothingToRemove : words.removeShop}
            aria-label={words.removeShop}
            disabled={only}
            onclick={() => removeShop(at)}><Icon name="close" size={16} /></button
          >
        </div>
        {#if problems.shops[at]}<span class="wrong">{problems.shops[at]}</span>{/if}
      {/each}
      <button type="button" class="ghost add" onclick={addShop}>{words.addShop}</button>
    </div>
  </div>
  <FormFoot dirty={edit !== null} wrong={firstProblem(problems)} {error} {busy} {left} onSave={save} onReset={reset} />
</form>

<style>
  /* A box as long as a name can be (40 letters), not the width of a big screen, as Parse rules' forms. */
  label {
    display: grid;
    grid-template-columns: 7rem minmax(0, 28rem);
    align-items: center;
    gap: 0.75rem;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    scroll-margin-block: 5rem;
  }

  input[aria-invalid="true"] {
    border-color: var(--danger);
  }

  /* Under the name's box, from its left edge. */
  .under {
    margin-left: 7.75rem;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .part {
    margin-top: 0.6rem;
    font-weight: 600;
  }

  .note {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  /* The shops as the profile form's keywords: a box each, its × beside it. */
  .boxes {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .entry {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    max-width: 37rem;
  }

  .wrong {
    color: var(--danger);
    font-size: 0.88rem;
  }

  /* Its words in line with the boxes' left edge. */
  .add {
    align-self: flex-start;
    margin-left: -0.5rem;
    padding-inline: 0.5rem;
  }
</style>
