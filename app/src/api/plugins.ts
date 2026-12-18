import { invoke } from "@tauri-apps/api/core";

export const pluginsHear = (kinds: readonly string[]): Promise<void> =>
  invoke("plugins_hear", { kinds });
