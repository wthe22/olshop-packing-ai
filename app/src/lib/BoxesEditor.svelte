<script lang="ts">
  // The boxes editor: a box says *All of these* (`and`), *Any of these* (`or`), or the opposite of
  // either, and holds rows (field · operator · value) and other boxes. A box of items is about one and
  // the same item: it says *Every item*, *At least one item* or their opposites first, everything in it
  // offers an item's fields only, and how its parts are joined is asked once there are two. The outer
  // box has no frame of its own. `onEdit` is called after every change so the caller can recount and
  // re-check.
  import { tick } from "svelte";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";
  import { conditionFields, numberOperators, textOperators, type ConditionField } from "../fields";
  import type { Courier } from "./api/couriers";
  import {
    IS_EMPTY,
    accountValue,
    courierValue,
    fieldType,
    newBox,
    newItemsBox,
    newRow,
    removePart,
    type UiGroup,
    type UiRow,
    type UiTree,
  } from "./conditions";

  let {
    tree,
    couriers = [],
    accounts = [],
    itemBoxes = false,
    onEdit,
  }: {
    tree: UiTree;
    // *Courier equals* picks one of these by name and stores its code; *contains* and *starts with*
    // take typed text, which a filter compares with the names.
    couriers?: Courier[];
    // *Account equals* picks one of these names; with none it is typed text like the other operators.
    accounts?: string[];
    // Whether a box of items can be added.
    itemBoxes?: boolean;
    onEdit: () => void;
  } = $props();

  const itemFields = conditionFields.filter((field) => field.item);

  const operatorsFor = (field: string) =>
    fieldType(field) === "text" ? textOperators(field) : numberOperators;
  const valueType = (field: string) => (fieldType(field) === "number" ? "number" : "text");

  // An answer of a list that is turned around by `not`, as one value of the list, and back.
  const saidOf = (not: boolean, word: string) => (not ? `not ${word}` : word);
  const unsaid = (value: string) => ({ not: value.startsWith("not "), word: value.replace(/^not /, "") });

  const words = texts.sortRules;
  const boxChoices = [
    { value: "all", label: words.allOf },
    { value: "any", label: words.anyOf },
    { value: "not any", label: words.noneOf },
    { value: "not all", label: words.notAllOf },
  ];
  const itemChoices = [
    { value: "all", label: words.everyItem },
    { value: "any", label: words.anyItem },
    { value: "not any", label: words.noItem },
    { value: "not all", label: words.notEveryItem },
  ];
  const matchChoices = [
    { value: "all", label: words.matchesAll },
    { value: "any", label: words.matchesAny },
  ];

  // The new part comes last in its box, out of view in a long filter: the cursor goes to its value.
  async function add(button: HTMLElement, group: UiGroup, part: UiRow | UiGroup) {
    const box = button.closest("[data-box]");
    group.children.push(part);
    onEdit();
    await tick();
    [...(box?.querySelectorAll<HTMLElement>(".value") ?? [])].at(-1)?.focus();
  }

  function remove(part: UiRow | UiGroup) {
    removePart(tree.root, part);
    onEdit();
  }

  // What *equals* picks from on the Courier and Account fields; null where the value is typed.
  function picks(row: UiRow): { value: string; label: string }[] | null {
    if (row.operator !== "==") return null;
    if (row.field === "courier" && couriers.length > 0) {
      return couriers.map(({ code, name }) => ({ value: code, label: name }));
    }
    if (row.field === "account" && accounts.length > 0) {
      // A filter may name an account deleted since: shown as it is.
      const names = accounts.includes(row.value) ? accounts : [row.value, ...accounts];
      return names.map((name) => ({ value: name, label: name }));
    }
    return null;
  }

  function setField(row: UiRow, field: string) {
    row.field = field;
    row.not = false;
    row.operator = field !== "courier" && fieldType(field) === "text" ? "contains" : "==";
    row.value = field === "courier" ? (couriers[0]?.code ?? "") : "";
    onEdit();
  }

  // On the Courier field the value follows the switch between a picked courier and typed text.
  function setOperator(row: UiRow, said: string) {
    const { not, word: operator } = unsaid(said);
    if (row.field === "courier") {
      row.value = courierValue(row.value, row.operator, operator, couriers);
    } else if (row.field === "account") {
      row.value = accountValue(row.value, operator, accounts);
    }
    row.operator = operator;
    row.not = not;
    onEdit();
  }
</script>

