<script lang="ts">
  // Shops (ui/shops.md): how the owner's shops are set up, a tab for each part, as Parse rules: the accounts
  // with their shops, and the separators of item names. Both are in the data folder's `config.toml`, read
  // each time the page opens. The accounts are viewed as a table, their text free to select and copy, or
  // edited (**View** / **Edit** at the right of the tabs): one account's form in the table's place, the list
  // of them beside it to open another in one press, **+ New account** under it. *Item names* is a form of its
  // own. Leaving a form with unsaved changes asks first. Read-only, the tabs and **View** work.
  import { onMount } from "svelte";
  import { accountsList, accountsSave, type Account, type AccountEdit } from "./api/accounts";
  import { itemNameSeparators, setItemNameSeparators } from "./api/itemNames";
  import { askBefore } from "./leaving";
  import { confirmBox } from "./confirm.svelte";
  import { access } from "./readOnly.svelte";
  import { texts } from "../texts";
  import AccountForm from "./AccountForm.svelte";
  import Icon from "./Icon.svelte";
  import PickList, { type PickGroup } from "./PickList.svelte";
  import SeparatorsForm from "./SeparatorsForm.svelte";

  // Something was written: the names on the screen under the page follow.
  let { onSaved }: { onSaved: () => void } = $props();

  type Tab = "accounts" | "item_names";
  type Read = { accounts: Account[]; separators: string[] };
  const words = texts.shopsPage;
  const rulesWords = texts.parseRules;
  const tabs: { tab: Tab; name: string; hint: string }[] = [
    { tab: "accounts", name: words.accounts, hint: words.accountsHint },
    { tab: "item_names", name: words.itemNames, hint: words.itemNamesHint },
  ];
  let open = $state<Tab>("accounts");
  let mode = $state<"view" | "edit">("view");
  // The account whose form is open, by its name as written; `new` for **+ New account**.
  let editing = $state<string | "new" | null>(null);
  let read = $state.raw<Read | null>(null);
  let error = $state<string | null>(null);
  let dirty = $state(false);
  // Counts the forms drawn anew, after **Save**, so they show the file again.
  let drawn = $state(0);
  // The height of the bar of tabs, under which the list beside a form and the table's heads stay.
  let bar = $state(0);

  const accounts = $derived(read?.accounts ?? []);
  const account = $derived(accounts.find((one) => one.name === editing) ?? null);
  const groups = $derived<PickGroup[]>([
    {
      key: "accounts",
      head: null,
      items: accounts.map((one) => ({ key: one.name, name: one.name, off: false })),
      extra: editing === "new" ? { text: words.newOne, open: true } : null,
      onAdd: null,
    },
  ]);

  onMount(() => askBefore(leave));
  onMount(async () => {
    try {
      const [accounts, separators] = await Promise.all([accountsList(), itemNameSeparators()]);
      read = { accounts, separators };
    } catch (e) {
      error = String(e);
    }
  });

  // Whether the form may be left: nothing unsaved, or the owner discards it.
  const leave = async () => !dirty || (await confirmBox.ask(rulesWords.askDiscard));

  const redraw = () => {
    dirty = false;
    drawn += 1;
  };

  const go = async (tab: Tab) => {
    if (tab === open || !(await leave())) return;
    open = tab;
    editing = mode === "edit" && tab === "accounts" ? (accounts[0]?.name ?? "new") : null;
    redraw();
  };

  // **View** or **Edit**; **Edit** opens the first account, or a new one when there is none.
  const setMode = async (to: "view" | "edit") => {
    if (to === mode || !(await leave())) return;
    mode = to;
    editing = to === "edit" ? (accounts[0]?.name ?? "new") : null;
    redraw();
  };

  // An account of the list, or **+ New account**, opened in the form's place.
  const pick = async (key: string | "new") => {
    if (key === editing || !(await leave())) return;
    editing = key;
    redraw();
  };

  // Resolves to why it was not written, for the form.
  const written = async (write: () => Promise<Partial<Read>>): Promise<string | null> => {
    try {
      const now = await write();
      if (read) read = { ...read, ...now };
    } catch (e) {
      return String(e);
    }
    redraw();
    onSaved();
    return null;
  };

  // The account written, its form staying open on it under the name it was saved with.
  const saveAccount = async (edit: AccountEdit) => {
    const why = await written(async () => ({ accounts: await accountsSave([edit], []) }));
    if (why === null) editing = edit.name;
    return why;
  };

  // **Delete**: asked first; the first account opens, or a new one when none is left.
  const deleteAccount = async (name: string) => {
    if (!(await confirmBox.ask(words.askDelete(name)))) return;
    error = await written(async () => ({ accounts: await accountsSave([], [name]) }));
    if (error === null) editing = accounts[0]?.name ?? "new";
  };

  const saveSeparators = (separators: string[]) =>
    written(async () => ({ separators: await setItemNameSeparators(separators) }));
