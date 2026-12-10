<!-- @component Moosle's viewer for a course file: a toolbar to download it, open it in another app or close the viewer, over the file itself. Escape closes it. -->
<script lang="ts">
  import type { FileView } from "../bindings";
  import { useApp } from "../lib/context";
  import type { Viewing } from "../lib/store.svelte";
  import DocumentView from "./DocumentView.svelte";
  import PdfView from "./PdfView.svelte";

  let { viewing }: { viewing: Viewing } = $props();
  const { actions } = useApp();

  let zoom = $state(1);
  let data = $state<ArrayBuffer | null>(null);
  let text = $state<string | null>(null);
  let failed = $state<string | null>(null);

  const LIBREOFFICE = "https://www.libreoffice.org/download/";

  // Text over this size is cut short; the whole file is a download away.
  const MAX_TEXT = 1_000_000;

  $effect(() => {
    const view = viewing.view;
    data = null;
    text = null;
    failed = null;
    if (!view || view.viewer === "image" || view.viewer === "office") return;
    load(view).catch((error: unknown) => { failed = String(error); });
  });

  async function load(view: FileView): Promise<void> {
    const bytes = await actions.courses.bytes(view);
    if (view.viewer === "text") {
      const decoded = new TextDecoder().decode(bytes.slice(0, MAX_TEXT));
      text = bytes.byteLength > MAX_TEXT ? `${decoded}\n…` : decoded;
    } else {
      data = bytes;
    }
  }

  function keys(event: KeyboardEvent): void {
    if (event.key === "Escape") actions.courses.closeViewer();
  }
</script>

<svelte:window onkeydown={keys} />

<div class="viewer" role="dialog" aria-label={viewing.file.name}>
  <div class="toolbar">
    <span class="name">{viewing.file.name}</span>
    {#if viewing.view?.viewer === "pdf"}
      <button class="ghost small" aria-label="Zoom out" disabled={zoom <= 0.5} onclick={() => (zoom = Math.max(0.5, zoom - 0.25))}>−</button>
      <span class="zoom">{Math.round(zoom * 100)}%</span>
      <button class="ghost small" aria-label="Zoom in" disabled={zoom >= 3} onclick={() => (zoom = Math.min(3, zoom + 0.25))}>+</button>
    {/if}
    <button class="ghost small" onclick={() => actions.courses.download(viewing.moduleId, viewing.file)}>Download</button>
    <button class="ghost small" onclick={() => actions.courses.openWithSystem(viewing.moduleId, viewing.file)}>Open in app</button>
    <button class="ghost small" aria-label="Close" title="Close (Esc)" onclick={() => { actions.courses.closeViewer(); }}>✕</button>
  </div>
  <div class="body">
    {#if failed ?? viewing.error}
      <div class="message">
        <p class="error">{failed ?? viewing.error}</p>
        <button onclick={() => actions.courses.openWithSystem(viewing.moduleId, viewing.file)}>Open in app</button>
      </div>
    {:else if !viewing.view}
      <div class="empty">Opening {viewing.file.name}…</div>
    {:else if viewing.view.viewer === "office"}
      <div class="message">
        <p>Moosle can show slides and spreadsheets here once
          <a href={LIBREOFFICE} onclick={(e) => { e.preventDefault(); void actions.open(LIBREOFFICE); }}>LibreOffice</a>
          is installed. Until then, open this file in another app.</p>
        <button onclick={() => actions.courses.openWithSystem(viewing.moduleId, viewing.file)}>Open in app</button>
      </div>
    {:else if viewing.view.viewer === "image"}
      <div class="image"><img src={actions.courses.address(viewing.view)} alt={viewing.file.name} /></div>
    {:else if viewing.view.viewer === "text" && text !== null}
      <pre class="text">{text}</pre>
    {:else if viewing.view.viewer === "pdf" && data}
      <PdfView {data} {zoom} />
    {:else if viewing.view.viewer === "document" && data}
      <DocumentView {data} />
    {/if}
  </div>
</div>

<style>
  .viewer { position: absolute; inset: 0; z-index: 10; display: flex; flex-direction: column; background: var(--bg); }
  .toolbar { display: flex; align-items: center; gap: 8px; padding: 10px 14px; border-bottom: 1px solid var(--border); background: var(--surface); }
  .name { flex: 1; min-width: 0; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .small { padding: 4px 10px; font-size: 13px; }
  .zoom { font-size: 12px; color: var(--muted); min-width: 40px; text-align: center; }
  .body { flex: 1; min-height: 0; }
  .body > .empty { margin: 24px; }
  .message { max-width: 460px; margin: 64px auto; text-align: center; display: flex; flex-direction: column; align-items: center; gap: 12px; line-height: 1.5; }
  .image { height: 100%; overflow: auto; display: grid; place-items: center; padding: 16px; box-sizing: border-box; }
  .image img { max-width: 100%; }
  .text { height: 100%; margin: 0; overflow: auto; padding: 16px 20px; box-sizing: border-box; font-size: 13px; line-height: 1.5; white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
