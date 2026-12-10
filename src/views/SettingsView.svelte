<!-- @component The settings page: appearance, syncing, startup and the tray, and the accounts Moosle remembers. Every change is saved as it is made. -->
<script lang="ts">
  import type { Density, Theme } from "../bindings";
  import Choice from "../components/Choice.svelte";
  import SiteFeatures from "../components/SiteFeatures.svelte";
  import Toggle from "../components/Toggle.svelte";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();
  const settings = $derived(store.settings);

  const themes: { value: Theme; label: string }[] = [
    { value: "system", label: "System" },
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ];
  const densities: { value: Density; label: string }[] = [
    { value: "comfortable", label: "Comfortable" },
    { value: "compact", label: "Compact" },
  ];
  const intervals = [5, 10, 15, 30, 60, 120, 240];

  let removing = $state<string | null>(null);

  function minutes(n: number): string {
    return n < 60 ? `${String(n)} minutes` : n === 60 ? "1 hour" : `${String(n / 60)} hours`;
  }

  function setTheme(theme: Theme) {
    void actions.updateSettings({ theme });
  }

  function setDensity(density: Density) {
    void actions.updateSettings({ density });
  }

  function setLaunchAtLogin(launchAtLogin: boolean) {
    void actions.updateSettings({ launchAtLogin });
  }

  function setCloseToTray(closeToTray: boolean) {
    void actions.updateSettings({ closeToTray });
  }

  function changeAccent(event: Event & { currentTarget: HTMLInputElement }) {
    void actions.updateSettings({ accent: event.currentTarget.value });
  }

  function changeInterval(event: Event & { currentTarget: HTMLSelectElement }) {
    void actions.updateSettings({ syncIntervalMinutes: Number(event.currentTarget.value) });
  }
</script>

<div class="settings-page">
  <h1>Settings</h1>
  {#if store.settingsError}
    <p class="error" role="alert">{store.settingsError}</p>
  {/if}

  {#if settings}
    <section>
      <h2>Appearance</h2>
      <div class="row">
        <div><div class="label">Theme</div><div class="hint">System follows your computer's light or dark mode.</div></div>
        <Choice name="theme" options={themes} value={settings.theme}
          onchange={setTheme} />
      </div>
      <div class="row">
        <div><div class="label">Accent colour</div><div class="hint">Buttons, links and highlights.</div></div>
        <div class="controls">
          <input id="setting-accent" type="color" value={settings.accent ?? "#2f6fde"} onchange={changeAccent} />
          <button class="ghost" disabled={!settings.accent} onclick={() => actions.updateSettings({ accent: null })}>Reset</button>
        </div>
      </div>
      <div class="row">
        <div><div class="label">Density</div><div class="hint">Compact fits more on screen.</div></div>
        <Choice name="density" options={densities} value={settings.density}
          onchange={setDensity} />
      </div>
      <div class="row">
        <div><div class="label">Course colours</div><div class="hint">Click a course's colour on the dashboard to change it.</div></div>
        <button class="ghost" disabled={Object.keys(settings.courseColors).length === 0}
          onclick={() => actions.updateSettings({ courseColors: {} })}>Reset all</button>
      </div>
    </section>

    <section>
      <h2>Sync</h2>
      <div class="row">
        <div><div class="label">Check for changes every</div><div class="hint">Moosle syncs in the background while it is open.</div></div>
        <select id="setting-interval" value={settings.syncIntervalMinutes} onchange={changeInterval}>
          {#each intervals as n (n)}
            <option value={n}>{minutes(n)}</option>
          {/each}
        </select>
      </div>
    </section>

    <section>
      <h2>Startup and tray</h2>
      <div class="row">
        <Toggle id="setting-launch" label="Start Moosle when you sign in" checked={settings.launchAtLogin}
          hint="It starts in the tray, so reminders and syncing keep working."
          onchange={setLaunchAtLogin} />
      </div>
      <div class="row">
        <Toggle id="setting-tray" label="Keep running in the tray when the window is closed" checked={settings.closeToTray}
          hint="Quit from the tray icon's menu. When off, closing the window quits Moosle."
          onchange={setCloseToTray} />
      </div>
    </section>
  {/if}

  <section>
    <h2>Accounts</h2>
    {#each store.accounts as account (account.id)}
      <div class="row account">
        <div>
          <div class="label">{decode(account.fullname)}{account.id === store.active?.id ? " (in use)" : ""}</div>
          <div class="hint">{decode(account.siteName)} · {account.username} · {account.siteUrl}</div>
        </div>
        <div class="controls">
          {#if removing === account.id}
            <span class="hint">Remove this account and its saved data?</span>
            <button class="danger" onclick={() => { removing = null; void actions.removeAccount(account.id); }}>Remove</button>
            <button class="ghost" onclick={() => (removing = null)}>Keep</button>
          {:else}
            {#if account.id !== store.active?.id}
              <button class="ghost" onclick={() => actions.switchAccount(account.id)}>Switch</button>
            {/if}
            <button class="ghost" onclick={() => (removing = account.id)}>Remove…</button>
          {/if}
        </div>
      </div>
    {/each}
    <div class="row">
      <div class="hint">Accounts on other Moodle sites can be added too.</div>
      <button class="ghost" onclick={() => { actions.addAccount(); }}>Add account…</button>
    </div>
  </section>

  <SiteFeatures />
</div>

<style>
  .settings-page { overflow-y: auto; padding: var(--page-pad); max-width: 820px; display: flex; flex-direction: column; gap: 18px; }
  h1 { font-size: 20px; margin: 0; }
  h2 { font-size: 13px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin: 0 0 8px; }
  section { display: flex; flex-direction: column; gap: 1px; }
  .row {
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    padding: var(--row-pad) 14px; min-height: 52px;
    background: var(--surface); border: 1px solid var(--border);
  }
  .row:first-of-type { border-radius: var(--radius) var(--radius) 0 0; }
  .row:last-child { border-radius: 0 0 var(--radius) var(--radius); }
  .row:only-of-type { border-radius: var(--radius); }
  .label { font-weight: 600; }
  .hint { color: var(--muted); font-size: 12px; margin-top: 2px; }
  .controls { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
  input[type="color"] { width: 44px; height: 32px; padding: 2px; border: 1px solid var(--border); border-radius: 7px; background: var(--bg); cursor: pointer; }
  select { font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 7px 10px; }
</style>
