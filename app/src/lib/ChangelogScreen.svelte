<script lang="ts">
  // The changelog, opened by **View Changelog** in Settings › About: each build of the running
  // version's minor version, newest first, as a card. Its head has the version, the date, *This
  // version* on the build that runs and *Migration* when the version before cannot open the data it
  // saves, said again in a warning line under the head with what to do; a version that no longer opens
  // older data says so in such a line. In the card each page or output the build changed has its
  // heading, and under it each change: its kind as a coloured tag in a column of its own, a headline
  // with *To do* after it when it asks for a step, and its detail in smaller muted words. A legend
  // above the builds says what each tag means.
  import changelogText from "../../CHANGELOG.md?raw";
  import {
    KINDS,
    MIGRATION,
    TO_DO,
    changesSince,
    minorOf,
    parseChangelog,
    spans,
    versionBefore,
    type Kind,
  } from "./changelog";
  import { formatDay } from "../dates";
  import { texts } from "../texts";
  import Icon from "./Icon.svelte";

  let { version }: { version: string } = $props();

  const words = texts.settings;
  const all = $derived(parseChangelog(changelogText));
  const releases = $derived(changesSince(all, version));
  const running = $derived(version.replace(/^v/, ""));

  // Green for what is added, blue for what works better, the accent for a fault put right, amber for
  // what works differently, grey for what is taken out; Migration is red and To do amber.
  const TONES: Record<Kind, string> = {
    New: "ok",
    Improved: "info",
    Fixed: "accent",
    Changed: "warn",
    Removed: "quiet",
  };
</script>

{#snippet words_of(text: string)}
  {#each spans(text) as part, i (i)}{#if part.code}<code>{part.text}</code>{:else}{part.text}{/if}{/each}
{/snippet}

<div class="changelog">
  <p class="note">{words.changelogNote(minorOf(version))}</p>
  <ul class="legend" aria-label={words.legend}>
    <li><span class="tag danger">{MIGRATION}</span> {words.migrationHint}</li>
    <li><span class="tag warn">{TO_DO}</span> {words.toDoHint}</li>
    {#each KINDS as kind (kind)}
      <li><span class="tag {TONES[kind]}">{kind}</span> {words.kindHints[kind]}</li>
    {/each}
  </ul>

  {#each releases as release (release.version)}
    <section class="build" aria-label={`v${release.version}`}>
      <header>
        <h3>v{release.version}</h3>
        <span class="date">{formatDay(release.date)}</span>
        {#if release.version === running}<span class="current">{words.thisVersion}</span>{/if}
        {#if release.migration}<span class="tag danger">{MIGRATION}</span>{/if}
      </header>
      {#if release.migration}
        <div class="warning">
          <Icon name="warning" size={16} />
          <div>
            <p>{words.migrationLine(versionBefore(all, release.version))}</p>
            <p class="hint">{words.migrationAdvice}</p>
          </div>
        </div>
      {/if}
      {#if release.dropped}
        <div class="warning">
          <Icon name="warning" size={16} />
          <p>{words.droppedLine(release.dropped)}</p>
        </div>
      {/if}
      {#each release.sections as section, s (s)}
        <h4>{section.area}</h4>
        <ul>
          {#each section.changes as change, c (c)}
            <li>
              <span class="tag {TONES[change.kind]}">{change.kind}</span>
              <div>
                <p class="title">
                  {@render words_of(change.title)}
                  {#if change.toDo}<span class="tag warn">{TO_DO}</span>{/if}
                </p>
                {#if change.detail}<p class="detail">{@render words_of(change.detail)}</p>{/if}
              </div>
            </li>
          {/each}
        </ul>
      {/each}
    </section>
  {:else}
    <p class="note">{words.noChanges}</p>
  {/each}
</div>

<style>
  .changelog {
    display: flex;
    flex-direction: column;
    gap: 1.1rem;
    max-width: 52rem;
    padding-bottom: 0.5rem;
  }

  .note {
    margin: 0;
    color: var(--text-muted);
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem 1rem;
    margin: 0;
    padding: 0;
    list-style: none;
    color: var(--text-muted);
    font-size: 0.82rem;
  }

  .legend li {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  .build {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
    overflow: hidden;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0.3rem 0.7rem;
    padding: 0.6rem 1rem;
    border-bottom: 1px solid var(--border-soft);
    background: var(--surface-2);
  }

  h3 {
    margin: 0;
    font-size: 1rem;
    font-weight: 650;
    white-space: nowrap;
  }

  .date {
    color: var(--text-muted);
    font-size: 0.88rem;
  }

  .current {
    padding: 0.05rem 0.5rem;
    border: 1px solid var(--accent-border);
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 0.75rem;
    font-weight: 600;
  }

  /* What the version means for the data folder, under the head: the danger colour, as an error is. */
  .warning {
    display: flex;
    gap: 0.5rem;
    align-items: flex-start;
    padding: 0.55rem 1rem;
    border-bottom: 1px solid var(--border-soft);
    background: var(--danger-bg);
    color: var(--danger);
    font-weight: 600;
  }

  .warning :global(svg) {
    flex: none;
    margin-top: 0.15rem;
  }

  .warning p {
    margin: 0;
  }

  .warning .hint {
    margin-top: 0.1rem;
    color: var(--text-muted);
    font-size: 0.88rem;
    font-weight: 400;
  }

  /* A page's heading inside the build, small and faint as the tables' column heads. */
  h4 {
    margin: 0;
    padding: 0.7rem 1rem 0.15rem;
    color: var(--text-faint);
    font-size: 0.75rem;
    font-weight: 650;
    letter-spacing: 0.05em;
    text-transform: uppercase;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The kinds in a column of their own, so the headlines line up. */
  .build li {
    display: grid;
    grid-template-columns: 5.6rem minmax(0, 1fr);
    align-items: baseline;
    gap: 0 0.6rem;
    padding: 0.35rem 1rem 0.45rem;
  }

  .build li .tag {
    justify-self: start;
  }

  .build h4:not(:first-of-type) {
    margin-top: 0.2rem;
    border-top: 1px solid var(--border-soft);
  }

  .build > ul:last-child {
    padding-bottom: 0.4rem;
  }

  .title {
    margin: 0;
    font-weight: 600;
  }

  .title .tag {
    margin-left: 0.35rem;
  }

  .detail {
    margin: 0.15rem 0 0;
    color: var(--text-muted);
    font-size: 0.9rem;
    line-height: 1.45;
  }

  code {
    padding: 0 0.25rem;
    border-radius: 4px;
    background: var(--surface-2);
    font-family: var(--font-mono);
    font-size: 0.85em;
  }

  .tag {
    display: inline-block;
    padding: 0.05rem 0.5rem;
    border-radius: 999px;
    font-size: 0.72rem;
    font-weight: 650;
    line-height: 1.5;
    white-space: nowrap;
  }

  .tag.ok {
    background: var(--ok-bg);
    color: var(--ok);
  }

  .tag.info {
    background: var(--chip);
    color: var(--chip-text);
  }

  .tag.accent {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .tag.warn {
    background: var(--warn-bg);
    color: var(--warn);
  }

  .tag.quiet {
    background: var(--surface-hover);
    color: var(--text-muted);
  }

  .tag.danger {
    background: var(--danger-bg);
    color: var(--danger);
  }
</style>
