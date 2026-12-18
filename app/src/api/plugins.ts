import { invoke } from "@tauri-apps/api/core";
import type { OpenPlugin } from "tisty-api";
import { PLUGINS } from "../featureFlags";

export type { Body, DocCard, DocRead, StepCard, TaskCard, TaskRead } from "tisty-api";

export const pluginsHear = (kinds: readonly string[]): Promise<void> =>
  invoke("plugins_hear", { kinds });

// Rust holds what each plugin was approved for and answers only within that reach.
export const pluginCall = (id: string, method: string, args: unknown) =>
  invoke<unknown>("plugin_call", { id, method, args: args ?? null });

// With the plugins flag off the command is not built, so nothing is open.
export const pluginsOpen = (): Promise<OpenPlugin[]> =>
  PLUGINS ? invoke<OpenPlugin[]>("plugins_open") : Promise.resolve([]);
