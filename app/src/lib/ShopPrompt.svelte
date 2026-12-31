<script lang="ts">
  // The account question, the Fix of the orders from a shop with no account: one row per shop name no
  // account has, the shop in a box to put right a name read wrong (the name read under it while it
  // differs), each with one list (`shopPrompt.ts`). *New account* shows a box for its name. The label
  // page of the row last entered stands at the left, the first row's at first, so what to type is in
  // sight; with more than one row, that row is marked.
  // **Close** (also Esc, the caller's) writes nothing; **Save** writes the answers, or says why not.
  import { untrack } from "svelte";
  import type { ShopAnswer, ShopPromptView } from "./api/batch";
  import { accountRows, canContinue, choiceOf, listOf, shopAnswer, valueOf, type AccountRow } from "./shopPrompt";
  import { texts } from "../texts";
  import Dialog from "./Dialog.svelte";
  import QuestionPage from "./QuestionPage.svelte";

  let {
    prompt,
    onClose,
    onSave,
  }: {
    prompt: ShopPromptView;
    onClose: () => void;
    // Resolves to why the answers were refused, or `null` once they are written.
    onSave: (answer: ShopAnswer) => Promise<string | null>;
  } = $props();

  const words = texts.shops;

  // The rows start from the prompt as it is when the dialog opens.
  let rows = $state<AccountRow[]>(untrack(() => accountRows(prompt)));
  let refused = $state<string | null>(null);
  let busy = $state(false);
  // The row whose label page is shown, by its place.
  let shown = $state(0);

  const ready = $derived(canContinue(rows));
  const orders = $derived(rows.reduce((sum, row) => sum + row.orders, 0));

  async function go() {
    busy = true;
    refused = await onSave(shopAnswer(rows));
    busy = false;
  }
</script>

<Dialog title={words.title(orders)} width="60rem">
  <div class="question">
    <QuestionPage at={prompt.shops[shown]?.at ?? prompt.shops[0].at} />
    <div class="answers">
      <p class="intro">{words.intro}</p>
      <ul>
        {#each rows as row, at (row.key)}
          <li class:shown={rows.length > 1 && at === shown} onfocusin={() => (shown = at)}>
            <span class="who">
              <input
                class="shop"
                bind:value={row.shop}
                spellcheck="false"
                aria-label={words.shopOf(row.name)}
                placeholder={words.shop}
              />
              {#if row.shop.trim() !== row.name}<span class="read">{words.read(row.name)}</span>{/if}
            </span>
            <span class="orders">{words.orders(row.orders)}</span>
            <span class="account">
              <select
                value={valueOf(rows, row)}
                aria-label={words.accountOf(row.name)}
                onchange={(event) => (row.choice = choiceOf(row, event.currentTarget.value))}
              >
                <option value="" disabled>{words.choose}</option>
                {#each listOf(rows, row, prompt.accounts) as entry (entry.value)}
                  <option value={entry.value}>{entry.text}</option>
                {/each}
              </select>
              {#if row.choice.kind === "new"}
                <input bind:value={row.choice.name} aria-label={words.newName} placeholder={words.newName} />
              {/if}
            </span>
          </li>
        {/each}
      </ul>
      {#if refused}<p class="refused">{refused}</p>{/if}
      <div class="buttons">
        <span class="grow"></span>
        <button disabled={busy} onclick={onClose}>{texts.findings.close}</button>
        <button class="primary" disabled={!ready || busy} title={ready ? undefined : words.saveWaits} onclick={go}
          >{words.save}</button
        >
      </div>
    </div>
  </div>
</Dialog>

<style>
  /* The label page at the left, as the courier question's. */
  .question {
    display: grid;
    grid-template-columns: minmax(12rem, 16rem) minmax(0, 1fr);
    gap: 1.25rem;
    align-items: start;
  }

  @media (max-width: 700px) {
    .question {
      grid-template-columns: 1fr;
    }
  }

  .answers {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .intro {
    margin: 0 0 0.75rem;
    color: var(--text-muted);
  }

  ul {
    display: flex;
    flex-direction: column;
    margin: 0 0 1rem;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 5rem 13rem;
    align-items: start;
    gap: 0.75rem;
    padding: 0.5rem 0;
    border-top: 1px solid var(--border);
  }

  li:last-child {
    border-bottom: 1px solid var(--border);
  }

  /* The row whose label page is shown, marked as the open line of a list. */
  li.shown {
    margin-inline: -0.5rem;
    padding-inline: 0.5rem;
    background: var(--accent-soft);
    box-shadow: inset 3px 0 0 var(--accent);
  }

  .who {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    min-width: 0;
  }

  /* The shop is what the row is about: bold, as the name stood before it was a box. */
  .shop {
    width: 100%;
    box-sizing: border-box;
    font-weight: 600;
  }

  .read {
    color: var(--text-muted);
    font-size: 0.88rem;
    overflow-wrap: anywhere;
  }

  .orders {
    display: flex;
    align-items: center;
    min-height: 2rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .account {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
  }

  .account select,
  .account input {
    width: 100%;
    box-sizing: border-box;
  }

  .refused {
    margin: 0 0 0.75rem;
    color: var(--danger);
  }

  .buttons {
    display: flex;
    gap: 0.5rem;
  }

  .grow {
    flex: 1;
  }
</style>
