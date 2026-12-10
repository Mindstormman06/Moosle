<!-- @component The root: provides the store and actions, and shows the screen for the current view. -->
<script lang="ts">
  import { Actions } from "./lib/actions";
  import { provideApp } from "./lib/context";
  import { Store } from "./lib/store.svelte";
  import DashboardView from "./views/DashboardView.svelte";
  import LoginView from "./views/LoginView.svelte";

  const store = new Store();
  const actions = new Actions(store);
  provideApp({ store, actions });
  void actions.boot();

  // The login form starts from these, so it is rebuilt whenever they change.
  const loginKey = $derived(`${store.session?.active ?? ""}|${String(store.addingAccount)}`);
</script>

{#if store.view === "boot"}
  <section class="boot"><div class="spinner" aria-label="Loading"></div></section>
{:else if store.view === "login"}
  {#key loginKey}
    <LoginView />
  {/key}
{:else}
  <DashboardView />
{/if}

<style>
  .boot { height: 100vh; display: grid; place-items: center; }
  .spinner {
    width: 28px; height: 28px; border-radius: 50%;
    border: 3px solid var(--border); border-top-color: var(--accent);
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
