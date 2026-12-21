<script lang="ts">
  // A box for a reminder's notes: one line of text that wraps, the box growing with it. A pasted line
  // break becomes a space, and Enter is the caller's.
  import { texts } from "../texts";

  let {
    value = $bindable(),
    rows = 1,
    onEnter,
    onFocus,
    onLeave,
  }: {
    value: string;
    // The lines it is high when its text needs fewer.
    rows?: number;
    onEnter: () => void;
    onFocus?: () => void;
    onLeave?: () => void;
  } = $props();

  let box: HTMLTextAreaElement;

  // The cursor goes here, after the text.
  export function focus() {
    box.focus();
    box.setSelectionRange(box.value.length, box.value.length);
  }

  export function leave() {
    box.blur();
  }

  const onKey = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    onEnter();
  };
</script>

<textarea
  bind:this={box}
  style:min-height="calc({rows} * 1.35em + 0.65rem)"
  rows="1"
  aria-label={texts.reminders.notes}
  placeholder={texts.reminders.notes}
  bind:value={() => value, (typed) => (value = typed.replace(/\s*[\r\n]+\s*/g, " "))}
  onkeydown={onKey}
  onfocus={onFocus}
  onblur={onLeave}
></textarea>

<style>
  textarea {
    display: block;
    width: 100%;
    resize: none;
    line-height: 1.35;
    field-sizing: content;
  }
</style>
