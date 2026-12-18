export { type Thrown, trashEmpty, trashList, trashPurge, trashRestore } from "./api/documents";

export const TRASH_OPEN = "tisty:trash-open";

export const openTrash = (): void => {
  window.dispatchEvent(new Event(TRASH_OPEN));
};

const DAY = 86_400_000;

export const daysLeft = (until: string, now: number = Date.now()): number =>
  Math.max(0, Math.ceil((Date.parse(until) - now) / DAY));