<!-- What a box says first: one list, each of its answers with the opposite. -->
{#snippet choice(place: "first" | "second", said: string, answers: { value: string; label: string }[], onPick: (not: boolean, answer: string) => void)}
  <select
    class={place}
    value={said}
    onchange={(event) => {
      const { not, word } = unsaid(event.currentTarget.value);
      onPick(not, word);
      onEdit();
    }}
  >
    {#each answers as answer (answer.value)}
      <option value={answer.value}>{answer.label}</option>
    {/each}
  </select>
{/snippet}

{#snippet removeButton(part: UiRow | UiGroup)}
  <button
    class="icon"
    title={texts.sortRules.remove}
    aria-label={texts.sortRules.remove}
    onclick={() => remove(part)}><Icon name="close" size={16} /></button
  >
{/snippet}

{#snippet addButton(group: UiGroup, label: string, added: () => UiRow | UiGroup)}
  <button class="ghost" onclick={(event) => add(event.currentTarget, group, added())}
    ><Icon name="plus" size={14} />{label}</button
  >
{/snippet}

<!-- A box's own line: what it says of its parts, and what can be added to it. -->
{#snippet head(group: UiGroup, inItems: boolean)}
  {#if group.items === null}
    {@render choice("first", saidOf(group.not, group.groupKind), boxChoices, (not, kind) => {
      group.not = not;
      group.groupKind = kind === "any" ? "any" : "all";
    })}
  {:else}
    {@render choice("first", saidOf(group.not, group.items), itemChoices, (not, items) => {
      group.not = not;
      group.items = items === "any" ? "any" : "all";
    })}
    {#if group.children.length > 1}
      {@render choice("second", group.groupKind, matchChoices, (_, kind) => {
        group.groupKind = kind === "any" ? "any" : "all";
      })}
    {/if}
  {/if}
  <span class="add">
    {@render addButton(group, texts.sortRules.addCondition, newRow)}
    {@render addButton(group, texts.sortRules.addBox, newBox)}
    {#if itemBoxes && !inItems}
      {@render addButton(group, texts.sortRules.addItemsBox, newItemsBox)}
    {/if}
  </span>
{/snippet}

{#snippet children(group: UiGroup, inItems: boolean, depth: number)}
  {#each group.children as child (child)}
    {#if child.kind === "row"}
      {@render rowBox(child, inItems ? itemFields : conditionFields)}
    {:else}
      {@render groupBox(child, inItems || child.items !== null, depth)}
    {/if}
  {/each}
{/snippet}

{#snippet groupBox(group: UiGroup, inItems: boolean, depth: number)}
  <div class="group" class:deeper={depth % 2 === 1} data-box>
    <div class="head">
      {@render head(group, inItems)}
      {@render removeButton(group)}
    </div>
    {@render children(group, inItems, depth + 1)}
  </div>
{/snippet}

{#snippet rowBox(row: UiRow, fields: ConditionField[])}
  <div class="row">
    <select class="first" value={row.field} onchange={(event) => setField(row, event.currentTarget.value)}>
      {#each fields as field (field.value)}
        <option value={field.value}>{field.label}</option>
      {/each}
    </select>
    <select class="second" value={saidOf(row.not, row.operator)} onchange={(event) => setOperator(row, event.currentTarget.value)}>
      {#each operatorsFor(row.field) as op (op.value)}
        <option value={op.value}>{op.label}</option>
      {/each}
    </select>
    {#if picks(row)}
      <select
        class="value"
        value={row.value}
        onchange={(event) => {
          row.value = event.currentTarget.value;
          onEdit();
        }}
      >
        {#each picks(row) as pick (pick.value)}
          <option value={pick.value}>{pick.label}</option>
        {/each}
      </select>
    {:else if row.operator !== IS_EMPTY}
      <input
        class="value {fieldType(row.field)}"
        type={valueType(row.field)}
        value={row.value}
        placeholder={fieldType(row.field) === "time" ? "yyyy-mm-dd" : ""}
        oninput={(event) => {
          row.value = event.currentTarget.value;
          onEdit();
        }}
      />
    {/if}
    {@render removeButton(row)}
  </div>
{/snippet}

<div class="boxes" data-box>
  <div class="head">{@render head(tree.root, false)}</div>
  {@render children(tree.root, false, 0)}
</div>

<style>
  .boxes {
    --first: 10.25rem;
    --second: 12rem;
    --value: 18rem;
    --line: calc(var(--first) + var(--second) + var(--value) + 3.5rem);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.35rem;
  }

  /* A box inside the filter: its frame and shade say how far its head reaches. Every second one is
     light again, so a box in a box stands out from it. */
  .group {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 0.35rem;
    max-width: 100%;
    padding: 0.5rem 0.75rem 0.4rem;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: var(--panel-bg);
  }

  .group.deeper {
    background: var(--surface);
  }

  /* A box's line and its rows are of one width, so each × stands in one column. */
  .head,
  .row {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    width: var(--line);
    max-width: 100%;
  }

  .head .icon,
  .row .icon {
    margin-left: auto;
  }

  .add {
    display: flex;
  }

  .add button {
    padding: 0.2rem 0.5rem;
  }

  /* One width each, so the lists and the values of the lines stand under one another. */
  .first {
    flex: none;
    width: var(--first);
  }

  .second {
    flex: none;
    width: var(--second);
  }

  /* What the filter looks for: seen before the lists and buttons around it. */
  .row .value {
    flex: 0 1 var(--value);
    min-width: 6rem;
    font-weight: 600;
    /* Clear of the screen's foot when the cursor is put here. */
    scroll-margin-block: 5rem;
  }

  .row .value.number {
    flex-basis: 6rem;
  }

  .row .value.time {
    flex-basis: 8rem;
  }

  select,
  input {
    font-family: inherit;
    font-size: inherit;
  }
</style>
