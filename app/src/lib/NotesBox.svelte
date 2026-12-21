<script lang="ts">
  // A box for a reminder's notes: one line of text that wraps, the box growing with it. A pasted line
  // break becomes a space, and Enter is the caller's.
  import { texts } from "../texts";

  let {
    value = $bindable(),
    focused = false,
    onEnter,
  }: {
    value: string;
    // The cursor starts here, after the text.
    focused?: boolean;
    onEnter: () => void;
  } = $props();

  const starts = (box: HTMLTextAreaElement) => {
    if (!focused) return;
    box.focus();
    box.setSelectionRange(box.value.length, box.value.length);
  };

  const onKey = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    onEnter();
  };
</script>

<textarea
  rows="1"
  aria-label={texts.reminders.notes}
  placeholder={texts.reminders.notes}
  bind:value={() => value, (typed) => (value = typed.replace(/\s*[\r\n]+\s*/g, " "))}
  onkeydown={onKey}
  use:starts
></textarea>

<style>
  textarea {
    display: block;
    width: 100%;
    resize: none;
    field-sizing: content;
  }
</style>
