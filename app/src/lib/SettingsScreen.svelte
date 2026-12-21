<script lang="ts">
  // Settings: the theme, the separators of item names, the data folder with deleting old output PDFs and **Check data**, *About*
  // with **View Changelog**, and *Version support*, as full-width groups of rows (the setting at the
  // left, its control at the right). Every other choice has one fixed default, shown where it acts.
  import { untrack } from "svelte";
  import changelogText from "../../CHANGELOG.md?raw";
  import { texts } from "../texts";
  import { itemNameSeparators, setItemNameSeparators } from "./api/itemNames";
  import { unknownKeys, type About } from "./api/start";
  import { versionSupport } from "./versionSupport";
  import { ArchiveAuto } from "./archiveAuto.svelte";
  import type { Archiving } from "./archiving.svelte";
  import { access } from "./readOnly.svelte";
  import { themes, type Theme } from "./theme";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";

  let {
    about,
    dataFolder,
    theme,
    onTheme,
    onItemNames,
    onChangeFolder,
    onOpenFolder,
    onChangelog,
    onCheckData,
    archiving,
  }: {
    about: About | null;
    dataFolder: string | null;
    theme: Theme;
    onTheme: (theme: Theme) => void;
    // The separators were written: the names on the screen under this one follow.
    onItemNames: () => void;
    onChangeFolder: () => void;
    onOpenFolder: () => void;
    // **View Changelog**.
    onChangelog: () => void;
    // Opens the Check data page.
    onCheckData: () => void;
    archiving: Archiving;
  } = $props();

  // The archiving of this window, which does not change while Settings is open.
  const auto = untrack(() => new ArchiveAuto(archiving));
  void auto.load();

  const words = texts.settings;

  // The separators as `config.toml` lists them, and why those typed were not written.
  let separators = $state("");
  let separatorsError = $state<string | null>(null);
  // What stands before and after the example in the line under the name.
  const separatorsLine = $derived((separatorsError ?? words.itemNamesHint).split(words.itemNamesExample));
  const refused = (error: unknown) => (separatorsError = String(error));
  itemNameSeparators().then((text) => (separators = text), refused);

  const changeSeparators = async () => {
    separatorsError = null;
    try {
      separators = await setItemNameSeparators(separators);
      onItemNames();
    } catch (error) {
      refused(error);
    }
  };

  // Read each time Settings opens, so a rules file changed meanwhile is read again.
  let unknown: string[] = $state([]);
  $effect(() => {
    unknownKeys()
      .then((found) => (unknown = found))
      .catch(() => (unknown = []));
  });
</script>

