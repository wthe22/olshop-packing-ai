<script module lang="ts">
  // One line of the list: what pressing it opens.
  export interface PickItem {
    key: string;
    name: string;
    off: boolean;
    // Before the name, in a column of its own (a group PDF's `2-A`).
    code?: string;
    // At the line's right end, after the count, whether it is done (a group PDF marked printed), or in a word
    // how far it is (*Sent*); its words on hover.
    mark?: { done: boolean; word?: string; title: string };
    // At the line's right end, the numbers of a list under each other (a PDF's pages).
    count?: number;
  }

  // A group of lines under a bold head (a courier over its profiles), or with no head (the couriers).
  export interface PickGroup {
    key: string;
    head: string | null;
    items: PickItem[];
    // The line after its items: a new one being made, marked as open, or why there is none.
    extra: { text: string; open: boolean } | null;
    // The head's **+**: a new one in this group.
    onAdd: (() => void) | null;
    // Set apart from the groups above by a rule, when there are any: not one of them (*Not couriers*).
    apart?: boolean;
    // What its lines' counts are of, over them: said once, by the first group.
    counted?: string;
    // What their marks say, over them, likewise.
    marked?: string;
  }
</script>

<script lang="ts">
  // Beside a form on Parse rules (parse-rules.md): every courier, or every courier with its label
  // profiles under it, the one open marked and kept in view. Pressing another opens it in the form's
  // place; the page asks first while the form has unsaved changes. A group's head has a **+** at its
  // right. It stays in view while the page scrolls, no taller than the page's room, scrolling on its own.
  import type { Snippet } from "svelte";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";

  let {
    label,
    groups,
    open,
    addLabel,
    readOnly = false,
    onPick,
    foot,
  }: {
    label: string;
    groups: PickGroup[];
    // The key of the line open; null while a new one is (its group's `extra`).
    open: string | null;
    // The **+**'s tooltip.
    addLabel: string;
    readOnly?: boolean;
    onPick: (key: string) => void;
    // Under the last group (**+ New courier**).
    foot?: Snippet;
  } = $props();

  const t = texts.parseRules;

  let box: HTMLElement | undefined = $state();
  // The room: the height of the box the page scrolls in, from where the list starts (its row's top,
  // with the page at its top) to the box's foot padding; so the whole list is in view as drawn,
  // with no page scroll needed to reach its end.
  let room = $state<number | null>(null);
  // Whether the list scrolls: a list of counts is then wider by its scroll bar, so no name breaks for it.
  let scrolls = $state(false);

  function measure() {
    scrolls = box !== undefined && box.scrollHeight > box.clientHeight;
    let page = box?.parentElement ?? null;
    while (page !== null && !["auto", "scroll"].includes(getComputedStyle(page).overflowY)) {
      page = page.parentElement;
    }
    if (page === null) return;
    const row = box?.parentElement;
    if (!row) return;
    const top = row.getBoundingClientRect().top - page.getBoundingClientRect().top + page.scrollTop;
    const inside = page.clientHeight - top - parseFloat(getComputedStyle(page).paddingBottom);
    room = inside > 0 ? inside : null;
  }

  $effect(() => {
    void groups;
    measure();
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  });

  // The line open in the middle of the list when it is out of view; the page does not move.
  $effect(() => {
    void [open, groups, room];
    const line = box?.querySelector<HTMLElement>(".chosen");
    if (!box || !line) return;
    const out = line.offsetTop < box.scrollTop || line.offsetTop + line.offsetHeight > box.scrollTop + box.clientHeight;
    if (out) box.scrollTop = line.offsetTop - (box.clientHeight - line.offsetHeight) / 2;
  });
</script>

<nav
  class="list"
  class:counting={groups.some(({ counted }) => counted)}
  class:coded={groups.some(({ items }) => items.some(({ code }) => code !== undefined))}
  class:scrolls
  bind:this={box}
  aria-label={label}
  style:max-height={room === null ? null : `${room}px`}
