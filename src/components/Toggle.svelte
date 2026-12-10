<!-- @component An on/off switch with a label and a hint, for one setting. -->
<script lang="ts">
  let { id, label, hint, checked, onchange }: {
    id: string;
    label: string;
    hint: string;
    checked: boolean;
    onchange: (checked: boolean) => unknown;
  } = $props();
</script>

<label class="toggle" for={id}>
  <span>
    <span class="label">{label}</span>
    <span class="hint">{hint}</span>
  </span>
  <input {id} type="checkbox" role="switch" {checked} onchange={(e) => onchange(e.currentTarget.checked)} />
</label>

<style>
  .toggle { display: flex; align-items: center; justify-content: space-between; gap: 16px; width: 100%; cursor: pointer; }
  .label { display: block; font-weight: 600; }
  .hint { display: block; color: var(--muted); font-size: 12px; margin-top: 2px; }
  input {
    appearance: none; flex-shrink: 0; width: 38px; height: 22px; margin: 0; border-radius: 999px; cursor: pointer;
    background: var(--border); position: relative; transition: background 0.15s;
  }
  input::after {
    content: ""; position: absolute; top: 3px; left: 3px; width: 16px; height: 16px; border-radius: 50%;
    background: #fff; box-shadow: 0 1px 2px rgb(0 0 0 / 0.3); transition: transform 0.15s;
  }
  input:checked { background: var(--accent); }
  input:checked::after { transform: translateX(16px); }
</style>
