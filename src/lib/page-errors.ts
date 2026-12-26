/** Sends errors nobody handled to the log of the app: without a console the user could not see or report them. */
import { invoke } from "@tauri-apps/api/core";

/** An error that comes back with every frame would fill the log. */
const MOST = 50;
let sent = 0;

function describe(reason: unknown) {
  return reason instanceof Error ? (reason.stack ?? String(reason)) : String(reason);
}

function send(message: string) {
  if (++sent <= MOST) invoke("log_page_error", { message }).catch(() => {});
}

export function logPageErrors() {
  window.addEventListener("error", (event) => send(event.error ? describe(event.error) : event.message));
  window.addEventListener("unhandledrejection", (event) => send(`unhandled: ${describe(event.reason)}`));
}
