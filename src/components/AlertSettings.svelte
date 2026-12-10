<!-- @component The alert settings: which of the site's notifications to show, reminders before deadlines and how long before, moved due dates, a daily digest and quiet hours. -->
<script lang="ts">
  import type { AlertSettings } from "../bindings";
  import { useApp } from "../lib/context";
  import Toggle from "./Toggle.svelte";

  let { alerts }: { alerts: AlertSettings } = $props();
  const { actions } = useApp();

  const leads = [
    { hours: 168, label: "1 week" },
    { hours: 48, label: "2 days" },
    { hours: 24, label: "1 day" },
    { hours: 6, label: "6 hours" },
    { hours: 2, label: "2 hours" },
    { hours: 1, label: "1 hour" },
  ];
  const MAX_LEADS = 4;

  function change(update: Partial<AlertSettings>): void {
    void actions.updateSettings({ alerts: { ...alerts, ...update } });
  }

  type Switch = "grades" | "posts" | "messages" | "site" | "reminders" | "moved" | "digest" | "quiet";

  // The onchange handler for one on/off alert setting.
  function set(key: Switch): (on: boolean) => void {
    return (on) => {
      change({ [key]: on });
    };
  }

  function toggleLead(hours: number): void {
    const leadHours = alerts.leadHours.includes(hours)
      ? alerts.leadHours.filter((h) => h !== hours)
      : [...alerts.leadHours, hours];
    change({ leadHours });
  }

  // Minutes after midnight, as a time input shows them, and back.
  function clock(minute: number): string {
    const pad = (n: number) => String(n).padStart(2, "0");
    return `${pad(Math.floor(minute / 60))}:${pad(minute % 60)}`;
  }

  function minutes(value: string): number | null {
    const [h, m] = value.split(":").map(Number);
    return Number.isInteger(h) && Number.isInteger(m) ? h * 60 + m : null;
  }

  function setTime(key: "digestMinute" | "quietFrom" | "quietTo", value: string): void {
    const minute = minutes(value);
    if (minute !== null) change({ [key]: minute });
  }
</script>

<section>
  <h2>Alerts</h2>
  <div class="row">
    <Toggle id="alert-grades" label="Grades" checked={alerts.grades}
      hint="When the site posts a grade or feedback." onchange={set("grades")} />
  </div>
  <div class="row">
    <Toggle id="alert-posts" label="Forum posts" checked={alerts.posts}
      hint="New posts in forums you're subscribed to." onchange={set("posts")} />
  </div>
  <div class="row">
    <Toggle id="alert-messages" label="Messages" checked={alerts.messages}
      hint="Messages sent to you on the site." onchange={set("messages")} />
  </div>
  <div class="row">
    <Toggle id="alert-site" label="Other site notifications" checked={alerts.site}
      hint="Badges, calendar events and anything else the site sends." onchange={set("site")} />
  </div>
  <div class="row">
    <Toggle id="alert-reminders" label="Deadline reminders" checked={alerts.reminders}
      hint="Before each deadline you haven't marked done." onchange={set("reminders")} />
  </div>
  {#if alerts.reminders}
    <div class="row">
      <div><div class="label">Remind me</div><div class="hint">Up to {MAX_LEADS} times before each deadline.</div></div>
      <div class="controls leads">
        {#each leads as lead (lead.hours)}
          {@const on = alerts.leadHours.includes(lead.hours)}
          <button class="lead" class:on aria-pressed={on}
            disabled={!on && alerts.leadHours.length >= MAX_LEADS}
            onclick={() => { toggleLead(lead.hours); }}>{lead.label}</button>
        {/each}
      </div>
    </div>
  {/if}
  <div class="row">
    <Toggle id="alert-moved" label="Moved due dates" checked={alerts.moved}
      hint="When the site changes when something is due." onchange={set("moved")} />
  </div>
  <div class="row">
    <Toggle id="alert-digest" label="Daily digest" checked={alerts.digest}
      hint="What's due today and tomorrow, once a day." onchange={set("digest")} />
  </div>
  {#if alerts.digest}
    <div class="row">
      <div class="label">Send the digest at</div>
      <input id="alert-digest-time" type="time" value={clock(alerts.digestMinute)}
        onchange={(e) => { setTime("digestMinute", e.currentTarget.value); }} />
    </div>
  {/if}
  <div class="row">
    <Toggle id="alert-quiet" label="Quiet hours" checked={alerts.quiet}
      hint="Alerts wait until quiet hours end." onchange={set("quiet")} />
  </div>
  {#if alerts.quiet}
    <div class="row">
      <div class="label">Quiet from</div>
      <div class="controls">
        <input id="alert-quiet-from" type="time" value={clock(alerts.quietFrom)}
          onchange={(e) => { setTime("quietFrom", e.currentTarget.value); }} />
        <span class="hint">to</span>
        <input id="alert-quiet-to" type="time" value={clock(alerts.quietTo)}
          onchange={(e) => { setTime("quietTo", e.currentTarget.value); }} />
      </div>
    </div>
  {/if}
</section>

<style>
  .leads { flex-wrap: wrap; justify-content: flex-end; gap: 6px; }
  .lead {
    font-size: 12px; padding: 4px 10px; border-radius: 999px;
    background: transparent; color: var(--text); border: 1px solid var(--border);
  }
  .lead.on { background: var(--accent); border-color: var(--accent); color: #fff; }
  .lead:disabled { opacity: 0.4; cursor: default; }
  input[type="time"] {
    font: inherit; color: var(--text); background: var(--bg);
    border: 1px solid var(--border); border-radius: 7px; padding: 6px 8px;
  }
</style>
