<script lang="ts">
  // A question's label page, drawn whole when the question opens; a blank page of the same shape
  // stands in until it comes, so the question does not move.
  import { questionPage, type PageAt } from "./api/read";
  import { texts } from "../texts";

  let { at }: { at: PageAt } = $props();

  let picture = $state<string | null>(null);

  $effect(() => {
    const asked = { input: at.input, page: at.page };
    picture = null;
    questionPage(asked)
      .then((drawn) => {
        if (asked.input === at.input && asked.page === at.page) picture = drawn;
      })
      .catch(() => {});
  });
</script>

{#if picture}
  <img class="page" src={picture} alt={texts.questions.page} />
{:else}
  <div class="page blank" aria-hidden="true"></div>
{/if}

<style>
  /* The whole label, as tall as the dialog allows, on the white it is printed on. */
  .page {
    display: block;
    width: 100%;
    aspect-ratio: 298 / 420;
    max-height: 60vh;
    object-fit: contain;
    background: #ffffff;
    border: 1px solid var(--border-soft);
    border-radius: 4px;
  }

  .blank {
    background: var(--surface-2);
  }
</style>
