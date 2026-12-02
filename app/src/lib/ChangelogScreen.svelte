<script lang="ts">
  // The changelog, opened by **View Changelog** in Settings › About: each build of the running
  // version's minor version, newest first, in the groups Settings uses. A build's head carries its
  // date and its tags, each once with how many of its changes carry it; each change carries its own
  // tags after its words, so the owner sees what kind of build it was without reading it.
  import changelogText from "../../CHANGELOG.md?raw";
  import { changesSince, minorOf, parseChangelog, tagCounts, type ChangeTag } from "./changelog";
  import { texts } from "../texts";

  let { version }: { version: string } = $props();

  const words = texts.settings;
  const releases = $derived(changesSince(parseChangelog(changelogText), version));

  // Red for what the owner must act on, amber for the stored files, green for what is new; the rest
  // the quiet chip.
  const TONES: Partial<Record<ChangeTag, string>> = { Breaking: "danger", New: "ok", Data: "warn" };
</script>

<div class="changelog">
  <p class="note">{words.changelogNote(minorOf(version))}</p>
  {#each releases as release (release.version)}
    <section>
      <h3>
        v{release.version} <span class="date">{release.date}</span>
        <span class="tags">
          {#each tagCounts(release.changes) as { tag, count } (tag)}
            <span class="tag {TONES[tag] ?? ''}">{words.tagCount(tag, count)}</span>
          {/each}
        </span>
      </h3>
      <ul class="group">
        {#each release.changes as change, index (index)}
          <li>
            {change.text}
            <span class="tags">
              {#each change.tags as tag (tag)}
                <span class="tag {TONES[tag] ?? ''}">{tag}</span>
              {/each}
            </span>
          </li>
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
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.3rem 0.5rem;
    margin: 0 0 0.5rem;
    color: var(--text-muted);
    font-size: 0.8rem;
    font-weight: 600;
    letter-spacing: 0.04em;
  }

  .date {
    font-weight: 400;
  }

  .tags {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    vertical-align: middle;
  }

  /* A change's tags follow its words, or wrap under them as a group. */
  li .tags {
    margin-left: 0.4rem;
  }

  .tag {
    padding: 0.05rem 0.45rem;
    border-radius: 999px;
    background: var(--chip);
    color: var(--chip-text);
    font-size: 0.72rem;
    font-weight: 600;
    letter-spacing: 0;
    white-space: nowrap;
  }

  .tag.danger {
    background: var(--danger-bg);
    color: var(--danger);
  }

  .tag.ok {
    background: var(--ok-bg);
    color: var(--ok);
  }

  .tag.warn {
    background: var(--warn-bg);
    color: var(--warn);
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
