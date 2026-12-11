<!-- @component The signed-in window: the sidebar, the current page, and the app-wide keyboard shortcuts. -->
<script lang="ts">
  import FileViewer from "../components/FileViewer.svelte";
  import Notice from "../components/Notice.svelte";
  import ShortcutHelp from "../components/ShortcutHelp.svelte";
  import UpdateBanner from "../components/UpdateBanner.svelte";
  import Sidebar from "../components/Sidebar.svelte";
  import { useApp } from "../lib/context";
  import { shortcut } from "../lib/shortcuts";
  import AssignmentView from "./AssignmentView.svelte";
  import CourseView from "./CourseView.svelte";
  import DashboardView from "./DashboardView.svelte";
  import SearchView from "./SearchView.svelte";
  import SettingsView from "./SettingsView.svelte";

  const { store, actions } = useApp();

  // Each page shown goes into the back-and-forward history.
  $effect(() => {
    actions.navigation.visited({ page: store.page, courseId: store.courseId, assignment: store.assignmentRef });
  });

  // The mouse's back and forward buttons.
  function mouseButton(event: MouseEvent): void {
    if (event.button === 3 || event.button === 4) {
      event.preventDefault();
      void actions.go(event.button === 3 ? -1 : 1);
    }
  }
</script>

<svelte:window onkeydown={(e: KeyboardEvent) => shortcut(e, store, actions)} onmouseup={mouseButton} />

<div class="shell">
  <Sidebar />
  <main>
    <UpdateBanner />
    {#if store.page === "settings"}
      <SettingsView />
    {:else if store.page === "course"}
      <CourseView />
    {:else if store.page === "search"}
      <SearchView />
    {:else if store.page === "assignment"}
      <AssignmentView />
    {:else}
      <DashboardView />
    {/if}
    {#if store.viewing}
      <FileViewer viewing={store.viewing} />
    {/if}
  </main>
</div>
<Notice />
{#if store.showingShortcuts}
  <ShortcutHelp />
{/if}

<style>
  .shell { height: 100vh; display: grid; grid-template-columns: 200px minmax(0, 1fr); }
  main { position: relative; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
</style>