</script>

<div class="page" style:--bar={bar > 0 ? `${bar}px` : null}>
  <div class="top" bind:offsetHeight={bar}>
    <div class="segmented" role="tablist" aria-label={words.title}>
      {#each tabs as { tab, name } (tab)}
        <button role="tab" aria-selected={open === tab} class:chosen={open === tab} onclick={() => go(tab)}>{name}</button>
      {/each}
    </div>
    {#if open === "accounts"}
      <div class="segmented" role="radiogroup" aria-label={rulesWords.mode}>
        <button role="radio" aria-checked={mode === "view"} class:chosen={mode === "view"} onclick={() => setMode("view")}
          >{rulesWords.view}</button
        >
        <button
          role="radio"
          aria-checked={mode === "edit"}
          class:chosen={mode === "edit"}
          disabled={access.readOnly}
          onclick={() => setMode("edit")}>{rulesWords.edit}</button
        >
      </div>
    {/if}
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#if read}
    {#if open === "accounts" && editing !== null}
      <h3>{account?.name ?? words.newOne}</h3>
      <div class="split">
        <PickList label={words.accounts} {groups} open={editing === "new" ? null : editing} addLabel={words.newOne} onPick={pick}>
          {#snippet foot()}
            <button class="ghost" onclick={() => pick("new")}><Icon name="plus" size={16} />{words.newOne}</button>
          {/snippet}
        </PickList>
        {#key `${editing} ${drawn}`}
          <AccountForm
            {account}
            others={accounts.filter((one) => one !== account)}
            bind:dirty
            onSave={saveAccount}
            onLeave={() => void setMode("view")}
          >
            {#snippet left()}
              {#if account !== null}
                {@const name = account.name}
                <button type="button" onclick={() => deleteAccount(name)}>{words.delete}</button>
              {/if}
            {/snippet}
          </AccountForm>
        {/key}
      </div>
    {:else if open === "accounts"}
      <p class="hint">{words.accountsHint}</p>
      <div class="view-table">
        {#if accounts.length === 0}
          <p class="none">{words.none}</p>
        {:else}
          <table>
            <thead>
              <tr><th>{words.accountHead}</th><th>{words.shopsHead}</th></tr>
            </thead>
            <tbody>
              {#each accounts as one (one.name)}
                <tr>
                  <td class="name">{one.name}</td>
                  <td class="wide">
                    {#each one.shops as shop (shop)}<span class="chip">{shop}</span>{:else}<span class="no-chip"
                        >{rulesWords.none}</span
                      >{/each}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    {:else}
      <p class="hint">{words.itemNamesHint}</p>
      {#key drawn}
        <SeparatorsForm separators={read.separators} bind:dirty onSave={saveSeparators} onReset={redraw} />
      {/key}
    {/if}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    min-height: 100%;
  }

  /* The tabs at the left, **View** / **Edit** at the right, kept in view at the top of the page's scroll
     box (whose padding is 1rem var(--overlay-side)) over what scrolls under them, as on Parse rules. */
  .top {
    position: sticky;
    top: -1rem;
    z-index: 3;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    margin: -1rem calc(-1 * var(--overlay-side)) -0.5rem;
    padding: 1rem var(--overlay-side) 0.5rem;
    background: var(--bg);
  }

  /* The form beside the list of every account, as Parse rules' courier form. */
  .split {
    display: grid;
    grid-template-columns: minmax(12rem, 18rem) minmax(0, 1fr);
    align-items: start;
    gap: 1rem;
  }

  .hint,
  .error {
    margin: 0;
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  /* What the form below is open for, in the hint's place. */
  h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
  }
</style>