>
  {#each groups as group, at (group.key)}
    {#if group.apart && at > 0}<hr />{/if}
    {#if group.head !== null}
      <div class="head">
        <span class="label">{group.head}</span>
        {#if group.counted}<span class="counted">{group.counted}</span>{/if}
        {#if group.marked}<span class="marked">{group.marked}</span>{/if}
        {#if group.onAdd}
          <button class="add" title={addLabel} aria-label={t.add} disabled={readOnly} onclick={group.onAdd}
            ><Icon name="plus" size={14} /></button
          >
        {/if}
      </div>
    {/if}
    {#each group.items as item (item.key)}
      <button
        class="item"
        class:under={group.head !== null}
        class:chosen={item.key === open}
        class:off={item.off}
        aria-current={item.key === open ? "true" : undefined}
        onclick={() => onPick(item.key)}
        >{#if item.code !== undefined}<span class="group-code">{item.code}</span>{" "}{/if}<span class="label"
          >{item.name}</span
        >{#if item.off}{" "}<span class="off-tag">{t.disabled}</span>{/if}{#if item.count !== undefined}{" "}<span
            class="count">{item.count}</span
          >{/if}{#if item.mark}{" "}<span
            class="mark"
            class:done={item.mark.done}
            class:word={item.mark.word !== undefined}
            role="img"
            aria-label={item.mark.title}
            title={item.mark.title}>{#if item.mark.done}<Icon name="check" size={18} />{:else}{item.mark.word ?? "—"}{/if}</span
          >{/if}</button
      >
    {/each}
    {#if group.extra}
      <span class="extra" class:under={group.head !== null} class:new={group.extra.open} class:chosen={group.extra.open}
        >{group.extra.text}</span
      >
    {/if}
  {/each}
  {#if foot}<div class="foot">{@render foot()}</div>{/if}
</nav>

<style>
  /* A card of its own beside the form, kept at the top of the page's scroll box, under the page's bar
     (`--bar`, its height) when it has one. */
  .list {
    position: sticky;
    top: calc(var(--bar, 0.75rem) - 0.75rem);
    display: flex;
    flex-direction: column;
    overflow: auto;
    padding: 0.3rem 0 0.5rem;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  /* Each line keeps its height: a long list scrolls, never squeezes. */
  .list > * {
    flex: none;
  }

  /* A group's head: its name in bold, its **+** at the right edge. */
  .head {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.35rem 0.5rem 0 1rem;
    font-weight: 600;
  }

  .head .label {
    flex: 1;
  }

  .add {
    display: inline-flex;
    padding: 0.2rem;
    border-color: transparent;
    background: none;
    color: var(--text-muted);
  }

  .add:hover:not(:disabled) {
    color: var(--text);
  }

  .item,
  .extra {
    padding: 0.2rem 1rem;
  }

  .extra {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .under {
    padding-left: 2.5rem;
  }

  /* A long name wraps, so two names alike stay apart; *Disabled* stays whole beside it. */
  .item {
    display: flex;
    align-items: baseline;
    border: none;
    border-radius: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .item:hover {
    background: var(--surface-hover);
  }

  .item .label {
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .off {
    color: var(--text-faint);
  }

  /* Whole beside the name; the space before it makes the button read *Old Disabled*. */
  .off-tag {
    flex: none;
  }

  /* The counts and the word over them end at one edge. */
  .count,
  .counted,
  .marked {
    flex: none;
    color: var(--text-muted);
    font-weight: 400;
  }

  /* A list of counts is a narrow side bar: its lines end in the numbers, so nothing else takes room. */
  .counting .head {
    padding-inline: 0.75rem;
  }

  .counting .item {
    padding-inline: 1.4rem 0.75rem;
  }

  .counting.scrolls {
    overflow-y: scroll;
  }

  /* On a low window its lines stand closer, so all of it is in view. */
  @media (max-height: 50rem) {
    .counting .item {
      padding-block: 0.1rem;
    }
  }

  .count {
    margin-left: auto;
    padding-left: 0.75rem;
    font-variant-numeric: tabular-nums;
  }

  /* Lines with a code stand in columns, their heads over them: the code, the name, the count, the mark. The
     name has the room, so each stands on one line: small codes, and no head widens the column under it. */
  .coded {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto;
    column-gap: 0.35rem;
    align-content: start;
    font-size: 0.93rem;
  }

  .coded > * {
    grid-column: 1 / -1;
  }

  .coded .head,
  .coded .item {
    display: grid;
    grid-template-columns: subgrid;
    padding-inline: 0.5rem 0.4rem;
  }

  /* A batch stands apart from the one above it, as both may have the same groups. */
  .coded .item + .head {
    margin-top: 0.5rem;
    padding-top: 0.6rem;
    border-top: 1px solid var(--border);
  }

  .coded .head {
    align-items: baseline;
  }

  .coded .head .label {
    grid-column: 1 / 3;
  }

  /* It ends where its numbers end, and reaches over the names' column at its left. */
  .coded .counted {
    grid-column: 3;
    justify-self: end;
    margin: 0 0.05rem 0 -1.5rem;
  }

  /* The heads clear of the first line's shade. */
  .coded .head:first-child {
    padding-bottom: 0.2rem;
  }

  .coded .marked {
    grid-column: 4;
  }

  /* The two heads apart, or they read as one: *Pages Printed*. */
  .coded .marked,
  .coded .mark {
    margin-left: 0.1rem;
  }

  .coded .counted,
  .coded .marked {
    font-size: inherit;
  }

  .coded .item > * {
    grid-row: 1;
  }

  .coded .group-code {
    grid-column: 1;
    margin-right: 0.1rem;
    padding-inline: 0.25rem;
    font-size: 0.8rem;
    font-weight: 600;
    text-align: center;
  }

  .coded .item .label {
    grid-column: 2;
  }

  .coded .count {
    grid-column: 3;
    justify-self: end;
    margin-right: 0.05rem;
    padding-left: 0;
  }

  /* On the middle of the line's first line, under *printed*. */
  .coded .mark {
    grid-column: 4;
    align-self: start;
    justify-self: center;
    display: flex;
    align-items: center;
    height: 1lh;
    color: var(--text);
  }

  .coded .mark.done {
    color: var(--ok);
  }

  /* As quiet as the count beside it, and on one line with it. */
  .coded .mark.word {
    display: block;
    align-self: baseline;
    height: auto;
    color: var(--text-muted);
    font-size: 0.8rem;
  }

  .counted,
  .marked {
    font-size: 0.85rem;
  }

  /* The line open, marked by a bar at its left. */
  .chosen,
  .chosen:hover {
    background: var(--accent-soft);
    box-shadow: inset 3px 0 0 var(--accent);
    font-weight: 600;
  }

  /* As wide as its names, so picking a line must not widen its name. */
  .coded .chosen {
    font-weight: 400;
  }

  /* Open, a disabled one reads as plainly as the rest; its tag still says it is off. */
  .chosen.off {
    color: var(--text-muted);
  }

  .extra {
    color: var(--text-faint);
  }

  .extra.new {
    color: inherit;
    font-style: italic;
  }

  hr {
    width: 100%;
    margin: 0.4rem 0;
    border: none;
    border-top: 1px solid var(--border-soft);
  }

  /* Always in view at the list's foot, its lines scrolling above it. */
  .foot {
    position: sticky;
    bottom: -0.5rem;
    margin-bottom: -0.5rem;
    padding: 0.3rem 0.5rem 0.5rem;
    border-top: 1px solid var(--border-soft);
    background: var(--surface);
  }
</style>
