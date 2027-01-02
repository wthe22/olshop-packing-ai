<script lang="ts">
  // Sort rules: edit the sort rules of `config.toml` without typing the filter
  // language. A tab per rule; the rule shown is one card, its head the rule's switch (in the Sort
  // screen's list or not), **Rename** and **Delete**, then its label order, its rows the label groups —
  // a code, a name and a filter built from boxes (or typed as text), with the count it takes in the
  // open batch, and a label order of its own or the rule's. *Save* writes the file, keeping its
  // comments and every filter that was not changed; the open batch's plan then follows the file.
  import { onMount } from "svelte";
  import { askBefore, leaveUnsaved } from "./leaving";
  import { confirmBox } from "./confirm.svelte";
  import * as api from "./api/rules";
  import { accountsList, NO_ACCOUNT } from "./api/accounts";
  import type { Courier } from "./api/couriers";
  import { openingRule } from "./sortRules";
  import { texts } from "../texts";
  import GroupRow from "./GroupRow.svelte";
  import Icon from "./Icon.svelte";
  import LabelOrderEditor from "./LabelOrderEditor.svelte";
  import RulesFileText from "./RulesFileText.svelte";
  import RuleBar from "./RuleBar.svelte";
  import RuleHead from "./RuleHead.svelte";
  import { boxesToFilter, moveOff, type GroupEntry } from "./groupEntry";
  import { fromRustTree, newTree } from "./conditions";
  import { unconfigured } from "./unconfigured";
  import { access } from "./readOnly.svelte";
  import { rested } from "./rested";

  let {
    draftBatch,
    onClose,
    onSaved,
  }: {
    // The batch being prepared, for the count each group takes; `null` when no draft is open.
    draftBatch: number | null;
    onClose: () => void;
    // The file was written: the open batch's plan follows it.
    onSaved: () => void;
  } = $props();

  let entries = $state<GroupEntry[]>([]);
  // The label order of the groups without one of their own.
  let ruleOrder = $state<api.SortKey[]>([]);
  let rules = $state<api.RuleSummary[]>([]);
  let lastUsed = $state<string | null>(null);
  let current = $state("");
  let couriers = $state<Courier[]>([]);
  let accounts = $state<string[]>([]);
  let generalError = $state<string | null>(null);
  let loadError = $state<string | null>(null);
  let busy = $state(false);
  // The card as last loaded or saved, to tell an unsaved change; none before the first load.
  let saved = $state("");

  const noGroups = $derived(unconfigured(entries));

  // *Edit file as text*.
  let fileMode = $state(false);
  let fileText = $state("");
  // The text as the file holds it, to tell an unsaved change.
  let savedText = $state("");
  let fileError = $state<string | null>(null);

  // What is shown, the card or the file's text, differs from the file.
  const dirty = $derived(
    fileMode ? fileText !== savedText : saved !== "" && JSON.stringify(payload()) !== saved,
  );

  const canSave = $derived(
    entries.length > 0 && generalError === null && entries.every((entry) => entry.error === ""),
  );

  // Why **Save** cannot be pressed: nothing to save, or a mistake, in red over the groups, in one or under the text.
  const saveOff = $derived.by(() => {
    if (!dirty) return texts.parseRules.nothingChanged;
    const mistake = fileMode ? !!fileError : entries.length > 0 && !canSave;
    return mistake ? texts.sortRules.fixMistake : undefined;
  });

  onMount(() => load(null));
  onMount(() => askBefore(mayLeave));

  // The rules of the file with their switches, the rule used last, the file's text and the
  // couriers; the accounts; the open draft's rule and the preselected one for the first rule to show.
  async function loadList() {
    const [view, preselect, listed] = await Promise.all([api.rulesList(), api.sortRules(), accountsList()]);
    rules = view.rules;
    lastUsed = preselect.last_used;
    couriers = view.couriers;
    accounts = [...listed.map((account) => account.name), NO_ACCOUNT];
    fileText = savedText = view.text;
    return { view, preselect };
  }

  // The rules, then the rule to show: `rule`, else the open batch's rule, else the one the next
  // batch preselects.
  async function load(rule: string | null) {
    busy = true;
    loadError = null;
    fileMode = false;
    try {
      const { view, preselect } = await loadList();
      const names = view.rules.map((summary) => summary.name);
      current = rule ?? openingRule(names, view.draft_rule, preselect.preselected);
      await loadRule();
    } catch (err) {
      loadError = String(err);
    }
    busy = false;
  }

  async function loadRule() {
    const card = await api.rulesLoad(current);
    const list: GroupEntry[] = [];
    for (const group of card.groups) {
      const entry: GroupEntry = {
        code: group.code,
        name: group.name,
        filter: group.filter,
        origin: group.origin,
        labelOrder: group.label_order,
        mode: "boxes",
        tree: newTree(),
        text: group.filter ?? "",
        error: "",
        boxesError: "",
        count: null,
      };
      if (group.filter !== null) {
        try {
          entry.tree = fromRustTree(await api.filterToTree(group.filter));
        } catch (err) {
          entry.mode = "text";
          entry.error = String(err);
        }
      }
      list.push(entry);
    }
    entries = list;
    ruleOrder = card.label_order;
    saved = JSON.stringify(payload());
    await refresh();
  }

  function payload(): api.RuleCardInput {
    const groups = entries.map((entry) => ({
      code: entry.code,
      name: entry.name,
      filter: entry.filter,
      label_order: entry.labelOrder,
      origin: entry.origin,
    }));
    return { label_order: ruleOrder, groups };
  }

  // Recount and re-check every group; only the newest check's answer is shown.
  let checks = 0;
  const typed = rested(refresh);
  async function refresh() {
    typed.stop();
    const mine = ++checks;
    if (entries.length === 0) {
      generalError = null;
      return;
    }
    try {
      const check = await api.rulesCheck(current, payload());
      if (mine !== checks) return;
      generalError = check.general ?? null;
      entries.forEach((entry, index) => {
        entry.error = entry.boxesError || (check.errors[index] ?? "");
        entry.count = check.counts ? (check.counts[index] ?? 0) : null;
      });
    } catch (err) {
      if (mine === checks) generalError = String(err);
    }
  }

  // Leaving the rule or the text shown loses its unsaved changes: asked first.
  async function mayLeave(): Promise<boolean> {
    if (!dirty) return true;
    return fileMode
      ? leaveUnsaved({ ready: () => !fileError && !busy, save: saveFile }, texts.sortRules.theFile)
      : leaveUnsaved({ ready: () => canSave && !busy, save }, texts.sortRules.theRule(current));
  }

  async function select(rule: string) {
    if (await mayLeave()) await load(rule);
  }

  async function createRule(name: string, copy: boolean): Promise<boolean> {
    if (!(await mayLeave())) return false;
    await api.ruleNew(name, copy ? current : null);
    onSaved();
    await load(name);
    return true;
  }

  // The switch and the rename change no group, so the groups being edited stay as they are.
  async function switchRule(enabled: boolean) {
    await api.ruleEnable(current, enabled);
    await loadList();
  }

  async function renameRule(name: string) {
    await api.ruleRename(current, name);
    onSaved();
    current = name;
    await loadList();
  }

  async function deleteRule() {
    if (!(await confirmBox.ask(texts.sortRules.askDeleteRule(current)))) return;
    await api.ruleDelete(current);
    onSaved();
    await load(rules.find((rule) => rule.name !== current)?.name ?? null);
  }

  function addGroup() {
    const at = Math.max(0, entries.length - 1); // above the last group, which takes the rest
    const entry: GroupEntry = {
      code: "X",
      name: "",
      filter: "",
      origin: null,
      labelOrder: null,
      mode: "boxes",
      tree: newTree(),
      text: "",
      error: "",
      boxesError: "",
      count: null,
    };
    entries.splice(at, 0, entry);
    onBoxes(entry); // no condition is an error ("Add a condition.") until a row is added
  }

  async function onBoxes(entry: GroupEntry) {
    if (await boxesToFilter(entry)) await refresh();
  }

  // A row changed, most often by a letter typed: the check under way is out of date at once.
  function onRow() {
    checks += 1;
    typed.soon();
  }

  async function removeGroup(index: number) {
    if (!(await confirmBox.ask(texts.sortRules.askDelete(entries[index].code, entries[index].name)))) return;
    entries.splice(index, 1);
    refresh();
  }

  function move(index: number, delta: number) {
    const to = index + delta;
    if (to < 0 || to >= entries.length) return;
    const [entry] = entries.splice(index, 1);
    entries.splice(to, 0, entry);
    refresh();
  }

  // Whether the groups were written.
  async function save(): Promise<boolean> {
    busy = true;
    let written = false;
    try {
      await api.rulesSave(current, payload());
      written = true;
      onSaved();
      await load(current);
    } catch (err) {
      generalError = String(err);
    }
    busy = false;
    return written;
  }

  // The text saved is the whole file, so the card's own changes are saved or let go before.
  async function editFile() {
    if (!(await mayLeave())) return;
    if (dirty) await load(current);
    fileError = null;
    fileMode = loadError === null;
  }

  // **Cancel** on the card, as the × of the screen.
  async function cancel() {
    if (await mayLeave()) onClose();
  }

  async function closeFile() {
    if (!(await mayLeave())) return;
    fileText = savedText;
    fileMode = false;
  }

  // The text as typed, checked; the answer about an older text is dropped.
  const typedFile = rested(checkFile);
  async function checkFile() {
    const text = fileText;
    let problem: string | null = null;
    try {
      await api.rulesCheckText(text);
    } catch (err) {
      problem = String(err);
    }
    if (text === fileText) fileError = problem;
  }

  // Whether the text was written.
  async function saveFile(): Promise<boolean> {
    busy = true;
    let written = false;
    try {
      await api.rulesSaveText(fileText);
      written = true;
      onSaved();
      await load(current);
    } catch (err) {
      fileError = String(err);
    }
    busy = false;
    return written;
  }
