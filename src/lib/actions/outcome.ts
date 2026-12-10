import { error as logError } from "@tauri-apps/plugin-log";

import type { MoosleError } from "../../bindings";

export type Outcome<T> = { status: "ok"; data: T } | { status: "error"; error: MoosleError };

// Waits for a command and logs its error, if any, before the caller shows it.
export async function handled<T>(call: Promise<Outcome<T>>): Promise<Outcome<T>> {
  const result = await call;
  if (result.status === "error") {
    await logError(`${result.error.kind}: ${result.error.message}`);
  }
  return result;
}
