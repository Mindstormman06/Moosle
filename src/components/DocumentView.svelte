<!-- @component A Word document as a page of text, with its headings, lists, tables and pictures. Its links open in the browser. -->
<script lang="ts">
  import { convertToHtml } from "mammoth";

  import { useApp } from "../lib/context";

  let { data }: { data: ArrayBuffer } = $props();
  const { actions } = useApp();

  let html = $state<string | null>(null);
  let failed = $state<string | null>(null);

  $effect(() => {
    convertToHtml({ arrayBuffer: data }).then(
      (result) => { html = result.value; },
      (error: unknown) => { failed = String(error); },
    );
  });

  // A link in a document never takes over the window; it opens in the browser.
  function follow(event: MouseEvent): void {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (/^https?:/i.test(href)) void actions.open(href);
  }
</script>

<div class="scroll">
  {#if failed}
    <p class="error">This document couldn't be shown: {failed}</p>
  {:else if html !== null}
    <!-- mammoth writes only plain HTML from the document's text, and the content policy stops any script. -->
    <!-- eslint-disable-next-line svelte/no-at-html-tags -->
    <article class="document" onclickcapture={follow}>{@html html}</article>
  {/if}
</div>

<style>
  .scroll { height: 100%; overflow: auto; padding: 24px; box-sizing: border-box; background: var(--bg); }
  .document {
    max-width: 780px; margin: 0 auto; padding: 48px 56px; background: #fff; color: #1d1d1f;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.3); line-height: 1.55; font-size: 15px;
  }
  .document :global(img) { max-width: 100%; height: auto; }
  .document :global(table) { border-collapse: collapse; margin: 12px 0; }
  .document :global(td), .document :global(th) { border: 1px solid #ccc; padding: 4px 8px; vertical-align: top; }
  .document :global(a) { color: #1a5fd0; }
  .document :global(h1), .document :global(h2), .document :global(h3) { line-height: 1.25; }
</style>
