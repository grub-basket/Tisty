import { useSyncExternalStore } from "react";

export const READER_ASKED = "tisty:reader";

// Each document is read or written as it was last left in this window; nothing of it is kept.
const read = new Set<string>();
const heard = new Set<() => void>();

const hear = (change: () => void) => {
  heard.add(change);
  return () => heard.delete(change);
};

let here: string | null = null;

export const readerOn = (doc: string): boolean => read.has(doc);

export const readerHere = (): boolean => here !== null && read.has(here);

export const readerOffered = (): boolean => here !== null;

export const readingHere = (doc: string | null) => {
  here = doc;
};

export const readerTo = (doc: string, on: boolean) => {
  if (read.has(doc) === on) return;
  if (on) read.add(doc);
  else read.delete(doc);
  for (const one of heard) one();
};

export const useReader = (doc: string | undefined): boolean =>
  useSyncExternalStore(hear, () => Boolean(doc && read.has(doc)));
