import { invoke } from "@tauri-apps/api/core";

export interface Thrown {
  id: string;
  title: string;
  at: string;
  until: string;
  pages: number;
  tongues: number;
  by?: string;
}

export const TRASH_OPEN = "tisty:trash-open";

export const openTrash = (): void => {
  window.dispatchEvent(new Event(TRASH_OPEN));
};

export const trashList = (): Promise<Thrown[]> => invoke("trash_list");
export const trashRestore = (id: string): Promise<void> => invoke("trash_restore", { id });
export const trashPurge = (id: string): Promise<void> => invoke("trash_purge", { id });
export const trashEmpty = (): Promise<number> => invoke("trash_empty");

const DAY = 86_400_000;

export const daysLeft = (until: string, now: number = Date.now()): number =>
  Math.max(0, Math.ceil((Date.parse(until) - now) / DAY));
