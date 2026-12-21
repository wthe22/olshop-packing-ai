<script lang="ts">
  // Shops (ui/shops.md): how the owner's shops are set up, a tab for each part, as Parse rules: the accounts
  // with their shops, and the separators of item names. Both are in the data folder's `config.toml`, read
  // each time the page opens. Each tab is a form of its own; leaving one with unsaved changes asks first.
  import { onMount } from "svelte";
  import { accountsList, accountsSave, type Account, type AccountEdit } from "./api/accounts";
  import { itemNameSeparators, setItemNameSeparators } from "./api/itemNames";
  import { confirmBox } from "./confirm.svelte";
  import { texts } from "../texts";
  import AccountsForm from "./AccountsForm.svelte";
  import SeparatorsForm from "./SeparatorsForm.svelte";

  // Something was written: the names on the screen under the page follow.
  let { onSaved }: { onSaved: () => void } = $props();

  type Tab = "accounts" | "item_names";
  type Read = { accounts: Account[]; separators: string[] };
  const words = texts.shopsPage;
  const tabs: { tab: Tab; name: string; hint: string }[] = [
    { tab: "accounts", name: words.accounts, hint: words.accountsHint },
    { tab: "item_names", name: words.itemNames, hint: words.itemNamesHint },
  ];
  let open = $state<Tab>("accounts");
  let read = $state.raw<Read | null>(null);
  let error = $state<string | null>(null);
  let dirty = $state(false);
  // Counts the forms drawn anew, after **Save** or **Reset**, so they show the file again.
  let drawn = $state(0);

  onMount(async () => {
    try {
      const [accounts, separators] = await Promise.all([accountsList(), itemNameSeparators()]);
      read = { accounts, separators };
    } catch (e) {
      error = String(e);
    }
  });

  const redraw = () => {
    dirty = false;
    drawn += 1;
  };

  const go = async (tab: Tab) => {
    if (tab === open || (dirty && !(await confirmBox.ask(texts.parseRules.askDiscard)))) return;
    open = tab;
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

  const saveAccounts = async (edits: AccountEdit[], deleted: string[]) => {
    if (deleted.length > 0 && !(await confirmBox.ask(words.askDelete(deleted)))) return null;
    return written(async () => ({ accounts: await accountsSave(edits, deleted) }));
  };

  const saveSeparators = (separators: string[]) =>
    written(async () => ({ separators: await setItemNameSeparators(separators) }));
</script>

<div class="page">
  <div class="segmented" role="tablist" aria-label={words.title}>
    {#each tabs as { tab, name } (tab)}
      <button role="tab" aria-selected={open === tab} class:chosen={open === tab} onclick={() => go(tab)}>{name}</button>
    {/each}
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#if read}
    <p class="hint">{tabs.find(({ tab }) => tab === open)?.hint}</p>
    {#key drawn}
      {#if open === "accounts"}
        <AccountsForm accounts={read.accounts} bind:dirty onSave={saveAccounts} onReset={redraw} />
      {:else}
        <SeparatorsForm separators={read.separators} bind:dirty onSave={saveSeparators} onReset={redraw} />
      {/if}
    {/key}
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .segmented {
    align-self: flex-start;
  }

  .hint,
  .error {
    margin: 0;
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.9rem;
  }
</style>
