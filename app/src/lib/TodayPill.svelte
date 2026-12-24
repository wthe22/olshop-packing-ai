<script lang="ts">
  // *today*, beside a date in a title.
  import { texts } from "../texts";
</script>

<span>{texts.day.today}</span>

<style>
  span {
    flex: none;
    padding: 0.05rem 0.55rem;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 0.8rem;
    font-weight: 600;
  }
</style>
