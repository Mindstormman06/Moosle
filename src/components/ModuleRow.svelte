<!-- @component One activity or resource in a course section: a label's text, a link, a file resource or folder with its files, or an activity that opens on the site. -->
<script lang="ts">
  import type { Module } from "../bindings";
  import { useApp } from "../lib/context";
  import { fileType, formatSize } from "../lib/format";

  let { module }: { module: Module } = $props();
  const { actions } = useApp();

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
    if (module.module === "folder") expanded = !expanded;
    else if (module.link) void actions.open(module.link);
    else if (module.url) void actions.openOnSite(module.url);
  }
</script>

{#if module.module === "label"}
  {#if module.description}
    <p class="label-text">{module.description}</p>
  {/if}
{:else}
  <div class="module" data-module={module.module}>
    <button class="open" onclick={open} disabled={!module.link && !module.url && module.module !== "folder"}
      aria-expanded={module.module === "folder" ? expanded : undefined}>
      <span class="kind">{kind}</span>
      <span class="text">
        <span class="name">{module.name}</span>
        {#if single}
          <span class="meta">{formatSize(single.size)}</span>
        {:else if module.module === "folder"}
          <span class="meta">{module.files.length} {module.files.length === 1 ? "file" : "files"}</span>
        {:else if module.description}
          <span class="meta description">{module.description}</span>
        {/if}
      </span>
    </button>
    {#if expanded}
      <ul class="files">
        {#each module.files as file (file.url)}
          <li><span class="kind">{fileType(file.name)}</span>{file.path.replace(/^\//, "")}{file.name}
            <span class="meta">{formatSize(file.size)}</span></li>
        {:else}
          <li class="meta">This folder is empty.</li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .label-text { margin: 4px 2px; color: var(--muted); font-size: 13px; display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .module { background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); }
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
  .files { list-style: none; margin: 0; padding: 0 12px var(--row-pad) 100px; display: flex; flex-direction: column; gap: 4px; font-size: 13px; }
  .files li { display: flex; gap: 8px; align-items: center; }
  .files .kind { width: 48px; }
</style>
