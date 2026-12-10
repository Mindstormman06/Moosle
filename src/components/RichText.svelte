<!-- @component A course's own formatted text, such as a section summary or a label: Moodle's HTML, cleaned by the backend, in the app's own style. Long text starts folded, with a button to show it all. Its links open in the browser. -->
<script lang="ts">
  import "./rich-text.css";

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

  // The content policy ignores style attributes in inserted HTML, so the
  // layout the backend kept is applied through the DOM instead.
  $effect(() => {
    if (!body || !html) return;
    for (const element of body.querySelectorAll<HTMLElement>("[style]")) {
      element.style.cssText = element.getAttribute("style") ?? "";
    }
  });

  // A link in course text never takes over the window; it opens in the
  // browser, signed in when it points into the site.
  function follow(event: MouseEvent): void {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (/^https?:/i.test(href)) void actions.openOnSite(href);
    else if (/^mailto:/i.test(href)) void actions.open(href);
  }
</script>

<div class="rich" class:folded={tall && !open} style:--fold="{FOLD}px">
  <div class="rich-body" bind:this={body} onclickcapture={follow}>
    {#if html}
      <!-- The backend keeps only safe tags, layout styles and web links, and the content policy stops any script. -->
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
  .folded .rich-body {
    max-height: var(--fold); overflow: hidden;
    mask-image: linear-gradient(to bottom, #000 calc(100% - 48px), transparent);
  }
  .more { margin-top: 4px; font-size: 12px; }
</style>
