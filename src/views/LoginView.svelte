<!-- @component The sign-in screen. Checks the site first, then asks for what that site's sign-in needs, and offers the other remembered accounts. -->
<script lang="ts">
  import { onMount } from "svelte";

  import moose from "../assets/moose.png";
  import type { SiteCheck } from "../bindings";
  import BrowserForm from "../components/BrowserForm.svelte";
  import PasswordForm from "../components/PasswordForm.svelte";
  import SiteForm from "../components/SiteForm.svelte";
  import { useApp } from "../lib/context";
  import { decode } from "../lib/text";

  const { store, actions } = useApp();

  // Captured once: App rebuilds this screen whenever the account it is for changes.
  const adding = store.addingAccount;
  const username = adding ? "" : (store.session?.username ?? "");
  let address = $state(store.session?.siteUrl ?? "");
  let site = $state<SiteCheck | null>(null);
  const others = $derived(store.accounts.filter((a) => store.canEnter(a) && a.id !== store.session?.active));

  // A known site is checked straight away, so the user lands on its sign-in.
  onMount(() => {
    if (address) void check(address);
  });

  async function check(typed: string) {
    address = typed;
    site = await actions.checkSite(typed);
  }

  function changeSite() {
    if (store.waitingForBrowser) void actions.cancelBrowserLogin();
    site = null;
    actions.clearLoginError();
  }
</script>

<section class="screen">
  <div class="card">
    <h1 class="brand"><img src={moose} alt="" />Moosle</h1>
    {#if store.loginNotice}
      <p id="login-notice" class="notice">{store.loginNotice}</p>
    {/if}

    {#if site}
      {#if site.logo}
        <img id="login-site-logo" class="site-logo" src={site.logo} alt="" />
      {/if}
      <div class="site">
        <div class="about">
          <p id="login-site-name" class="name">{decode(site.name)}</p>
          <p class="muted">{site.siteUrl}</p>
        </div>
        <button id="login-change-site" type="button" class="link" onclick={changeSite}>Change</button>
      </div>
      {#if site.login === "password" && !store.waitingForBrowser}
        <PasswordForm {site} {username} />
      {:else}
        <BrowserForm {site} />
      {/if}
    {:else}
      <p class="muted">{adding ? "Add another Moodle account" : "Sign in with your Moodle account"}</p>
      <SiteForm {address} busy={store.signingIn} oncheck={check} />
    {/if}

    {#if store.loginError}
      <p id="login-error" class="error" role="alert">{store.loginError}</p>
    {/if}
    {#if adding}
      <button type="button" class="ghost" onclick={() => { actions.cancelAddAccount(); }}>Cancel</button>
    {/if}

    {#if !adding && others.length > 0}
      <div class="others">
        <p class="muted">Or continue as</p>
        {#each others as account (account.id)}
          <button type="button" class="ghost other" onclick={() => actions.switchAccount(account.id)}>
            <span>{decode(account.fullname)}</span>
            <span class="muted">{decode(account.siteName)}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  .screen { height: 100vh; display: grid; place-items: center; overflow-y: auto; }
  .card {
    width: 340px; padding: 28px; display: flex; flex-direction: column; gap: 14px;
    background: var(--surface); border: 1px solid var(--border); border-radius: var(--radius);
  }
  h1, p { margin: 0; }
  h1 { display: flex; align-items: center; gap: 10px; }
  h1 img { width: 40px; height: 40px; }
  .notice { font-size: 13px; padding: 8px 10px; border-radius: 7px; background: var(--bg); }
  .site { display: flex; align-items: flex-start; gap: 12px; }
  .site .about { flex: 1; min-width: 0; }
  .site-logo { height: 44px; max-width: 100%; align-self: flex-start; }
  .site .name { font-weight: 600; }
  .site .muted { font-size: 12px; overflow-wrap: anywhere; }
  .others { display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--border); padding-top: 14px; }
  .other { display: flex; justify-content: space-between; gap: 12px; text-align: left; }
</style>
