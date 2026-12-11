<!-- @component The signed-in window: the sidebar, the current page, and the app-wide keyboard shortcuts. -->
<script lang="ts">
  import FileViewer from "../components/FileViewer.svelte";
  import Notice from "../components/Notice.svelte";
  import Sidebar from "../components/Sidebar.svelte";
  import { useApp } from "../lib/context";
  import AssignmentView from "./AssignmentView.svelte";
  import CourseView from "./CourseView.svelte";
  import DashboardView from "./DashboardView.svelte";
  import SearchView from "./SearchView.svelte";
  import SettingsView from "./SettingsView.svelte";

  const { store, actions } = useApp();

  function shortcut(event: KeyboardEvent) {
    const mod = event.ctrlKey || event.metaKey;
    if (event.key === "F5" || (mod && event.key.toLowerCase() === "r")) {
      event.preventDefault();
      void actions.refresh();
    } else if (mod && event.key === ",") {
      event.preventDefault();
      actions.showPage("settings");
    } else if (mod && event.key.toLowerCase() === "k" && store.dashboard?.features.courseContents) {
      event.preventDefault();
      actions.showPage("search");
    } else if (mod && event.shiftKey && event.key.toLowerCase() === "n" && store.page === "course") {
      event.preventDefault();
      actions.notes.toggle();
    } else if (mod && event.key === "1") {
      event.preventDefault();
      actions.showPage("dashboard");
    }
  }
</script>

<svelte:window onkeydown={shortcut} />

<div class="shell">
  <Sidebar />
  <main>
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

<style>
  .shell { height: 100vh; display: grid; grid-template-columns: 200px minmax(0, 1fr); }
  main { position: relative; min-width: 0; min-height: 0; display: flex; flex-direction: column; }
</style>
