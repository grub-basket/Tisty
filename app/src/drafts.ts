import { type DraftEdit, draftDrop, draftEdits, draftKeep, draftsKept, noteTrouble } from "./core";
import { stored } from "./stored";

/** Words not yet saved, with the body they were typed over, so a restart can still weave them. */
export type Draft = { words: string; base: string; at?: number; sent?: string[] };

const drafted = (one: unknown): one is Draft =>
  typeof (one as Draft | null)?.words === "string" && typeof (one as Draft).base === "string";

const drafts = stored<Record<string, Draft>>("tisty.clashing", (said) =>
  Object.fromEntries(Object.entries(said).filter((one): one is [string, Draft] => drafted(one[1]))),
);

/** A task's page may have no file yet, so its words are kept under the task. */
export const taskKey = (id: string): string => `task:${id}`;

export const ofTask = (key: string): boolean => key.startsWith("task:");

// What is typed into a document goes to the disk at every key and never through the window's storage, which would
// write every draft whole each time.
const typed = new Map<string, Draft>();

// Words typed since a save went out are newer than what it carried, and only the page's own drafts are.
const typedSince = (id: string, words: string): Draft | undefined => {
  const now = typed.get(id);
  return now && now.words !== words ? now : undefined;
};

const newer = (one: Draft | undefined, other: Draft | undefined) =>
  (other?.at ?? 0) > (one?.at ?? 0) ? other : one;

export const draftOf = (id: string): Draft | undefined =>
  newer(drafts.current()[id], typed.get(id));

// The window's storage reaches the disk seconds late, so every draft is also written by the app at once, one write at
// a time. A draft written whole, or a drop, takes the place of whatever still waits; changes still waiting go together.
type Wish =
  | { kind: "whole"; words: string; base: string; at: number }
  | { kind: "edits"; edits: DraftEdit[] }
  | { kind: "sent"; mark: number; at: number; done: () => void }
  | { kind: "landed"; mark: number; at: number }
  | { kind: "drop" };

// A mark that will never be written still lets its save go.
const letGo = (wishes: readonly Wish[]): void => {
  for (const one of wishes) if (one.kind === "sent") one.done();
};

const line = new Map<string, Wish[]>();
const writing = new Map<string, Promise<void>>();
const onDiskNow = new Set<string>();
const touchedHere = new Set<string>();
// What the draft on the disk holds once its line is written, so the next key sends only its own change from it.
const kept = new Map<string, { words: string; base: string }>();
// Only the documents written lately are held, as the window holds what it last read: one pushed out sends its next
// key as a draft written whole.
const KEPT_AT_MOST = 12;
const keptAs = (id: string, words: string, base: string): void => {
  kept.delete(id);
  kept.set(id, { words, base });
  for (const oldest of kept.keys()) {
    if (kept.size <= KEPT_AT_MOST) break;
    kept.delete(oldest);
  }
};
// The saves whose marks wait in the line or reached the disk, oldest first, so a landing needs no draft written whole.
const marks = new Map<string, { mark: number; words: string }[]>();
let marking = 0;
// How many lines follow the draft written whole: past a thousand, it is written whole again so reading it stays quick.
const lines = new Map<string, number>();
const LINES_AT_MOST = 1000;

const sent = (id: string, wish: Wish): Promise<void> => {
  if (wish.kind === "whole") return draftKeep({ key: id, ...wish });
  if (wish.kind === "edits") return draftEdits(id, wish.edits);
  if (wish.kind === "sent")
    return draftEdits(id, [{ at: wish.at, from: 0, to: 0, insert: "", sent: wish.mark }]);
  if (wish.kind === "landed")
    return draftEdits(id, [{ at: wish.at, from: 0, to: 0, insert: "", landed: wish.mark }]);
  return draftDrop(id);
};

// A write that failed leaves the disk unknown, and the changes still waiting were counted from it: they go, up to the
// next draft written whole or drop. A change that failed brings the draft whole again; a whole one would only fail again.
const unsure = (id: string, failed: Wish): void => {
  kept.delete(id);
  marks.delete(id);
  const waiting = line.get(id) ?? [];
  const next = waiting.findIndex((one) => one.kind === "whole" || one.kind === "drop");
  letGo(next >= 0 ? waiting.slice(0, next) : waiting);
  if (next >= 0) return void line.set(id, waiting.slice(next));
  const now = failed.kind === "edits" ? typed.get(id) : undefined;
  line.set(
    id,
    now ? [{ kind: "whole", words: now.words, base: now.base, at: now.at ?? Date.now() }] : [],
  );
  if (now) keptAs(id, now.words, now.base);
};

