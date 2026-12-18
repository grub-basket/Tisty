import { type Event, emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Freeing } from "./attachments";
import type { SealTold } from "./sync";
import type { Priority } from "./tasks";

export type Stage = "log" | "papers" | "attachments" | "uploading";

export interface Up {
  part: number;
  sent: number;
  weighs: number;
}

export interface Bringing {
  stage: Stage;
  done: number;
  whole: number;
  joining?: boolean;
  up?: Up;
}

export interface Afoot {
  stage: "packing" | "landing";
  far: number;
  done: number;
  whole: number;
}

export interface Underway {
  stage: "getting" | "installing";
  far: number;
}

export interface Erased {
  gone: number;
  of: number;
}

export interface Along {
  done: number;
  whole: number;
}

// Every word a window hears, by name, as `app/src-tauri/src/to_window.rs` sends it.
export interface Told {
  bringing: Bringing;
  brought: unknown;
  calendar: null;
  carried: string;
  carrying: Afoot;
  chime: unknown;
  closing: null;
  diagramLeaving: null;
  door: { door: string; again: boolean };
  ending: number;
  freeing: Freeing;
  help: null;
  keeping: null;
  "paste-plainly": null;
  whole: null;
  jotted: null;
  linkquestion: null;
  moving: Along;
  parting: null;
  rung: null;
  brain: null;
  relayed: string;
  saved: string[];
  sealing: SealTold | null;
  showdoc: string;
  showtask: null;
  sow: Priority | null;
  stirred: unknown;
  told: null;
  unstuck: null;
  updating: Underway;
  "view-edit": null;
  wiping: Erased;
  withdrawn: null;
}

// Said by one window to the others, never by the core.
export interface FromWindow {
  captured: null;
  jotted: null;
  stirred: null;
}

export type Heard = Told & Omit<FromWindow, keyof Told>;

export const onTold = <W extends keyof Heard>(
  word: W,
  then: (said: Event<Heard[W]>) => void,
): Promise<UnlistenFn> => listen<Heard[W]>(word, then);

export const onToldHere = <W extends keyof Heard>(
  word: W,
  then: (said: Event<Heard[W]>) => void,
): Promise<UnlistenFn> => getCurrentWindow().listen<Heard[W]>(word, then);

export const tellWindows = (word: keyof FromWindow): Promise<void> => emit(word);
