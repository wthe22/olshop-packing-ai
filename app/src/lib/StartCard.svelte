<script lang="ts">
  // The card the first start asks its questions on: the program's name and version over the
  // question, centred in the window. A `warning` has the warning icon before the question, red for
  // `danger`.
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import { texts } from "../texts";

  let {
    title,
    version,
    warning = false,
    danger = false,
    children,
  }: { title: string; version: string; warning?: boolean; danger?: boolean; children: Snippet } = $props();
</script>

<main>
  <section class="card">
    <div class="brand">
      <Logo size={34} />
      <span>{texts.title}</span>
      {#if version}<span class="version">{version}</span>{/if}
    </div>
    <h1>
      {#if warning}<span class="mark" class:danger><Icon name="warning" size={24} /></span>{/if}
      <span>{title}</span>
    </h1>
    {@render children()}
  </section>
</main>

<style>
  main {
    display: flex;
    align-items: center;
    justify-content: center;
    min-height: 100vh;
    padding: 2rem;
  }

  .card {
    width: min(34rem, 100%);
    padding: 1.75rem 2rem 2rem;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--surface);
    box-shadow: var(--shadow-lg);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    color: var(--text-muted);
    font-weight: 600;
  }

  .version {
    font-size: 0.8rem;
    font-weight: 500;
    color: var(--text-faint);
  }

  .mark {
    color: var(--warn);
  }

  .mark.danger {
    color: var(--danger);
  }

  /* A title of two lines keeps its second line beside the icon. */
  h1 {
    display: flex;
    gap: 0.6rem;
    margin: 1.25rem 0 0.5rem;
    font-size: 1.35rem;
    font-weight: 650;
  }
</style>
