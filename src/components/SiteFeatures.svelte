<!-- @component What the active account's site lets Moosle do, as of the last sync, so a missing screen can be explained. -->
<script lang="ts">
  import type { Features } from "../bindings";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store } = useApp();

  const labels: Record<keyof Features, string> = {
    assignments: "Assignments",
    submissionStatus: "Submission status",
    submitting: "Submitting work",
    timeline: "Deadline timeline",
    manualCompletion: "Marking activities done",
    calendarEvents: "Personal tasks",
    notifications: "Notifications",
    messages: "Messages",
    grades: "Grades",
    courseContents: "Course contents",
    autologin: "Opening Moodle signed in",
  };

  const dashboard = $derived(store.dashboard);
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
  </section>
{/if}

<style>
  section { display: flex; flex-direction: column; gap: 1px; }
  h2 { font-size: 13px; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); margin: 0 0 8px; }
  .row { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); padding: var(--row-pad) 14px; display: flex; gap: 14px; align-items: flex-start; }
  .site-logo { height: 40px; max-width: 120px; }
  .label { font-weight: 600; }
  .hint { color: var(--muted); font-size: 12px; margin-top: 2px; }
  ul { list-style: none; margin: 10px 0 0; padding: 0; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 4px 16px; font-size: 13px; }
  li span[aria-hidden] { display: inline-block; width: 1.2em; color: var(--ok); }
  li.off { color: var(--muted); }
  li.off span[aria-hidden] { color: var(--muted); }
  .sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
</style>