const drained = async (id: string): Promise<void> => {
  for (;;) {
    const next = line.get(id)?.shift();
    if (!next) {
      line.delete(id);
      writing.delete(id);
      return;
    }
    // A wish that throws at once still leaves the line moving, or `onDisk` would wait on it forever.
    const wrote = await Promise.resolve()
      .then(() => sent(id, next))
      .then(
        () => true,
        () => false,
      );
    if (next.kind === "sent") next.done();
    if (!wrote) unsure(id, next);
  }
};

const toDisk = (id: string, wish: Wish): void => {
  const waiting = line.get(id) ?? [];
  const last = waiting[waiting.length - 1];
  if (wish.kind === "whole" || wish.kind === "drop") {
    letGo(waiting);
    marks.delete(id);
    lines.set(id, 0);
    line.set(id, [wish]);
  } else {
    lines.set(id, (lines.get(id) ?? 0) + (wish.kind === "edits" ? wish.edits.length : 1));
    if (wish.kind === "edits" && last?.kind === "edits") last.edits.push(...wish.edits);
    else line.set(id, [...waiting, wish]);
  }
  if (!writing.has(id)) writing.set(id, drained(id));
};

const CHUNK = 4096;

// How far two texts stay the same from their start, a chunk at a time so a long document is compared natively.
const sameAhead = (was: string, now: string, most: number): number => {
  let at = 0;
  while (at + CHUNK <= most && was.slice(at, at + CHUNK) === now.slice(at, at + CHUNK)) at += CHUNK;
  while (at < most && was.charCodeAt(at) === now.charCodeAt(at)) at += 1;
  return at;
};

// The same from their end.
const sameBehind = (was: string, now: string, most: number): number => {
  const [one, other] = [was.length, now.length];
  let at = 0;
  while (
    at + CHUNK <= most &&
    was.slice(one - at - CHUNK, one - at) === now.slice(other - at - CHUNK, other - at)
  )
    at += CHUNK;
  while (at < most && was.charCodeAt(one - at - 1) === now.charCodeAt(other - at - 1)) at += 1;
  return at;
};

/** The one change that turns `was` into `now`, in UTF-16 units. */
export const changeOf = (was: string, now: string): Omit<DraftEdit, "at"> => {
  const most = Math.min(was.length, now.length);
  // A change never starts or ends between the two halves of one character, or its words could not be told apart.
  const split = (code: number, low: number) => code >= low && code <= low + 0x3ff;
  let head = sameAhead(was, now, most);
  if (head > 0 && split(was.charCodeAt(head - 1), 0xd800)) head -= 1;
  let tail = sameBehind(was, now, most - head);
  if (tail > 0 && split(was.charCodeAt(was.length - tail), 0xdc00)) tail -= 1;
  return { from: head, to: was.length - tail, insert: now.slice(head, now.length - tail) };
};

export const onDisk = async (): Promise<void> => {
  while (writing.size) await Promise.allSettled([...writing.values()]);
};

let read: Promise<void> | null = null;
let readDone = false;

export const fromDisk = (): Promise<void> => {
  read ??= draftsKept()
    .then((all) => {
      const now = drafts.current();
      const next = { ...now };
      for (const one of Array.isArray(all) ? all : []) {
        if (!drafted(one) || typeof one.key !== "string") continue;
        onDiskNow.add(one.key);
        if (touchedHere.has(one.key) || (now[one.key]?.at ?? 0) >= one.at) continue;
        next[one.key] = { words: one.words, base: one.base, at: one.at, sent: one.sent };
      }
      if (Object.keys(next).some((key) => next[key] !== now[key])) drafts.put(next);
    })
    .catch(() => {})
    .finally(() => {
      readDone = true;
    });
  return read;
};

