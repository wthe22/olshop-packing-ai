<script lang="ts">
  // The side panel: today's row, then the days before by month, each with its saved orders of every account,
  // an archived date muted, and the way to another date. The open date is shaded, today in the accent's
  // colour and any other in grey. What a click does (asking about an open
  // draft first) is the shell's.
  import type { DateRow, PanelView } from "./api/panel";
  import { aroundToday, months } from "./panel";
  import DayChip from "./DayChip.svelte";
  import type { Folds } from "./folds.svelte";
  import { texts } from "../texts";
  import { formatMonth, formatShortDay } from "../dates";
  import { dismiss } from "./dismiss";
  import Icon from "./Icon.svelte";

  let {
    panel,
    day,
    today,
    folds,
    onToggleMonth,
    onOpenDate,
    onOpenFolder,
    onOpenArchive,
  }: {
    panel: PanelView;
    day: string;
    today: string;
    // Which months are open: the shell's, as only their dates are read.
    folds: Folds;
    onToggleMonth: (month: { key: string; startsOpen: boolean }) => void;
    onOpenDate: (date: string) => void;
    onOpenFolder: (path: string) => void;
    onOpenArchive: () => void;
  } = $props();

  const dates = $derived(aroundToday(panel.dates, today));
  const list = $derived(months(dates.past, day, today));
  // The date whose row menu is open.
  let menuFor = $state<string | null>(null);
  // The menu opens upward when its row is too near the window's foot.
  let menuUp = $state(false);

  const closeMenu = () => (menuFor = null);
  // Room the menu needs below its row, in pixels.
  const MENU_ROOM = 64;

  function toggleMenu(event: MouseEvent, date: string) {
    if (menuFor === date) {
      closeMenu();
      return;
    }
    const row = (event.currentTarget as HTMLElement).getBoundingClientRect();
    menuUp = window.innerHeight - row.bottom < MENU_ROOM;
    menuFor = date;
  }
</script>

{#snippet line(row: DateRow)}
  <li class="date" class:open={row.date === day} class:now={row.date === today} class:archived={row.archived}>
    <button
      class="pick-date"
      title={row.archived ? texts.archive.archivedRow : undefined}
      onclick={() => onOpenDate(row.date)}
    >
      <span class="label">
        {#if row.damaged}⚠{/if}
        {#if row.archived}<Icon name="archive" size={14} />{/if}
        {formatShortDay(row.date)}
        {#if row.today}<DayChip day={row.date} {today} small />{/if}
      </span>
      <span class="count">
        {#if row.damaged}{texts.panel.damaged}{:else}{row.orders ?? ""}{/if}
      </span>
    </button>
    {#if !row.folder}
      <!-- The menu's room, so every row's count stands at one place. -->
      <span class="no-menu" aria-hidden="true"></span>
    {:else}
      <span class="row-menu" {@attach menuFor === row.date && dismiss(closeMenu)}>
        <button
          class="menu"
          title={texts.panel.menu}
          aria-label={texts.panel.menu}
          aria-haspopup="menu"
          aria-expanded={menuFor === row.date}
          onclick={(event) => toggleMenu(event, row.date)}>⋯</button
        >
        {#if menuFor === row.date}
          <span class="items" class:up={menuUp} role="menu">
            <button
              role="menuitem"
              onclick={() => {
                closeMenu();
                if (row.folder) onOpenFolder(row.folder);
              }}><Icon name="folder" size={16} />{texts.panel.openFolder}</button
            >
          </span>
        {/if}
      </span>
    {/if}
  </li>
{/snippet}

<aside>
  <div class="head">
    <h2>{texts.panel.dates}</h2>
    <button class="ghost archive" onclick={onOpenArchive}><Icon name="trash" size={14} />{texts.archive.title}</button>
  </div>
  <ul>
    {#each dates.now as row (row.date)}
      {@render line(row)}
    {/each}
  </ul>
  {#if list.length > 0}<h2 class="past">{texts.panel.past}</h2>{/if}
  <ul class="months">
    {#each list as month (month.key)}
      {@const open = folds.isOpen(month)}
      <li>
        <button class="month" onclick={() => onToggleMonth(month)}>
          <span class="chevron" class:open>▸</span>
          {formatMonth(month.key)}
        </button>
        {#if open}
          <ul>
            {#each month.rows as row (row.date)}
              {@render line(row)}
            {/each}
          </ul>
        {/if}
      </li>
    {/each}
  </ul>
</aside>

<style>
  /* Its margins and gaps leave today's row room at its longest, beside the scroll bar: *Mon, 24 Sept*, its
     chip, 1612 orders. Wider, it breaks the counts beside the Day screen's date onto two lines. */
  aside {
    width: 16rem;
    flex: none;
    border-right: 1px solid var(--border);
    background: var(--panel-bg);
    overflow-y: auto;
    padding: 0.9rem 0.3rem;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin: 0 0 0.4rem;
  }

  button.archive {
    padding: 0.15rem 0.4rem;
    font-size: 0.8rem;
  }

  /* Today stands apart from the days before. */
  h2.past {
    margin-top: 0.9rem;
  }

  h2 {
    margin: 0 0.2rem;
    color: var(--text-faint);
    font-size: 0.75rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  button.month {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    width: 100%;
    margin-top: 0.3rem;
    padding: 0.3rem 0.3rem;
    border: none;
    background: none;
    color: var(--text-muted);
    font-size: 0.85rem;
    font-weight: 600;
    text-align: left;
  }

  .chevron {
    display: inline-block;
    font-size: 0.7rem;
    transition: transform 0.1s;
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  .date {
    position: relative;
    display: flex;
    align-items: center;
    margin: 1px 0;
    border-radius: var(--radius);
  }

  .date:hover {
    background: var(--surface-hover);
  }

  .date.open {
    background: var(--other-day-bg);
    box-shadow: inset 3px 0 0 var(--text-faint);
  }

  .date.open.now {
    background: var(--today-bg);
    box-shadow: inset 3px 0 0 var(--accent);
  }

  .date.open .label {
    font-weight: 600;
  }

  button.pick-date {
    flex: 1;
    min-width: 0;
    display: flex;
    gap: 0.25rem;
    border: none;
    background: none;
    padding: 0.3rem 0.5rem 0.3rem 0.65rem;
    text-align: left;
  }

  button.pick-date:hover {
    background: none;
  }

  /* One line each: the date gives way, cut short, before anything wraps. */
  .label {
    flex: 1;
    min-width: 0;
    display: inline-flex;
    align-items: center;
    gap: 0.35rem;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .count {
    flex: none;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }

  .date.archived .label,
  .date.archived .count {
    color: var(--text-faint);
  }

  /* As wide as the menu button, holding its sign and none of the row's text. */
  .no-menu {
    visibility: hidden;
    padding: 0 0.4rem;
  }

  .no-menu::before {
    content: "⋯";
  }

  /* Under today's row. */
  button.menu {
    visibility: hidden;
    border: none;
    background: none;
    padding: 0 0.4rem;
    color: var(--text-muted);
  }

  .date:hover button.menu,
  .date:focus-within button.menu {
    visibility: visible;
  }

  .items {
    position: absolute;
    right: 0;
    top: 100%;
    z-index: 5;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 0.3rem;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    box-shadow: var(--shadow-lg);
  }

  .items.up {
    top: auto;
    bottom: 100%;
  }

  .items button {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
    border: none;
    background: none;
    text-align: left;
    white-space: nowrap;
  }

  .items button:hover {
    background: var(--surface-hover);
  }
</style>
