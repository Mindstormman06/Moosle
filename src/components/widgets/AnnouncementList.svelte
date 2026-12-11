<!-- @component The latest posts in the user's courses' announcement forums, each opening its discussion on the site. -->
<script lang="ts">
  import type { Announcement } from "../../bindings";
  import { useApp } from "../../lib/context";
  import { relative } from "../../lib/format";
  import { decode } from "../../lib/text";

  let { announcements }: { announcements: Announcement[] } = $props();
  const { store, actions } = useApp();
  const now = $derived(new Date());
  const shortname = (id: number) => decode(store.dashboard?.courses.find((c) => c.id === id)?.shortname ?? "");
</script>

<ul>
  {#each announcements as post (post.id)}
    <li>
      <button class="row" title="Open on the site" onclick={() => actions.openOnSite(post.url)}>
        <span class="head">
          <span class="dot" style:background={store.courseColor(post.courseId)}></span>
          <span class="title">{post.subject}</span>
          {#if post.pinned}<span class="pinned">Pinned</span>{/if}
        </span>
        <span class="meta">{shortname(post.courseId)} · {post.author} · {relative(post.posted, now)}</span>
        {#if post.excerpt}<span class="excerpt">{post.excerpt}</span>{/if}
      </button>
    </li>
  {:else}
    <li class="empty muted">No announcements.</li>
  {/each}
</ul>

<style>
  ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .row {
    width: 100%; display: flex; flex-direction: column; gap: 2px; text-align: left;
    background: transparent; color: var(--text); padding: var(--row-pad) 6px;
  }
  .row:hover { background: var(--bg); }
  .head { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
  .title { font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .pinned { font-size: 11px; color: var(--muted); border: 1px solid var(--border); border-radius: 999px; padding: 0 7px; }
  .meta { font-size: 12px; color: var(--muted); padding-left: 16px; }
  .excerpt {
    font-size: 13px; color: var(--muted); padding-left: 16px;
    display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
  }
  .empty { padding: 8px 0; }
</style>
