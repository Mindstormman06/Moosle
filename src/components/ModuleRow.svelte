<!-- @component One activity or resource in a course section: a label's text, a link, a file resource or folder with its files, or an activity that opens on the site. -->
<script lang="ts">
  import type { Module } from "../bindings";
  import { useApp } from "../lib/context";
  import { fileType, formatSize } from "../lib/format";
  import FileRow from "./FileRow.svelte";
  import RichText from "./RichText.svelte";

  let { courseId, module }: { courseId: number; module: Module } = $props();
  const { store, actions } = useApp();

  const names: Record<string, string> = {
    assign: "Assignment", quiz: "Quiz", forum: "Forum", page: "Page", book: "Book", lesson: "Lesson",
    choice: "Choice", feedback: "Feedback", glossary: "Glossary", wiki: "Wiki", workshop: "Workshop",
    h5pactivity: "H5P", scorm: "SCORM", lti: "External tool", data: "Database", chat: "Chat",
    survey: "Survey", folder: "Folder", url: "Link", resource: "File",
  };

  const single = $derived(module.module === "resource" && module.files.length === 1 ? module.files[0] : null);
  const kind = $derived(
    module.video ? "Video" : single ? fileType(single.name) : (names[module.module] ?? module.module),
  );
  let expanded = $state(false);

  function open(): void {
    if (module.video) void actions.courses.playVideo(module.video, module.name);
    else if (single) void actions.courses.view({ courseId, moduleId: module.id, file: single });
    else if (module.module === "folder") expanded = !expanded;
    else if (module.module === "assign" && store.dashboard?.features.submitting) void actions.submit.open(courseId, module.id);
    else if (module.link) void actions.open(module.link);
    else if (module.url) void actions.openOnSite(module.url);
  }
</script>

{#if module.module === "label"}
  {#if module.description}
    <div class="label-text"><RichText html={module.descriptionHtml} text={module.description} /></div>
  {/if}
{:else}
  <div class="module" data-module={module.module}>
    <button class="open" onclick={open} disabled={!module.link && !module.url && module.module !== "folder"}
      aria-expanded={module.module === "folder" ? expanded : undefined}>
      <span class="kind">{kind}</span>
      <span class="text">
        <span class="name">{module.name}</span>
        {#if single}
          <span class="meta">{store.busyFile === single.url ? "Fetching…" : formatSize(single.size)}</span>
        {:else if module.module === "folder"}
          <span class="meta">{module.files.length} {module.files.length === 1 ? "file" : "files"}</span>
        {:else if module.description}
          <span class="meta description">{module.description}</span>
        {/if}
      </span>
      {#if single}
        <span class="spacer"></span>
      {/if}
    </button>
    {#if single}
      {@const file = single}
      <button class="link download" disabled={store.busyFile === file.url} title="Download to your download folder"
        onclick={() => actions.courses.download({ courseId, moduleId: module.id, file })}>Download</button>
    {/if}
    {#if expanded}
      <ul class="files">
        {#each module.files as file (file.url)}
          <FileRow {courseId} moduleId={module.id} {file} />
        {:else}
          <li class="meta">This folder is empty.</li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .label-text { margin: 6px 2px; }
  .module { position: relative; background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); }
  .download { position: absolute; right: 10px; top: 50%; transform: translateY(-50%); font-size: 12px; }
  .spacer { width: 80px; flex-shrink: 0; }
  .module:hover { border-color: var(--accent); }
  .open {
    width: 100%; display: flex; gap: 12px; align-items: center; text-align: left;
    color: inherit; background: transparent; padding: var(--row-pad) 12px;
  }
  .open:disabled { cursor: default; }
  .kind {
    flex-shrink: 0; width: 76px; box-sizing: border-box; text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 11px; font-weight: 600; letter-spacing: 0.02em;
    color: var(--muted); border: 1px solid var(--border); border-radius: 6px; padding: 2px 6px;
  }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .name { font-weight: 600; line-height: 1.3; }
  .meta { color: var(--muted); font-size: 12px; }
  .description { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .files { list-style: none; margin: 0; padding: 0 12px var(--row-pad) 96px; display: flex; flex-direction: column; gap: 2px; font-size: 13px; }

</style>
