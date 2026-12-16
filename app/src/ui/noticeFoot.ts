import { useSyncExternalStore } from "react";
import { saidPlainly } from "../refusal";

export { useFootSaid } from "./footSaid";
export { type Notices, useOwnedNotices } from "./useOwnedNotices";

let foot: HTMLElement | null = null;
const told = new Set<() => void>();

// The open document lends the foot of its page, so a notice stands as one more line under the words.
export const lendFoot = (element: HTMLElement | null) => {
  if (foot === element) return;
  foot = element;
  for (const one of told) one();
};

const heard = (change: () => void) => {
  told.add(change);
  return () => told.delete(change);
};

export const useFoot = () => useSyncExternalStore(heard, () => foot);

export const ESCAPED = "tisty:escaped";

const heardOn = new WeakSet<Document>();

// A notice standing takes the page's Esc first, so the key that closes it leaves the caret where it was.
export const noticeWaiting = () => document.querySelector("[data-notice]") !== null;

// The page keeps its own keys, so an Esc it left unused is passed up to whatever notice stands.
export const escapesFrom = (page: Document) => {
  if (heardOn.has(page)) return;
  heardOn.add(page);
  page.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    // A task, not a microtask: a real key runs microtasks between listeners, before the page has had its say.
    window.setTimeout(() => {
      if (!event.defaultPrevented) window.dispatchEvent(new Event(ESCAPED));
    });
  });
};

// A change refused for a moment, as a table that moved, is said in passing; the next try reads it anew.
export const toldInPassing = (
  problem: unknown,
  { onNote, onFail }: { onNote?: (said: string) => void; onFail?: (problem: unknown) => void },
) => {
  if (onNote) onNote(saidPlainly(problem));
  else onFail?.(problem);
};
