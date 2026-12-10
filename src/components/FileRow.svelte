<!-- @component One file in a course folder: showing it in Moosle's viewer, or downloading it to the download folder. -->
<script lang="ts">
  import type { CourseFile } from "../bindings";
  import { useApp } from "../lib/context";
  import { fileType, formatSize } from "../lib/format";

  let { courseId, moduleId, file }: { courseId: number; moduleId: number; file: CourseFile } = $props();
  const { store, actions } = useApp();
  const busy = $derived(store.busyFile === file.url);
</script>

<li class="file">
  <button class="open" disabled={busy} onclick={() => actions.courses.view({ courseId, moduleId, file })}>
    <span class="kind">{fileType(file.name)}</span>
    <span class="name">{file.path.replace(/^\//, "")}{file.name}</span>
    <span class="meta">{busy ? "Fetching…" : formatSize(file.size)}</span>
  </button>
  <button class="link download" disabled={busy} title="Download to your download folder"
    onclick={() => actions.courses.download({ courseId, moduleId, file })}>Download</button>
</li>

<style>
  .file { display: flex; align-items: center; gap: 6px; }
  .open { flex: 1; min-width: 0; display: flex; gap: 8px; align-items: center; text-align: left; color: inherit; background: transparent; padding: 3px 4px; }
  .open:hover:not(:disabled) .name { text-decoration: underline; }
  .kind {
    flex-shrink: 0; width: 48px; box-sizing: border-box; text-align: center; font-size: 11px; font-weight: 600;
    color: var(--muted); border: 1px solid var(--border); border-radius: 6px; padding: 2px 6px;
  }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .meta { color: var(--muted); font-size: 12px; white-space: nowrap; }
  .download { font-size: 12px; }
</style>
