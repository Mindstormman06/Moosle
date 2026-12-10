import { getContext, setContext } from "svelte";

import type { Actions } from "./actions";
import type { Store } from "./store.svelte";

const KEY = Symbol("moosle");

interface AppContext {
  store: Store;
  actions: Actions;
}

export function provideApp(context: AppContext): void {
  setContext(KEY, context);
}

export function useApp(): AppContext {
  return getContext<AppContext>(KEY);
}
