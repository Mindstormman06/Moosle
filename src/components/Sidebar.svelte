<!-- @component The navigation column: the app's pages, and the account menu at the bottom. -->
<script lang="ts">
  import moose from "../assets/moose.png";
  import { useApp } from "../lib/context";
  import type { Page } from "../lib/store.svelte";
  import { decode } from "../lib/text";
  import AccountMenu from "./AccountMenu.svelte";

  const { store, actions } = useApp();
  const courses = $derived(store.dashboard?.features.courseContents ? store.dashboard.courses : []);
  // Search finds course files, so it's offered only where the site lists them.
  const pages = $derived<{ page: Page; label: string; keys: string }[]>([
    { page: "dashboard", label: "Dashboard", keys: "Ctrl+1" },
    ...(courses.length > 0 ? [{ page: "search" as const, label: "Search files", keys: "Ctrl+K" }] : []),
    { page: "settings", label: "Settings", keys: "Ctrl+," },
  ]);
</script>

<nav>
  <div class="brand"><img src={moose} alt="" />Moosle</div>
  {#each pages as item (item.page)}
    <button id="nav-{item.page}" class="item" class:current={store.page === item.page}
      aria-current={store.page === item.page ? "page" : undefined} title={item.keys}
      onclick={() => { actions.showPage(item.page); }}>
      {item.label}
    </button>
  {/each}
  {#if courses.length > 0}
    <div class="heading">Courses</div>
    {#each courses as course, i (course.id)}
      {@const current = store.page === "course" && store.courseId === course.id}
      <button class="item course" class:current aria-current={current ? "page" : undefined}
        title={i < 8 ? `${decode(course.fullname)} (Ctrl+${String(i + 2)})` : decode(course.fullname)} onclick={() => actions.courses.open(course.id)}>
        <span class="dot" style:background={store.courseColor(course.id)}></span>{decode(course.shortname)}
      </button>
    {/each}
  {/if}
  <div class="spacer"></div>
  <AccountMenu />
</nav>

<style>
  nav {
    display: flex; flex-direction: column; gap: 2px; padding: 14px 10px;
    background: var(--surface); border-right: 1px solid var(--border);
  }
  .brand { display: flex; align-items: center; gap: 8px; font-size: 18px; padding: 0 6px 14px; }
  .brand img { width: 30px; height: 30px; }
  .item { text-align: left; background: transparent; color: var(--text); padding: 8px 10px; }
  .item:hover { background: var(--bg); }
  .item.current { background: var(--bg); color: var(--accent); font-weight: 600; }
  .spacer { flex: 1; }
  .heading { margin: 14px 10px 4px; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; color: var(--muted); }
  .course { display: flex; align-items: center; gap: 8px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
</style>
