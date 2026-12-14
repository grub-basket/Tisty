import { draftDrop, draftKeep, draftsKept, noteTrouble } from "./core";
import { stored } from "./stored";

/** Words a clash kept from the disk, with the body they were typed over, so a restart can still weave them. */
export type Draft = { words: string; base: string; at?: number };

const drafted = (one: unknown): one is Draft =>
  typeof (one as Draft | null)?.words === "string" && typeof (one as Draft).base === "string";

const drafts = stored<Record<string, Draft>>("tisty.clashing", (said) =>
  Object.fromEntries(Object.entries(said).filter((one): one is [string, Draft] => drafted(one[1]))),
);

/** A task's page may have no file yet, so its words are kept under the task. */
export const taskKey = (id: string): string => `task:${id}`;

export const ofTask = (key: string): boolean => key.startsWith("task:");

export const draftOf = (id: string): Draft | undefined => drafts.current()[id];

// The window's storage reaches the disk seconds late, so a task's draft is also written by the app at once.
const writing = new Map<string, Promise<void>>();
const onDiskNow = new Set<string>();
const touchedHere = new Set<string>();

const toDisk = (id: string, work: () => Promise<void>): void => {
  const next = (writing.get(id) ?? Promise.resolve()).then(work).catch(() => {});
  writing.set(id, next);
  void next.then(() => {
    if (writing.get(id) === next) writing.delete(id);
  });
};

export const onDisk = async (): Promise<void> => {
  await Promise.allSettled([...writing.values()]);
};

let read: Promise<void> | null = null;
let readDone = false;

export const fromDisk = (): Promise<void> => {
  read ??= draftsKept()
    .then((all) => {
      const now = drafts.current();
      const next = { ...now };
      for (const one of Array.isArray(all) ? all : []) {
        if (!drafted(one) || typeof one.key !== "string" || !ofTask(one.key)) continue;
        onDiskNow.add(one.key);
        if (touchedHere.has(one.key) || (now[one.key]?.at ?? 0) >= one.at) continue;
        next[one.key] = { words: one.words, base: one.base, at: one.at };
      }
      if (Object.keys(next).some((key) => next[key] !== now[key])) drafts.put(next);
    })
    .catch(() => {})
    .finally(() => {
      readDone = true;
    });
  return read;
};

// A draft the browser had no room for lives only in this window, so the log says so.
export const keepDraft = (id: string, draft: Draft): void => {
  const at = Date.now();
  const kept = ofTask(id) ? { words: draft.words, base: draft.base, at } : { ...draft };
  if (!drafts.put({ ...drafts.current(), [id]: kept }))
    noteTrouble("draftUnkept", id).catch(() => {});
  if (!ofTask(id)) return;
  touchedHere.add(id);
  onDiskNow.add(id);
  toDisk(id, () => draftKeep({ key: id, words: draft.words, base: draft.base, at }));
};

// A draft of a document no longer listed has nothing left to be woven into; a task's is not the list's to judge.
export const keepDraftsOf = (alive: ReadonlySet<string>): void => {
  const now = drafts.current();
  const left = Object.entries(now).filter(([id]) => alive.has(id) || ofTask(id));
  if (left.length < Object.keys(now).length) drafts.put(Object.fromEntries(left));
};

export const letDraftGo = (id: string): void => {
  const here = draftOf(id) !== undefined;
  if (here) {
    const { [id]: _, ...rest } = drafts.current();
    drafts.put(rest);
  }
  if (!ofTask(id)) return;
  touchedHere.add(id);
  if (!(here || onDiskNow.has(id) || (read && !readDone))) return;
  onDiskNow.delete(id);
  toDisk(id, () => draftDrop(id));
};
