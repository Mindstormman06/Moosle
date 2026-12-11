import { commands, events } from "../../bindings";
import { handled } from "./outcome";
import type { Store } from "../store.svelte";

/**
 * New versions of Moosle: what this copy can do about them, looking for one
 * when asked, and installing one, which restarts the app. The app also looks
 * on its own and announces what it finds.
 */
export class UpdateActions {
  constructor(private readonly store: Store) {}

  async listen(): Promise<void> {
    await events.updateFound.listen((e) => {
      this.store.update = e.payload;
    });
    this.store.updateStatus = await commands.updateStatus();
  }

  async check(): Promise<void> {
    this.store.checkingUpdate = true;
    this.store.updateMessage = null;
    const result = await handled(commands.checkForUpdate());
    this.store.checkingUpdate = false;
    if (result.status === "error") {
      this.store.updateMessage = result.error.message;
    } else {
      this.store.update = result.data;
      this.store.updateDismissed = false;
      if (!result.data) this.store.updateMessage = "Moosle is up to date.";
    }
  }

  // On success the app restarts as the new version, so only a failure comes back.
  async install(): Promise<void> {
    this.store.installingUpdate = true;
    this.store.updateMessage = null;
    const result = await handled(commands.installUpdate());
    this.store.installingUpdate = false;
    if (result.status === "error") this.store.updateMessage = result.error.message;
  }

  dismiss(): void {
    this.store.updateDismissed = true;
  }
}
