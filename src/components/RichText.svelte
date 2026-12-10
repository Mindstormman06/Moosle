<!-- @component A course's own formatted text, such as a section summary or a label: Moodle's HTML, cleaned by the backend, in the app's own style. Long text starts folded, with a button to show it all. Its links open in the browser. -->
<script lang="ts">
  import { useApp } from "../lib/context";

  let { html = "", text }: { html?: string; text: string } = $props();
  const { actions } = useApp();

  // Taller than this, the text starts folded.
  const FOLD = 220;

  let body = $state<HTMLElement>();
  let tall = $state(false);
  let open = $state(false);

  $effect(() => {
    if (!body) return;
    const target = body;
    const observer = new ResizeObserver(() => { tall = target.scrollHeight > FOLD + 40; });
    observer.observe(target);
    return () => { observer.disconnect(); };
  });

  // A link in course text never takes over the window; it opens in the browser.
  function follow(event: MouseEvent): void {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (/^(https?|mailto):/i.test(href)) void actions.open(href);
  }
</script>

<div class="rich" class:folded={tall && !open} style:--fold="{FOLD}px">
  <div class="body" bind:this={body} onclickcapture={follow}>
    {#if html}
      <!-- The backend keeps only safe tags and web links, and the content policy stops any script. -->
      <!-- eslint-disable-next-line svelte/no-at-html-tags -->
      {@html html}
    {:else}
      <p>{text}</p>
    {/if}
  </div>
</div>
{#if tall}
  <button class="link more" onclick={() => { open = !open; }} aria-expanded={open}>
    {open ? "Show less" : "Show more"}
  </button>
{/if}

<style>
  .rich { color: var(--text); font-size: var(--font-size); line-height: 1.5; overflow-wrap: anywhere; }
  .folded .body {
    max-height: var(--fold); overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 calc(100% - 48px), transparent);
  }
  .body > :global(:first-child) { margin-top: 0; }
  .body > :global(:last-child) { margin-bottom: 0; }
  .body :global(p) { margin: 0 0 0.6em; }
  .body :global(h1), .body :global(h2), .body :global(h3),
  .body :global(h4), .body :global(h5), .body :global(h6) { font-size: 1.05em; margin: 0.9em 0 0.3em; line-height: 1.3; }
  .body :global(h1), .body :global(h2) { font-size: 1.15em; }
  .body :global(ul), .body :global(ol) { margin: 0 0 0.6em; padding-left: 1.4em; }
  .body :global(li) { margin: 0.15em 0; }
  .body :global(a) { color: var(--accent); }
  .body :global(blockquote) { margin: 0 0 0.6em; padding-left: 12px; border-left: 3px solid var(--border); color: var(--muted); }
  .body :global(hr) { border: 0; border-top: 1px solid var(--border); margin: 0.8em 0; }
  .body :global(table) { border-collapse: collapse; margin: 0 0 0.6em; }
  .body :global(td), .body :global(th) { border: 1px solid var(--border); padding: 4px 8px; vertical-align: top; text-align: left; }
  .body :global(details) { margin: 0 0 0.6em; border: 1px solid var(--border); border-radius: var(--radius); padding: 6px 12px; }
  .body :global(summary) { cursor: pointer; font-weight: 600; }
  .body :global(details[open] > summary) { margin-bottom: 0.4em; }
  .body :global(pre), .body :global(code) { font-family: ui-monospace, Consolas, monospace; font-size: 0.92em; }
  .body :global(pre) { white-space: pre-wrap; }
  .more { margin-top: 4px; font-size: 12px; }
</style>
