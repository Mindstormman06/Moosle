<!-- @component What the active account's site lets Moosle do, as of the last sync, so a missing screen can be explained. -->
<script lang="ts">
  import type { Features } from "../bindings";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();

  const labels: Record<keyof Features, string> = {
    assignments: "Assignments",
    submissionStatus: "Submission status",
    submitting: "Submitting work",
    timeline: "Deadline timeline",
    manualCompletion: "Marking activities done",
    calendarEvents: "Personal tasks",
    calendarExport: "Calendar link",
    notifications: "Notifications",
    messages: "Messages",
    grades: "Grades",
    recentGrades: "Recent grades",
    announcements: "Announcements",
    courseContents: "Course contents",
    autologin: "Opening Moodle signed in",
  };

  const dashboard = $derived(store.dashboard);

  // Asked for only when wanted, and never kept: it works like a password.
  let feed = $state<{ link: string } | { error: string } | null>(null);
  let copied = $state(false);

  async function showFeed(): Promise<void> {
    feed = await actions.calendarFeed();
  }

  async function copyFeed(): Promise<void> {
    if (feed && "link" in feed) copied = await actions.copy(feed.link);
  }
  const features = $derived(
    dashboard ? (Object.keys(labels) as (keyof Features)[]).map((key) => ({ key, on: dashboard.features[key] })) : [],
  );
</script>

{#if dashboard}
  <section id="site-features">
    <h2>This site</h2>
    <div class="row">
      {#if dashboard.logo}
        <img class="site-logo" src={dashboard.logo.data} alt="" />
      {/if}
      <div>
        <div class="label">{decode(store.active?.siteName ?? "")}</div>
        <div class="hint">Moodle {dashboard.release || "(version not shared)"} · what Moosle can use there:</div>
        <ul>
          {#each features as feature (feature.key)}
            <li class:off={!feature.on} data-feature={feature.key}>
              <span aria-hidden="true">{feature.on ? "✓" : "–"}</span>
              {labels[feature.key]}<span class="sr">{feature.on ? "" : " (not offered by this site)"}</span>
            </li>
          {/each}
        </ul>
      </div>
    </div>
    {#if dashboard.features.calendarExport}
      <div class="row calendar">
        <div class="label">Calendar link</div>
        <div class="hint">Subscribe to it in Google Calendar, Outlook or Apple Calendar to see your Moodle deadlines and tasks there. Anyone with the link can see your calendar, so keep it private.</div>
        {#if feed === null}
          <button id="btn-calendar-link" class="ghost" onclick={showFeed}>Show calendar link</button>
        {:else if "link" in feed}
          <div class="controls">
            <input id="calendar-link" type="text" readonly value={feed.link} onfocus={(e) => { e.currentTarget.select(); }} />
            <button class="ghost" onclick={copyFeed}>{copied ? "Copied" : "Copy"}</button>
          </div>
        {:else}
          <p class="error" role="alert">{feed.error}</p>
        {/if}
      </div>
    {/if}
  </section>
{/if}

<style>
  /* The settings page's shared rows, with the logo beside the text. */
  section .row { justify-content: flex-start; gap: 14px; align-items: flex-start; }
  .site-logo { height: 40px; max-width: 120px; }
  ul { list-style: none; margin: 10px 0 0; padding: 0; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 16px; font-size: 13px; }
  li span[aria-hidden] { display: inline-block; width: 1.2em; color: var(--ok); }
  li.off { color: var(--muted); }
  li.off span[aria-hidden] { color: var(--muted); }
  section .row.calendar { flex-direction: column; align-items: stretch; gap: 6px; }
  .row.calendar .controls { display: flex; gap: 8px; width: 100%; }
  .row.calendar input { flex: 1; font: inherit; font-size: 12px; color: var(--text); background: var(--bg); border: 1px solid var(--border); border-radius: 7px; padding: 6px 8px; }
  .row.calendar > button { align-self: flex-start; }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
