<script lang="ts">
  // **View** / **Edit** over a table of rules: read and copied, or a form in its place. Read-only, only viewed.
  import { access } from "./readOnly.svelte";
  import { startTexts } from "../startTexts";
  import { texts } from "../texts";
  import Segmented from "./Segmented.svelte";

  let { mode, onChoose }: { mode: "view" | "edit"; onChoose: (mode: "view" | "edit") => void } = $props();

  const words = texts.parseRules;
</script>

<Segmented
  label={words.mode}
  choices={[
    { value: "view", name: words.view },
    {
      value: "edit",
      name: words.edit,
      disabled: access.readOnly,
      title: access.readOnly ? startTexts.dayLine : undefined,
    },
  ]}
  value={mode}
  {onChoose}
/>