</script>

<div class="rules">
  <RuleBar {rules} {lastUsed} {current} {busy} onSelect={select} onCreate={createRule} />

  {#if loadError}
    <p class="error">{loadError}</p>
  {/if}

  {#if fileMode}
    <RulesFileText
      text={fileText}
      error={fileError}
      onText={(value) => {
        fileText = value;
        typedFile.soon();
      }}
    />
  {:else}
    <section class="card">
      <RuleHead
        {rules}
        {current}
        {busy}
        onSwitch={switchRule}
        onRename={renameRule}
        onDelete={deleteRule}
      />

      <div class="label-order" inert={access.readOnly}>
        <div class="columns">
          <span class="column">{texts.labelOrder.head}</span>
        </div>
        <LabelOrderEditor keys={ruleOrder} onChange={(keys) => (ruleOrder = keys)} />
      </div>

      <div class="columns">
        <span class="column">{texts.sortRules.groups}</span>
        <span class="hint">{texts.sortRules.hint}</span>
        <span class="grow"></span>
        {#if draftBatch !== null}
          <span class="column count">{texts.sortRules.inBatchHead(draftBatch)}</span>
        {/if}
      </div>

      {#if noGroups}
        <p class="note">{texts.noGroups}</p>
      {/if}
      {#if generalError}
        <p class="error">{generalError}</p>
      {/if}

      <div class="groups" inert={access.readOnly}>
        {#each entries as entry, index (entry)}
          <GroupRow
            {entry}
            {draftBatch}
            {couriers}
            {accounts}
            {ruleOrder}
            upOff={moveOff(entries, index, -1)}
            downOff={moveOff(entries, index, 1)}
            last={index === entries.length - 1}
            onChange={onRow}
            onMove={(delta) => move(index, delta)}
            onRemove={() => removeGroup(index)}
          />
        {/each}
      </div>

      {#if !access.readOnly}
        <div class="card-foot">
          <button class="ghost" onclick={addGroup}
            ><Icon name="plus" size={16} />{texts.sortRules.addGroup}</button
          >
        </div>
      {/if}
    </section>
  {/if}

  <span class="spacer"></span>
  <footer class="foot">
    {#if fileMode}
      <span class="grow"></span>
      {#if dirty}
        <span class="unsaved">{texts.sortRules.unsaved}</span>
      {/if}
      <button onclick={closeFile}>{texts.sortRules.cancel}</button>
      <button class="primary" title={saveOff} disabled={!!fileError || !dirty || busy} onclick={saveFile}
        >{texts.sortRules.save}</button
      >
    {:else}
      {#if !access.readOnly}
        <button class="ghost" onclick={editFile}
          >{texts.sortRules.editFile}</button
        >
      {/if}
      <span class="grow"></span>
      {#if dirty}
        <span class="unsaved">{texts.sortRules.unsaved}</span>
      {/if}
      <button onclick={cancel}>{texts.sortRules.cancel}</button>
      {#if !access.readOnly}
        <button class="primary" title={saveOff} disabled={!canSave || !dirty || busy} onclick={save}
          >{texts.sortRules.save}</button
        >
      {/if}
    {/if}
  </footer>
</div>

<style>
  /* The group rows as the card's own children; read-only, they take no input. */
  .groups {
    display: contents;
  }

  /* The foot stays at the bottom of the screen, and in view while the groups scroll. */
  .rules {
    display: flex;
    flex-direction: column;
    min-height: 100%;
    --count-width: 6.5rem;
  }

  .card {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  /* As the Plan screen's table head: the words in small capitals. */
  .columns {
    display: flex;
    align-items: baseline;
    gap: 0.5rem;
    padding: 0.45rem 1rem;
  }

  .column {
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .column.count {
    flex: none;
    width: var(--count-width);
    text-align: right;
  }

  .hint {
    margin-left: 0.25rem;
    color: var(--text-faint);
    font-size: 0.88rem;
  }

  .grow {
    flex: 1;
  }

  .note {
    margin: 0;
    padding: 0.6rem 1rem;
    border-top: 1px solid var(--border-soft);
    color: var(--text-muted);
    font-weight: 600;
  }

  .card .error {
    margin: 0.6rem 1rem;
  }

  /* The rule's label order, over its groups: its head as the groups' column head. */
  .label-order {
    padding: 0 1rem 0.7rem;
    border-bottom: 1px solid var(--border-soft);
  }

  .label-order .columns {
    padding: 0.45rem 0 0.4rem;
  }

  .card-foot {
    padding: 0.4rem 0.6rem;
    border-top: 1px solid var(--border-soft);
    background: var(--surface-2);
  }

  .foot {
    position: sticky;
    bottom: -1rem;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin: 0 0 -1rem;
    padding: 0.65rem 0;
    border-top: 1px solid var(--border);
    background: var(--header-bg);
    /* Over the line of pixels a scaled screen leaves between the foot and the panel's edge. */
    box-shadow: 0 3px 0 var(--header-bg);
  }

  .spacer {
    flex: 1 0 1rem;
  }

  .unsaved {
    margin-right: 0.5rem;
    color: var(--warn);
    font-size: 0.9rem;
  }
</style>
