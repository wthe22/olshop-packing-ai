<script lang="ts">
  // The Shops page's *Accounts* tab: a row for each account, its name and its shops typed in place, and
  // **+ New account** under them. **Delete** takes a row off; it is asked about and done at **Save**, with
  // every other change. The page draws it anew after **Save** and **Reset**.
  import { tick, untrack } from "svelte";
  import type { Account, AccountEdit } from "./api/accounts";
  import { ACCOUNT_LIMIT, editsOf, newRow, problemsOf } from "./accountRows";
  import { texts } from "../texts";
  import FormFoot from "./FormFoot.svelte";
  import Icon from "./Icon.svelte";
  import { access } from "./readOnly.svelte";

  let {
    accounts,
    dirty = $bindable(false),
    onSave,
    onReset,
  }: {
    accounts: Account[];
    dirty?: boolean;
    // The error to show, or null when it was written or the owner kept the accounts.
    onSave: (edits: AccountEdit[], deleted: string[]) => Promise<string | null>;
    onReset: () => void;
  } = $props();

  const words = texts.shopsPage;
  let rows = $state(untrack(() => accounts.map((account) => newRow(account))));
  let error = $state<string | null>(null);
  let table = $state<HTMLElement>();
  const problems = $derived(problemsOf(rows));
  const changes = $derived(editsOf(accounts, rows));
  // The first box that is wrong, for the foot: its row may be out of sight.
  const wrong = $derived.by(() => {
    for (const [at, { name, shops }] of problems.entries()) {
      const problem = name ?? shops.find((shop) => shop !== null);
      if (problem) return rows[at].name.trim() === "" ? problem : `${rows[at].name.trim()}: ${problem}`;
    }
    return null;
  });
  $effect(() => {
    dirty = changes.edits.length > 0 || changes.deleted.length > 0;
  });

  // The cursor goes to the box just added: a new account's name, or the last shop of a row.
  const focus = async (row: number, box: "name" | "shop") => {
    await tick();
    const boxes = table?.querySelectorAll(".row")[row]?.querySelectorAll<HTMLInputElement>(`input.${box}`);
    boxes?.[boxes.length - 1]?.focus();
  };

  const addAccount = () => {
    rows.push(newRow());
    void focus(rows.length - 1, "name");
  };

  const addShop = (row: number) => {
    rows[row].shops.push("");
    void focus(row, "shop");
  };

  // The last box stays, empty.
  const removeShop = (row: number, at: number) => {
    if (rows[row].shops.length === 1) rows[row].shops[0] = "";
    else rows[row].shops.splice(at, 1);
  };

  async function save(event: SubmitEvent) {
    event.preventDefault();
    if (dirty && wrong === null) error = await onSave(changes.edits, changes.deleted);
  }
</script>

<form class="form-card" onsubmit={save}>
  <fieldset disabled={access.readOnly} bind:this={table}>
    {#if rows.length > 0}
      <div class="line heads"><span>{words.accountHead}</span><span>{words.shopsHead}</span></div>
    {:else if accounts.length === 0}
      <p class="none">{words.none}</p>
    {/if}
    {#each rows as row, at (row.key)}
      {@const problem = problems[at]}
      <div class="line row">
        <div>
          <input
            class="name"
            bind:value={row.name}
            maxlength={ACCOUNT_LIMIT}
            spellcheck="false"
            aria-invalid={problem.name !== null}
            aria-label={words.accountName}
            placeholder={words.accountName}
          />
          {#if problem.name}
            <p class="wrong">{problem.name}</p>
          {:else if row.was !== null && row.name.trim() !== row.was}
            <p class="renamed">{words.renamed}</p>
          {/if}
        </div>
        <div class="shops">
          {#each row.shops as _, shop (shop)}
            <div class="entry">
              <input
                class="shop"
                bind:value={row.shops[shop]}
                spellcheck="false"
                aria-invalid={problem.shops[shop] !== null}
                aria-label={words.shopName}
                placeholder={words.shopName}
              />
              <button
                type="button"
                class="icon"
                title={words.removeShop}
                aria-label={words.removeShop}
                disabled={row.shops.length === 1 && row.shops[0] === ""}
                onclick={() => removeShop(at, shop)}><Icon name="close" size={16} /></button
              >
              {#if shop === row.shops.length - 1}
                <button type="button" class="ghost" onclick={() => addShop(at)}>{words.addShop}</button>
              {/if}
            </div>
            {#if problem.shops[shop]}<p class="wrong">{problem.shops[shop]}</p>{/if}
          {/each}
        </div>
        <button type="button" class="small" aria-label={words.deleteOne(row.name)} onclick={() => rows.splice(at, 1)}
          >{words.delete}</button
        >
      </div>
    {/each}
    <div class="last"><button type="button" class="ghost" onclick={addAccount}>{words.newAccount}</button></div>
  </fieldset>
  <FormFoot {dirty} {wrong} {error} {onReset} />
</form>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: none;
  }

  .line {
    display: grid;
    grid-template-columns: minmax(9rem, 14.5rem) minmax(0, 1fr) auto;
    column-gap: 1.1rem;
    align-items: start;
    padding: 0.45rem 1rem;
  }

  .row + .row,
  .last {
    border-top: 1px solid var(--border);
  }

  .heads {
    padding-block: 0.4rem;
    border-bottom: 1px solid var(--border);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  /* Clear of the foot, which stays in view, when the cursor goes to a box under it. */
  input {
    scroll-margin-block: 5rem;
  }

  input[aria-invalid="true"] {
    border-color: var(--danger);
  }

  .name {
    width: 100%;
    font-weight: 600;
  }

  .shops {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .entry {
    display: flex;
    align-items: center;
    gap: 0.25rem;
  }

  /* Narrow enough that **+ Add shop** beside the last one leaves every box as wide. */
  .shop {
    flex: 0 1 16rem;
    min-width: 0;
  }

  /* No higher than the box, so the box starts level with the name. */
  .entry button {
    margin-block: -0.25rem;
  }

  .entry .ghost {
    padding-inline: 0.5rem;
    white-space: nowrap;
  }

  /* Halfway down the boxes beside it. */
  .small {
    margin-top: 0.32rem;
    padding: 0.05rem 0.7rem;
    font-size: 0.86rem;
  }

  /* Its words in line with the boxes' left edge. */
  .last {
    padding: 0.35rem 1rem;
  }

  .last .ghost {
    margin-left: -0.5rem;
    padding-inline: 0.5rem;
  }

  .wrong,
  .renamed,
  .none {
    margin: 0.2rem 0 0;
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .shops .wrong {
    margin: -0.15rem 0 0;
  }

  .wrong {
    color: var(--danger);
  }

  .none {
    margin: 0;
    padding: 0.8rem 1rem;
    font-size: inherit;
  }
</style>
