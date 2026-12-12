<!-- @component The settings page: appearance, syncing, alerts, files, startup and the tray, updates, and the accounts Moosle remembers. Every change is saved as it is made. -->
<script lang="ts">
  import type { Density, Theme } from "../bindings";
  import Choice from "../components/Choice.svelte";
  import AlertSettings from "../components/AlertSettings.svelte";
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

  function setCheckUpdates(checkUpdates: boolean) {
    void actions.updateSettings({ checkUpdates });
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
          <input id="setting-accent" type="color" value={settings.accent ?? "#ffa200"} onchange={changeAccent} />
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

    <AlertSettings alerts={settings.alerts} />

    <section>
      <h2>Files</h2>
      <div class="row">
        <div>
          <div class="label">Download folder</div>
          <div class="hint" id="download-folder">{settings.downloadFolder ?? "Your Downloads folder"}. Each course's files go in a folder of their own.</div>
        </div>
        <div class="controls">
          <button class="ghost" onclick={() => actions.chooseDownloadFolder()}>Change…</button>
          <button class="ghost" disabled={settings.downloadFolder == null}
            onclick={() => actions.updateSettings({ downloadFolder: null })}>Reset</button>
        </div>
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

    <section>
      <h2>Updates</h2>
      {#if store.updateStatus?.updates}
        <div class="row">
          <Toggle id="setting-updates" label="Look for new versions" checked={settings.checkUpdates}
            hint="A few times a day Moosle asks GitHub, where its releases are published, whether there's a newer one. Nothing about you is sent."
            onchange={setCheckUpdates} />
        </div>
      {/if}
      <div class="row">
        <div>
          <div class="label">Moosle {store.updateStatus?.version ?? ""}</div>
          <div class="hint" role="status">
            {#if store.update}
              Version {store.update.version} is out.
            {:else if store.updateMessage}
              {store.updateMessage}
            {:else if store.updateStatus && !store.updateStatus.updates}
              This copy wasn't built to update itself. New versions are on GitHub.
            {/if}
          </div>
        </div>
        <div class="controls">
          {#if store.update && store.updateStatus?.installable}
            <button class="primary" disabled={store.installingUpdate} onclick={() => actions.updates.install()}>
              {store.installingUpdate ? "Installing…" : "Restart to update"}
            </button>
          {:else if store.updateStatus?.updates}
            <button id="btn-check-update" class="ghost" disabled={store.checkingUpdate} onclick={() => actions.updates.check()}>
              {store.checkingUpdate ? "Looking…" : "Look for updates"}
            </button>
          {/if}
          {#if store.updateStatus && (!store.updateStatus.installable || !store.updateStatus.updates)}
            {@const releases = store.updateStatus.releases}
            <button class="ghost" onclick={() => actions.open(releases)}>Releases on GitHub</button>
          {/if}
        </div>
      </div>
      {#if store.update?.notes}
        <pre class="notes">{store.update.notes}</pre>
      {/if}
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
  input[type="color"] { width: 44px; height: 32px; padding: 2px; border: 1px solid var(--border); border-radius: 7px; background: var(--bg); cursor: pointer; }
  .notes { white-space: pre-wrap; font: inherit; font-size: 13px; color: var(--muted); margin: 8px 0 0; max-height: 200px; overflow-y: auto; }
  select { font: inherit; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 7px 10px; }
</style>
