<script lang="ts">
  // The boxes editor: a group is *All of these* (`and`) or *Any of these*
  // (`or`) and holds rows (field · operator · value) and other groups; **not** sits on rows and
  // groups. `onEdit` is called after every change so the caller can recount and re-check.
  import { texts } from "../texts";
  import { conditionFields, numberOperators, textOperators } from "../fields";
  import type { FieldType } from "../fields";
  import type { Courier } from "./api/couriers";
  import {
    IS_EMPTY,
    accountValue,
    courierValue,
    fieldType,
    newGroup,
    newRow,
    type UiGroup,
    type UiRow,
    type UiTree,
  } from "./conditions";

  let {
    tree,
    fields = conditionFields,
    couriers = [],
    accounts = [],
    onEdit,
  }: {
    tree: UiTree;
    // The field list to offer: every field of the rules, or a subset.
    //
    fields?: { value: string; label: string; type: FieldType }[];
    // *Courier equals* picks one of these by name and stores its code; *contains* and *starts with*
    // take typed text, which a filter compares with the names.
    couriers?: Courier[];
    // *Account equals* picks one of these names; with none (the Sort rules screen) it is typed
    // text like the other operators.
    accounts?: string[];
    onEdit: () => void;
  } = $props();

  const operatorsFor = (field: string) =>
    fieldType(field) === "text" ? textOperators(field) : numberOperators;
  const valueType = (field: string) => (fieldType(field) === "number" ? "number" : "text");

  function addRow(group: UiGroup) {
    group.children.push(newRow());
    onEdit();
  }

  function addGroup(group: UiGroup) {
    group.children.push(newGroup());
    onEdit();
  }

  function removeChild(group: UiGroup, index: number) {
    group.children.splice(index, 1);
    onEdit();
  }

  const picksCourier = (row: UiRow) =>
    row.field === "courier" && row.operator === "equals" && couriers.length > 0;

  const picksAccount = (row: UiRow) =>
    row.field === "account" && row.operator === "equals" && accounts.length > 0;

  function setField(row: UiRow, field: string) {
    row.field = field;
    row.operator = field === "courier" ? "equals" : fieldType(field) === "text" ? "contains" : "=";
    row.value = field === "courier" ? (couriers[0]?.code ?? "") : "";
    onEdit();
  }

  // On the Courier field the value follows the switch between a picked courier and typed text.
  function setOperator(row: UiRow, operator: string) {
    if (row.field === "courier") {
      row.value = courierValue(row.value, row.operator, operator, couriers);
    } else if (row.field === "account") {
      row.value = accountValue(row.value, operator, accounts);
    }
    row.operator = operator;
    onEdit();
  }
</script>

{#snippet groupBox(group: UiGroup, root: boolean, parent: UiGroup | null, index: number)}
  <div class="group" class:root>
    <div class="group-head">
      <select
        value={group.groupKind}
        onchange={(event) => {
          group.groupKind = event.currentTarget.value === "any" ? "any" : "all";
          onEdit();
        }}
      >
        <option value="all">{texts.sortRules.allOf}</option>
        <option value="any">{texts.sortRules.anyOf}</option>
      </select>
      <label class="not">
        <input
          type="checkbox"
          checked={group.not}
          onchange={(event) => {
            group.not = event.currentTarget.checked;
            onEdit();
          }}
        />
        {texts.sortRules.not}
      </label>
      {#if !root && parent}
        <span class="grow"></span>
        <button class="remove" onclick={() => removeChild(parent, index)}
          >{texts.sortRules.removeBox}</button
        >
      {/if}
    </div>

    {#each group.children as child, i (child)}
      {#if child.kind === "row"}
        {@render rowBox(child, group, i)}
      {:else}
        {@render groupBox(child, false, group, i)}
      {/if}
    {/each}

    <div class="group-foot">
      <button onclick={() => addRow(group)}>{texts.sortRules.addCondition}</button>
      <button onclick={() => addGroup(group)}>{texts.sortRules.addBox}</button>
    </div>
  </div>
{/snippet}

{#snippet rowBox(row: UiRow, parent: UiGroup, index: number)}
  <div class="row">
    <select value={row.field} onchange={(event) => setField(row, event.currentTarget.value)}>
      {#each fields as field (field.value)}
        <option value={field.value}>{field.label}</option>
      {/each}
    </select>
    <select class="operator" value={row.operator} onchange={(event) => setOperator(row, event.currentTarget.value)}>
      {#each operatorsFor(row.field) as op (op.value)}
        <option value={op.value}>{op.label}</option>
      {/each}
    </select>
    {#if row.operator === IS_EMPTY}
      <span class="value"></span>
    {:else if picksCourier(row)}
      <select
        class="value"
        value={row.value}
        onchange={(event) => {
          row.value = event.currentTarget.value;
          onEdit();
        }}
      >
        {#each couriers as courier (courier.code)}
          <option value={courier.code}>{courier.name}</option>
        {/each}
      </select>
    {:else if picksAccount(row)}
      <select
        class="value"
        value={row.value}
        onchange={(event) => {
          row.value = event.currentTarget.value;
          onEdit();
        }}
      >
        {#each accounts as account (account)}
          <option value={account}>{account}</option>
        {/each}
      </select>
    {:else}
      <input
        class="value"
        type={valueType(row.field)}
        value={row.value}
        placeholder={fieldType(row.field) === "time" ? "yyyy-mm-dd" : ""}
        oninput={(event) => {
          row.value = event.currentTarget.value;
          onEdit();
        }}
      />
    {/if}
    <label class="not">
      <input
        type="checkbox"
        checked={row.not}
        onchange={(event) => {
          row.not = event.currentTarget.checked;
          onEdit();
        }}
      />
      {texts.sortRules.not}
    </label>
    <button class="remove" title={texts.sortRules.removeCondition} onclick={() => removeChild(parent, index)}
      >×</button
    >
  </div>
{/snippet}

<div class="boxes">
  {@render groupBox(tree.root, true, null, 0)}
</div>

<style>
  .boxes {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .group {
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 0.35rem 0.5rem;
    background: var(--surface-2);
  }

  .group.root {
    background: var(--surface);
  }

  .group-head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-bottom: 0.3rem;
  }

  .group-foot {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.3rem;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    margin: 0.2rem 0;
  }

  /* One width, so the values of the rows stand under one another. */
  .row .operator {
    width: 7.5rem;
  }

  .row .value {
    flex: 1;
    min-width: 8rem;
  }

  .not {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.85rem;
    color: var(--text-muted);
  }

  .grow {
    flex: 1;
  }

  button.remove {
    padding: 0.05rem 0.45rem;
  }

  select,
  input {
    font: inherit;
  }
</style>
