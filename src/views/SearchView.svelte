<!-- @component Finding a file by name across all the user's courses. Results show each file's course and resource; clicking one opens it in the viewer. -->
<script lang="ts">
  import type { FileHit } from "../bindings";
  import { useApp } from "../lib/context";
  import { fileType, formatSize } from "../lib/format";

  const { store, actions } = useApp();

  const ref = (hit: FileHit) => ({ courseId: hit.courseId, moduleId: hit.moduleId, file: hit.file });

  // Puts the cursor in the search box when the page opens.
  function focus(input: HTMLInputElement): void {
    input.focus();
    input.select();
  }
</script>

<header class="page-header">
  <h1>Search files</h1>
  <div class="spacer"></div>
  {#if store.searchUpdating}
    <span class="muted small">Checking your courses for new files…</span>
  {/if}
</header>

<div class="box">
  <input id="search-files" type="search" placeholder="File name, such as outline or lab 6" aria-label="Search files"
    value={store.searchQuery} use:focus oninput={(e) => actions.search.find(e.currentTarget.value)} />
</div>

{#if store.searchError}
  <p class="error banner" role="alert">{store.searchError}</p>
{/if}

<div class="results">
  {#if store.searchQuery.trim() === ""}
    <p class="muted hint">Search the files in all your courses by name. Every word you type must be in the name.</p>
  {:else if store.searchHits.length === 0}
    <p class="muted hint">
      No files match “{store.searchQuery.trim()}”{store.searchUpdating ? " yet" : ""}.
    </p>
  {:else}
    <ul class="hits">
      {#each store.searchHits as hit (`${String(hit.moduleId)} ${hit.file.url}`)}
        <li class="hit">
          <button class="open" disabled={store.busyFile === hit.file.url} onclick={() => actions.courses.view(ref(hit))}>
            <span class="kind">{fileType(hit.file.name)}</span>
            <span class="text">
              <span class="name">{hit.file.name}</span>
              <span class="meta">
                <span class="dot" style:background={store.courseColor(hit.courseId)}></span>{hit.course} · {hit.module}
                · {store.busyFile === hit.file.url ? "Fetching…" : formatSize(hit.file.size)}
              </span>
            </span>
          </button>
          <button class="link download" disabled={store.busyFile === hit.file.url} title="Download to your download folder"
            onclick={() => actions.courses.download(ref(hit))}>Download</button>
        </li>
      {/each}
    </ul>
    {#if store.searchHits.length >= 200}
      <p class="muted hint">Showing the first 200 files. Add words to narrow the search.</p>
    {/if}
  {/if}
</div>

<style>
  .page-header { display: flex; align-items: center; gap: 12px; padding: var(--page-pad) var(--page-pad) 0; }
  h1 { font-size: 20px; margin: 0; }
  .small { font-size: 12px; white-space: nowrap; }
  .spacer { flex: 1; }
  .box { padding: 12px var(--page-pad) 0; max-width: 960px; }
  .box input { width: 100%; box-sizing: border-box; font-size: 15px; padding: 10px 12px; }
  .banner { margin: 12px var(--page-pad) 0; }
  .results { flex: 1; min-height: 0; overflow-y: auto; padding: 12px var(--page-pad) var(--page-pad); max-width: 960px; }
  .hint { margin: 8px 2px; }
  .hits { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: var(--stack-gap); }
  .hit { position: relative; background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius); }
  .hit:hover { border-color: var(--accent); }
  .open {
    width: 100%; display: flex; gap: 12px; align-items: center; text-align: left;
    color: inherit; background: transparent; padding: var(--row-pad) 96px var(--row-pad) 12px;
  }
  .kind {
    flex-shrink: 0; width: 64px; box-sizing: border-box; text-align: center; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
    font-size: 11px; font-weight: 600; color: var(--muted); border: 1px solid var(--border); border-radius: 6px; padding: 2px 6px;
  }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .name { font-weight: 600; line-height: 1.3; overflow-wrap: anywhere; }
  .meta { color: var(--muted); font-size: 12px; display: flex; align-items: center; gap: 4px; flex-wrap: wrap; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
  .download { position: absolute; right: 10px; top: 50%; transform: translateY(-50%); font-size: 12px; }
</style>
