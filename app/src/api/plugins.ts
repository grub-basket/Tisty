import { invoke } from "@tauri-apps/api/core";
import type { OpenPlugin } from "tisty-api";
import { PLUGINS } from "../featureFlags";

export type { Body, DocCard, DocRead, StepCard, TaskCard, TaskRead } from "tisty-api";

export const pluginsHear = (kinds: readonly string[]): Promise<void> =>
  invoke("plugins_hear", { kinds });

// Unique across windows, which share Rust's count of calls; getRandomValues works outside a secure context too.
export const callToken = (): string =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (one) =>
    one.toString(16).padStart(2, "0"),
  ).join("");

// Rust holds what each plugin was approved for and answers only within that reach.
// `call` names this one call, so the window can stop it in Rust once it stops waiting.
export const pluginCall = (id: string, method: string, args: unknown, call: string = callToken()) =>
  invoke<unknown>("plugin_call", { id, call, method, args: args ?? null });

export const pluginCancel = (id: string, call: string): Promise<void> =>
  invoke("plugin_cancel", { id, call });

// With the plugins flag off the command is not built, so nothing is open.
export const pluginsOpen = (): Promise<OpenPlugin[]> =>
  PLUGINS ? invoke<OpenPlugin[]>("plugins_open") : Promise.resolve([]);

// Rust keeps each plugin's count of failures: it says whether to go on, stop it, or open it again from the installer.
export const pluginFailed = (
  id: string,
  fault: string,
): Promise<"again" | "stopped" | "restored"> => invoke("plugin_failed", { id, fault });

export const pluginWorked = (id: string): Promise<void> => invoke("plugin_worked", { id });
