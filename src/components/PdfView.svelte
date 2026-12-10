<!-- @component A PDF, page under page, drawn as each page scrolls into view. Pages fit the width at 100%, and the zoom scales from there. -->
<script lang="ts">
  import { onDestroy } from "svelte";

  import { closePdf, openPdf, type PDFDocumentProxy } from "../lib/pdf";

  let { data, zoom }: { data: ArrayBuffer; zoom: number } = $props();

  let container = $state<HTMLDivElement | null>(null);
  let pdf = $state<PDFDocumentProxy | null>(null);
  let failed = $state<string | null>(null);
  let width = $state(0);
  // Each page's size at scale 1, in PDF points.
  let sizes = $state<{ width: number; height: number }[]>([]);

  $effect(() => {
    let cancelled = false;
    openPdf(data).then(async (doc) => {
      const pages = await Promise.all(
        Array.from({ length: doc.numPages }, (_, i) => doc.getPage(i + 1).then((p) => p.getViewport({ scale: 1 }))),
      );
      if (cancelled) return void closePdf(doc);
      sizes = pages.map((v) => ({ width: v.width, height: v.height }));
      pdf = doc;
    }, (error: unknown) => { failed = String(error); });
    return () => { cancelled = true; };
  });

  onDestroy(() => { if (pdf) void closePdf(pdf); });

  const scale = $derived(sizes[0] && width > 0 ? ((width - 48) / sizes[0].width) * zoom : zoom);

  // Draws a page once its placeholder is on screen, again whenever the scale changes.
  function page(canvas: HTMLCanvasElement, number: number) {
    let drawn = 0;
    const draw = async () => {
      if (!pdf || drawn === scale) return;
      drawn = scale;
      const p = await pdf.getPage(number);
      const viewport = p.getViewport({ scale: scale * (canvas.ownerDocument.defaultView?.devicePixelRatio ?? 1) });
      canvas.width = Math.floor(viewport.width);
      canvas.height = Math.floor(viewport.height);
      await p.render({ canvas, viewport }).promise;
    };
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((e) => e.isIntersecting)) void draw();
    }, { root: container, rootMargin: "400px" });
    observer.observe(canvas);
    return {
      update() { drawn = 0; observer.unobserve(canvas); observer.observe(canvas); },
      destroy() { observer.disconnect(); },
    };
  }
</script>

<div class="pdf" bind:this={container} bind:clientWidth={width}>
  {#if failed}
    <p class="error">This PDF couldn't be shown: {failed}</p>
  {:else}
    {#each sizes as size, i (i)}
      <canvas class="page" use:page={i + 1} data-scale={scale}
        style:width="{size.width * scale}px" style:height="{size.height * scale}px"
        aria-label="Page {i + 1}"></canvas>
    {/each}
  {/if}
</div>

<style>
  .pdf { height: 100%; overflow: auto; display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 16px; box-sizing: border-box; background: var(--bg); }
  .page { background: #fff; box-shadow: 0 1px 4px rgb(0 0 0 / 0.3); flex-shrink: 0; }
</style>
