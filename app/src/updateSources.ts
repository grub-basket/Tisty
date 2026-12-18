import { invoke } from "@tauri-apps/api/core";

export const updateLook = (wants: boolean): Promise<void> => invoke("update_look", { wants });

export const updateSource = (said: string | null): Promise<string | null> =>
  invoke("update_source", { said });
