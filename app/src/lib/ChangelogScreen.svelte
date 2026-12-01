<script lang="ts">
  // The changelog, opened by **View Changelog** in Settings › About: each build of the running
  // version's minor version, newest first, with its date and its changes, in the groups Settings uses.
  import changelogText from "../../CHANGELOG.md?raw";
  import { changesSince, minorOf, parseChangelog } from "./changelog";
  import { texts } from "../texts";

  let { version }: { version: string } = $props();

  const words = texts.settings;
  const releases = $derived(changesSince(parseChangelog(changelogText), version));
</script>

<div class="changelog">
  <p class="note">{words.changelogNote(minorOf(version))}</p>
  {#each releases as release (release.version)}
    <section>
      <h3>v{release.version} <span class="date">{release.date}</span></h3>
      <ul class="group">
        {#each release.changes as change, index (index)}
          <li>{change}</li>
        {/each}
      </ul>
    </section>
  {:else}
    <p class="note">{words.noChanges}</p>
  {/each}
</div>

<style>
  .changelog {
    display: flex;
    flex-direction: column;
    gap: 1.6rem;
    padding-bottom: 0.5rem;
  }

  .note {
    margin: 0;
    color: var(--text-muted);
  }

  h3 {
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
  }

  .date {
    margin-left: 0.5rem;
    font-weight: 400;
  }

  .group {
    margin: 0;
    padding: 0;
    list-style: none;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--surface);
    box-shadow: var(--shadow);
  }

  li {
    padding: 0.6rem 1rem;
  }

  li + li {
    border-top: 1px solid var(--border-soft);
  }
</style>
