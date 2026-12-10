<!-- @component A row of mutually exclusive options, shown as joined buttons. -->
<script lang="ts" generics="T extends string">
  let { name, options, value, onchange }: {
    name: string;
    options: { value: T; label: string }[];
    value: T;
    onchange: (value: T) => unknown;
  } = $props();
</script>

<div class="choice" role="radiogroup" aria-label={name}>
  {#each options as option (option.value)}
    <button id="{name}-{option.value}" role="radio" aria-checked={option.value === value}
      class:selected={option.value === value} onclick={() => onchange(option.value)}>
      {option.label}
    </button>
  {/each}
</div>

<style>
  .choice { display: inline-flex; border: 1px solid var(--border); border-radius: 8px; overflow: hidden; flex-shrink: 0; }
  button { border: none; border-radius: 0; background: transparent; color: var(--text); padding: 6px 12px; }
  button + button { border-left: 1px solid var(--border); }
  button:hover { background: var(--bg); }
  .selected, .selected:hover { background: var(--accent); color: var(--accent-ink); }
</style>
