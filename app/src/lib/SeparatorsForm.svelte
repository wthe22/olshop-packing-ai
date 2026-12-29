<script lang="ts">
  // The Shops page's *Item names* tab: a box for each separator. Empty boxes are left out. The page draws it
  // anew after **Save** and **Reset**.
  import { untrack } from "svelte";
  import { texts } from "../texts";
  import FormFoot from "./FormFoot.svelte";
  import ListBoxes from "./ListBoxes.svelte";
  import { access } from "./readOnly.svelte";

  let {
    separators,
    dirty = $bindable(false),
    onSave,
    onReset,
  }: {
    separators: string[];
    dirty?: boolean;
    // The error to show, or null when it was written.
    onSave: (separators: string[]) => Promise<string | null>;
    onReset: () => void;
  } = $props();

  const words = texts.shopsPage;
  let boxes = $state(untrack(() => [...separators]));
  let error = $state<string | null>(null);
  const typed = $derived(boxes.filter((text) => text !== ""));
  $effect(() => {
    dirty = JSON.stringify(typed) !== JSON.stringify(separators);
  });

  // Whether it was written.
  async function save(): Promise<boolean> {
    if (!dirty) return false;
    const why = await onSave(typed);
    error = why;
    return why === null;
  }
</script>

<form
  class="form-card"
  onsubmit={(event) => {
    event.preventDefault();
    void save();
  }}
>
  <div class="head"><span class="strong">{words.separators}</span><span class="note">{words.spaces}</span></div>
  <fieldset class="fields" disabled={access.readOnly}>
    {#if boxes.length === 0}<span class="note">{words.noSeparators}</span>{/if}
    <ListBoxes bind:entries={boxes} label={words.separator} quoted />
  </fieldset>
  <FormFoot {dirty} {error} onSave={save} {onReset} />
</form>

<style>
  fieldset {
    min-width: 0;
    margin: 0;
    border: none;
  }

  .strong {
    font-weight: 600;
  }

  .note {
    color: var(--text-muted);
    font-size: 0.88rem;
  }
</style>
