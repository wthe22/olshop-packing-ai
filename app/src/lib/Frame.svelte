<script lang="ts">
  // The window frame: the panel's switch, the program's name, and the screens that open over the current
  // one, those not used every day in the menu under *More*. The open date is the Day screen's title, not
  // repeated here.
  import { texts } from "../texts";
  import type { OverlayId } from "./shell.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import UnfinishedNote from "./UnfinishedNote.svelte";
  import { dismiss } from "./dismiss";
  import { access } from "./readOnly.svelte";
  import { startTexts } from "../startTexts";

  let {
    overlay,
    // The program's shown version (`v0.3.3`, from `StartInfo.version`): with the name it is the
    // same text as the OS window title.
    version,
    onTogglePanel,
    onNavigate,
  }: {
    overlay: OverlayId | null;
    version: string;
    onTogglePanel: () => void;
    onNavigate: (id: OverlayId) => void;
  } = $props();

  type Item = { id: OverlayId; label: string; icon: IconName };
  const daily: Item[] = [
    { id: "search", label: texts.nav.search, icon: "search" },
    { id: "summary", label: texts.nav.stats, icon: "summary" },
    { id: "reminders", label: texts.nav.reminders, icon: "bell" },
  ];
  const others: Item[] = [
    { id: "shops", label: texts.nav.shops, icon: "shops" },
    { id: "sort-rules", label: texts.nav.sortRules, icon: "rules" },
    { id: "parse-rules", label: texts.nav.parseRules, icon: "parse" },
    { id: "settings", label: texts.nav.settings, icon: "settings" },
  ];

  let menuOpen = $state(false);
  const closeMenu = () => (menuOpen = false);
</script>

<header>
  <button
    class="icon"
    title={texts.nav.togglePanel}
    aria-label={texts.nav.togglePanel}
    onclick={onTogglePanel}><Icon name="panel" /></button
  >
  <span class="brand"
    ><Logo size={22} />{texts.title}<span class="version">{version}</span
    >{#if access.readOnly}<span class="read-only">{startTexts.pill}</span>{/if}</span
  >
  <UnfinishedNote />
  <span class="grow"></span>

  <nav>
    {#each daily as item (item.id)}
      <button
        class="ghost"
        class:active={overlay === item.id}
        title={item.label}
        onclick={() => onNavigate(item.id)}
        ><Icon name={item.icon} size={16} /><span class="label">{item.label}</span></button
      >
    {/each}
    <span class="more" {@attach menuOpen && dismiss(closeMenu)}>
      <button
        class="ghost"
        class:active={others.some((item) => item.id === overlay)}
        class:pressed={menuOpen}
        title={texts.nav.more}
        aria-haspopup="menu"
        aria-expanded={menuOpen}
        onclick={() => (menuOpen = !menuOpen)}
        ><Icon name="more" size={16} /><span class="label">{texts.nav.more}</span></button
      >
      {#if menuOpen}
        <span class="items" role="menu">
          {#each others as item (item.id)}
            <button
              class="ghost"
              role="menuitem"
              onclick={() => {
                closeMenu();
                onNavigate(item.id);
              }}><Icon name={item.icon} size={16} />{item.label}</button
            >
          {/each}
        </span>
      {/if}
    </span>
  </nav>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    height: 3rem;
    padding: 0 0.75rem;
    border-bottom: 1px solid var(--border);
    background: var(--header-bg);
  }

  .brand {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: 0.4rem;
    font-weight: 650;
    color: var(--text);
  }

  .version {
    margin-left: 0.15rem;
    padding: 0 0.45rem;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 0.75rem;
    font-weight: 600;
  }

  .read-only {
    padding: 0 0.45rem;
    border: 1px solid var(--danger-border);
    border-radius: 999px;
    background: var(--danger-bg);
    color: var(--danger);
    font-size: 0.75rem;
    font-weight: 600;
  }

  .grow {
    flex: 1;
  }

  nav {
    display: flex;
    flex: none;
    gap: 0.2rem;
  }

  nav button {
    white-space: nowrap;
  }

  /* A window well under full width: the buttons keep their icons, their names in the tooltip. */
  @media (max-width: 56rem) {
    nav .label {
      display: none;
    }
  }

  .more {
    position: relative;
  }

  /* Over the day's screens, whose top stays in view. */
  .items {
    position: absolute;
    right: 0;
    top: calc(100% + 0.6rem);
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

  .items button,
  nav button.pressed {
    color: var(--text);
  }

  nav button.pressed {
    background: var(--border);
  }

  nav button.active {
    background: var(--accent-soft);
    color: var(--accent-text);
  }
</style>
