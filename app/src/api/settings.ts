import { invoke } from "@tauri-apps/api/core";
import { heed } from "../chime";

export type Holds = "everywhere" | "mine" | "shared";

export type Theme = "light" | "dark";

export interface Settings {
  quiet: string[];
  urgent?: boolean;
  locale?: string;
  theme?: Theme;
  holds: Holds;
  shares: boolean;
  onlySharedAbove: number;
  onClose?: "hide" | "quit";
  calendar?: "google" | "outlook" | "outlook-work" | "apple";
  quickKeys?: string;
  ideaKeys?: string;
  historyDays: number;
}

export const settings = (): Promise<Settings> => invoke("settings");

export const keepSettings = (settings: Settings): Promise<Settings> =>
  invoke<Settings>("keep_settings", { settings }).then((kept) => {
    if (Array.isArray(kept?.quiet)) heed(kept.quiet);
    return kept;
  });

export interface Waking {
  offered: boolean;
  wakes: boolean;
  theirs: boolean;
}

export const waking = (): Promise<Waking> => invoke("waking");

export const wakeFor = (wanted: boolean): Promise<Waking> => invoke("wake_for", { wanted });

export type Door = "task" | "idea";

export const shortcut = (door: Door = "task"): Promise<string | null> =>
  invoke("shortcut", { door });

export const shortcutsOffered = (door: Door = "task"): Promise<string[]> =>
  invoke("shortcuts_offered", { door });

export const keepShortcut = (keys: string, door: Door = "task"): Promise<string | null> =>
  invoke("keep_shortcut", { keys, door });

export const keepLocale = (locale?: string): Promise<string | null> =>
  invoke("keep_locale", { locale });

export const keepTheme = (theme?: Theme): Promise<Theme | null> => invoke("keep_theme", { theme });

export const keepClosing = (how: "hide" | "quit" | "ask"): Promise<void> =>
  invoke("keep_closing", { how });
