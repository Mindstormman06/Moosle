import type { Actions } from "../actions";
import { byId } from "../dom";
import type { State, Store } from "../store";

/**
 * The sign-in form. Pre-fills the site and username each time it appears,
 * and clears the password after every attempt.
 */
export class LoginView {
  private readonly form = byId("login-form", HTMLFormElement);
  private readonly site = byId("login-site", HTMLInputElement);
  private readonly username = byId("login-username", HTMLInputElement);
  private readonly password = byId("login-password", HTMLInputElement);
  private readonly remember = byId("login-remember", HTMLInputElement);
  private readonly error = byId("login-error", HTMLElement);
  private readonly submit = byId("login-submit", HTMLButtonElement);
  private shown = false;

  constructor(store: Store, private readonly actions: Actions) {
    this.form.addEventListener("submit", (event) => {
      event.preventDefault();
      void this.actions.login({
        siteUrl: this.site.value,
        username: this.username.value,
        password: this.password.value,
        remember: this.remember.checked,
      });
    });
    store.subscribe((state) => {
      this.render(state);
    });
  }

  private render(state: Readonly<State>): void {
    const visible = state.view === "login";
    byId("view-login", HTMLElement).hidden = !visible;
    if (visible && !this.shown) this.prefill(state);
    this.shown = visible;
    if (!visible) return;

    this.submit.disabled = state.signingIn;
    this.submit.textContent = state.signingIn ? "Signing in…" : "Sign in";
    this.error.hidden = !state.loginError;
    this.error.textContent = state.loginError ?? "";
    if (!state.signingIn) this.password.value = "";
  }

  private prefill(state: Readonly<State>): void {
    this.site.value = state.siteUrl;
    this.username.value = state.username;
    (this.username.value ? this.password : this.username).focus();
  }
}