<div class="settings">
  <section>
    <h3>{words.appearance}</h3>
    <div class="group">
      <div class="row">
        <div class="what">
          <span class="name">{words.theme}</span>
          <span class="hint">{words.themeHint}</span>
        </div>
        <div class="segmented" role="radiogroup" aria-label={words.theme}>
          {#each themes as choice (choice)}
            <button
              role="radio"
              aria-checked={choice === theme}
              class:chosen={choice === theme}
              onclick={() => onTheme(choice)}
              ><Icon name={choice} size={16} />{words.themes[choice]}</button
            >
          {/each}
        </div>
      </div>
      <div class="row">
        <div class="what">
          <label class="name" for="item-name-separators">{words.itemNames}</label>
          <span class="hint" class:refused={separatorsError}
            >{separatorsLine[0]}{#if separatorsLine.length > 1}<span class="example">{words.itemNamesExample}</span
              >{separatorsLine[1]}{/if}</span
          >
        </div>
        <input
          id="item-name-separators"
          class="separators"
          aria-invalid={separatorsError !== null}
          placeholder={words.itemNamesNone}
          spellcheck="false"
          bind:value={separators}
          disabled={access.readOnly}
          onchange={changeSeparators}
        />
      </div>
    </div>
  </section>

  <section>
    <h3>{words.data}</h3>
    <div class="group">
      <div class="row">
        <div class="what">
          <span class="name">{words.dataFolder}</span>
          <span class="path">{dataFolder ?? ""}</span>
        </div>
        <div class="controls">
          <button onclick={onOpenFolder}><Icon name="folder" size={16} />{words.open}</button>
          <button onclick={onChangeFolder}>{words.change}</button>
        </div>
      </div>
      <div class="row">
        <div class="what">
          <label class="name days-line"
            >{texts.archive.olderThan}
            <input
              class="days"
              type="number"
              min="1"
              value={auto.days}
              disabled={access.readOnly}
              onblur={(event) => auto.changeDays(event.currentTarget.valueAsNumber)}
            />
            {texts.archive.days}</label
          >
          <span class="hint">{auto.error || texts.archive.autoHint}</span>
        </div>
        <div class="segmented" role="radiogroup" aria-label={texts.archive.olderThan}>
          {#each [false, true] as on (on)}
            <button
              role="radio"
              aria-checked={auto.auto === on}
              class:chosen={auto.auto === on}
              disabled={access.readOnly}
              onclick={() => auto.turn(on)}>{on ? texts.archive.on : texts.archive.off}</button
            >
          {/each}
        </div>
      </div>
      <div class="row">
        <div class="what">
          <span class="name">{texts.check.title}</span>
          <span class="hint">{texts.check.rowHint}</span>
        </div>
        <button onclick={onCheckData}>{texts.check.open}</button>
      </div>
      {#if unknown.length > 0}
        <div class="row">
          <div class="what">
            <span class="name">{words.unknownKeys}</span>
            <span class="hint">{words.unknownKeysHint}</span>
            {#each unknown as key (key)}
              <span class="path">{key}</span>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </section>

  <section>
    <h3>{words.about}</h3>
    <div class="group">
      <div class="row">
        <Logo size={40} />
        <div class="what">
          <span class="name">{texts.title} {about?.version ?? ""}</span>
          <span class="hint">{words.tagline}</span>
        </div>
      </div>
      {#if about}
        {#each [[words.version, about.version], [words.built, about.built], [words.pdfium, about.pdfium]] as [label, value] (label)}
          <div class="row fact">
            <span class="what">{label}</span>
            <span class="value">{value}</span>
          </div>
        {/each}
      {/if}
      <div class="row">
        <div class="what">
          <span class="name">{words.changelog}</span>
          <span class="hint">{words.changelogHint}</span>
        </div>
        <button onclick={onChangelog}>{words.viewChangelog}</button>
      </div>
    </div>
  </section>

  {#if about}
    <section>
      <h3>{words.support}</h3>
      <div class="group">
        <table class="support">
          <thead>
            <tr>
              <th>{words.supportColumns.file}</th>
              <th>{words.supportColumns.version}</th>
              <th>{words.supportColumns.migration}</th>
            </tr>
          </thead>
          <tbody>
            {#each versionSupport(about.schemas, changelogText) as row (row.file)}
              <tr>
                <th scope="row">{row.file}</th>
                <td><span class="schema">{row.schema}</span><span class="muted">{words.orLater(row.since)}</span></td>
                {#if row.migrates.length > 0}
                  <td>
                    {#each row.migrates as older (older.schema)}
                      <div>
                        <span class="schema">{older.schema}</span><span class="muted"
                          >{words.savedBy(older.from, older.to)}</span
                        >
                      </div>
                    {/each}
                  </td>
                {:else}
                  <td class="muted">{words.noMigration}</td>
                {/if}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
</div>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
    padding-bottom: 0.5rem;
  }

  .days-line {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
  }

  input.days {
    width: 4.5rem;
    font-variant-numeric: tabular-nums;
  }

  h3 {
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  /* A group of rows: one box, a line between rows.  */
  .group {
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 1rem;
    min-height: 3.4rem;
    padding: 0.6rem 1rem;
  }

  .row + .row {
    border-top: 1px solid var(--border-soft);
  }

  .row.fact {
    min-height: 0;
    padding-top: 0.45rem;
    padding-bottom: 0.45rem;
  }

  .what {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .name {
    font-weight: 600;
  }

  .hint {
    color: var(--text-muted);
    font-size: 0.9rem;
  }

  .hint.refused {
    color: var(--danger);
  }

  /* One width for each character, so the spaces beside a separator are seen. */
  input.separators {
    width: 14rem;
    font-family: var(--font-mono);
  }

  input.separators[aria-invalid="true"] {
    border-color: var(--danger);
  }

  .example {
    font-family: var(--font-mono);
    white-space: pre;
  }

  .path {
    color: var(--text-muted);
    font-family: var(--font-mono);
    font-size: 0.88rem;
    overflow-wrap: anywhere;
  }

  .value {
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .support {
    width: 100%;
    border-collapse: collapse;
    table-layout: fixed;
  }

  /* The column heads of the Plan screen. */
  .support thead th {
    padding: 0.4rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 0.78rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-align: left;
    text-transform: uppercase;
  }

  .support thead th:first-child {
    width: 28%;
    border-top-left-radius: var(--radius-lg);
  }

  .support thead th:nth-child(2) {
    width: 36%;
  }

  .support thead th:last-child {
    border-top-right-radius: var(--radius-lg);
  }

  .support tbody th,
  .support td {
    padding: 0.45rem 1rem;
    text-align: left;
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  .support tbody th {
    font-weight: 600;
  }

  .support tbody tr + tr > * {
    border-top: 1px solid var(--border-soft);
  }

  .schema {
    margin-right: 0.4rem;
  }

  .muted {
    color: var(--text-muted);
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    flex: none;
  }

  .controls button {
    display: inline-flex;
    align-items: center;
    gap: 0.4rem;
  }

</style>