// Only the page's own keys go as changes: any other draft is written whole, and a task's waits for the device.
const onDiskAs = (id: string, words: string, base: string, at: number, whole: boolean) => {
  touchedHere.add(id);
  onDiskNow.add(id);
  const was = kept.get(id);
  keptAs(id, words, base);
  const long = (lines.get(id) ?? 0) >= LINES_AT_MOST;
  if (whole || long || !was || was.base !== base)
    return toDisk(id, { kind: "whole", words, base, at });
  if (was.words !== words)
    toDisk(id, { kind: "edits", edits: [{ at, ...changeOf(was.words, words) }] });
};

// A draft the browser had no room for lives only in this window, so the log says so.
export const keepDraft = (id: string, draft: Draft): void => {
  // A save refused after more was typed holds older words than the draft already on the disk.
  if (typedSince(id, draft.words)) return;
  const at = Date.now();
  typed.delete(id);
  if (!drafts.put({ ...drafts.current(), [id]: { words: draft.words, base: draft.base, at } }))
    noteTrouble("draftUnkept", id).catch(() => {});
  onDiskAs(id, draft.words, draft.base, at, true);
};

/** Words just typed into a document, on the disk before any save is due, so a crash a moment later keeps them. */
export const draftTyped = (id: string, words: string, base: string): void => {
  const at = Date.now();
  typed.set(id, { words, base, at });
  onDiskAs(id, words, base, at, false);
};

/**
 * A save goes out with these words: the draft marks it first, so a crash right after the save lands leaves the next run
 * knowing the disk holds them and writing over it, instead of weaving from the older base into a clash.
 */
export const draftSent = (id: string, words: string): Promise<void> => {
  if (kept.get(id)?.words !== words) return Promise.resolve();
  marking += 1;
  const mark = marking;
  marks.set(id, [...(marks.get(id) ?? []), { mark, words }]);
  return new Promise<void>((done) => toDisk(id, { kind: "sent", mark, at: Date.now(), done }));
};

// A draft of a document no longer listed has nothing left to be woven into; a task's is not the list's to judge.
// One the disk holds stays whole: a list still coming in is no proof the document is gone, and deleting one drops it.
export const keepDraftsOf = (alive: ReadonlySet<string>): void => {
  const now = drafts.current();
  const earlier = (id: string) => onDiskNow.has(id) && !touchedHere.has(id);
  const left = Object.entries(now).filter(([id]) => alive.has(id) || ofTask(id) || earlier(id));
  if (left.length < Object.keys(now).length) drafts.put(Object.fromEntries(left));
};

// The window's storage forgets it.
const unstored = (id: string): boolean => {
  if (drafts.current()[id] === undefined) return false;
  const { [id]: _, ...rest } = drafts.current();
  drafts.put(rest);
  return true;
};

export const letDraftGo = (id: string): void => {
  const here = unstored(id);
  const held = typed.delete(id);
  touchedHere.add(id);
  // Before the disk was read, a draft an earlier run left may be there all the same.
  if (!(here || held || onDiskNow.has(id) || !readDone)) return;
  onDiskNow.delete(id);
  kept.delete(id);
  toDisk(id, { kind: "drop" });
};

/**
 * A save of these words reached the disk: their draft goes. Words typed since keep theirs, now over the words saved,
 * so a restart weaves only what the save did not take.
 */
export const draftLanded = (id: string, words: string): void => {
  const since = typedSince(id, words);
  const disk = kept.get(id);
  const waiting = marks.get(id) ?? [];
  const at = waiting.map((one) => one.words === words).lastIndexOf(true);
  // Its mark is in the draft's line: one more line says it landed, and the words saved become the base.
  if (disk && at >= 0) {
    const { mark } = waiting[at];
    marks.set(id, waiting.slice(at + 1));
    unstored(id);
    toDisk(id, { kind: "landed", mark, at: Date.now() });
    keptAs(id, disk.words, words);
    if (since) typed.set(id, { ...since, base: words });
    else typed.delete(id);
    return;
  }
  if (since) draftTyped(id, since.words, words);
  else letDraftGo(id);
};

/** Words the disk refused for good are set aside elsewhere; words typed after them still need their draft. */
export const draftSetAside = (id: string, words: string): void => {
  if (!typedSince(id, words)) letDraftGo(id);
};
