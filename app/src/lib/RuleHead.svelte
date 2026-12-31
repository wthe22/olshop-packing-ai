<script lang="ts">
  // The head of the shown rule's card: its switch (in the Sort screen's list of rules or not),
  // **Rename** (the name edited in place) and **Delete**. The only rule that is on keeps its switch
  // on and cannot be deleted; the last rule cannot be deleted either. The screen does the writing
  // and the asking; a refusal of its call is shown in the head.
  import { tick } from "svelte";
  import type { RuleSummary } from "./api/rules";
  import { ruleKept, ruleNameProblem } from "./sortRules";
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import { access } from "./readOnly.svelte";
  import { takeEscape } from "./escape";
  import Switch from "./Switch.svelte";

  let {
    rules,
    current,
    busy,
    onSwitch,
    onRename,
    onDelete,
  }: {
    rules: RuleSummary[];
    current: string;
    busy: boolean;
    onSwitch: (enabled: boolean) => Promise<void>;
    onRename: (name: string) => Promise<void>;
    onDelete: () => Promise<void>;
  } = $props();

  const on = $derived(rules.find((rule) => rule.name === current)?.enabled ?? true);
  // Why the rule can be neither switched off nor deleted.
  const kept = $derived(ruleKept(rules, current));
  const keptWhy = $derived(
    kept === "only-on" ? texts.sortRules.keptOnlyOn : kept === "last" ? texts.sortRules.keptLast : undefined,
  );

  let renaming = $state(false);
  let name = $state("");
  let error = $state<string | null>(null);
  let nameInput = $state<HTMLInputElement>();

  async function startRename() {
    renaming = true;
    name = current;
    error = null;
    await tick();
    nameInput?.select();
  }

  async function rename() {
    const others = rules.map((rule) => rule.name).filter((rule) => rule !== current);
    const problem = ruleNameProblem(name, others);
    if (problem !== null) {
      error = texts.sortRules.ruleNameProblems[problem];
      return;
    }
    await run(async () => {
      if (name.trim() !== current) await onRename(name.trim());
      renaming = false;
    });
  }

  async function run(action: () => Promise<void>) {
    error = null;
    try {
      await action();
    } catch (err) {
      error = String(err);
    }
  }
</script>

<div class="head">
  {#if renaming}
    <input
      class="rename"
      aria-label={texts.sortRules.ruleName}
      bind:this={nameInput}
      bind:value={name}
      onkeydown={(event) => {
        if (event.key === "Enter") rename();
        takeEscape(event, () => (renaming = false));
      }}
    />
    <button class="primary" disabled={busy} onclick={rename}>{texts.sortRules.renameTo}</button>
    <button onclick={() => (renaming = false)}>{texts.sortRules.cancel}</button>
  {:else}
    <Switch
      {on}
      label={texts.sortRules.enabled}
      title={access.readOnly ? startTexts.dayLine : on ? keptWhy : undefined}
      disabled={busy || (on && kept !== null) || access.readOnly}
      onToggle={() => run(() => onSwitch(!on))}
    />
    <span class="state">
      <strong>{on ? texts.sortRules.enabled : texts.sortRules.disabled}</strong>
      {on ? texts.sortRules.offered : texts.sortRules.notOffered}
    </span>
    <span class="grow"></span>
    {#if !access.readOnly}
      <button disabled={busy} onclick={startRename}>{texts.sortRules.rename}</button>
      <button
        disabled={busy || kept !== null}
        title={keptWhy}
        onclick={() => run(onDelete)}>{texts.sortRules.deleteRule}</button
      >
    {/if}
  {/if}
</div>
{#if error}
  <p class="error">{error}</p>
{/if}

<style>
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.6rem;
    padding: 0.55rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
  }

  .state {
    color: var(--text-muted);
  }

  .state strong {
    margin-right: 0.3rem;
    color: var(--text);
  }

  .grow {
    flex: 1;
  }

  .rename {
    width: 16rem;
  }

  .error {
    margin: 0.5rem 1rem;
  }
</style>
