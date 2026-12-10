<!-- @component The second sign-in step for a site that signs in on its own web page: opens that page in the browser and waits for the site to send the user back. -->
<script lang="ts">
  import type { SiteCheck } from "../bindings";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  let { site }: { site: SiteCheck } = $props();

  const { store, actions } = useApp();

  let remember = $state(true);
</script>

{#if store.waitingForBrowser}
  <div class="waiting" id="login-waiting">
    <p>Finish signing in to {decode(site.name)} in your browser. Moosle will open again when you're done.</p>
    <button id="login-browser-cancel" type="button" class="link" onclick={() => actions.cancelBrowserLogin()}>Cancel</button>
  </div>
{:else}
  <div class="start">
    <p class="muted">{decode(site.name)} signs in on its own web page, which opens in your browser.</p>
    <label class="check">
      <input id="login-remember" type="checkbox" bind:checked={remember} /> Keep me signed in
    </label>
    <button id="login-browser" type="button" class="primary"
      onclick={() => actions.browserLogin(site.siteUrl, null, remember)}>Sign in in your browser</button>
  </div>
{/if}

<style>
  .waiting, .start { display: flex; flex-direction: column; gap: 14px; }
  p { margin: 0; }
  .check { display: flex; align-items: center; gap: 6px; font-size: 13px; }
  .link { align-self: center; }
</style>
