import { type Clashing, docMerge, docOpened, docWrite, type Opened, type Woven } from "./core";
import { draftLanded, draftOf, draftSent, fromDisk, keepDraft, letDraftGo } from "./drafts";
import { kept, landedWords, lostTrack, readAgain, turned, unansweredWords } from "./saving";

const REMEMBERS = 12;

/** `woven`: the body a weave handed the page, which the page may or may not have drawn before its next key. */
export type Read = { text: string; print?: string; unwoven?: boolean; woven?: string };

export const remembered = (held: Map<string, Read>, file: string, read: Read) => {
  held.delete(file);
  held.set(file, read);
  while (held.size > REMEMBERS) {
    const oldest = held.keys().next().value;
    if (oldest === undefined) break;
    held.delete(oldest);
  }
};

export type Left = Opened & { left?: boolean; base?: string };

const tailless = (said: string): string => said.replace(/\r\n/g, "\n").replace(/\n+$/, "");

// Words still unsaved come back first; after a restart a draft does, with the body it was typed over.
export const opening = async (file: string): Promise<Left> => {
  const left = unansweredWords(file);
  if (left !== undefined) return { body: left, print: "", left: true };
  readAgain(file);
  // A crash leaves the draft only on the disk: the window's storage may never have been written.
  await fromDisk();
  const draft = draftOf(file);
  // Opened all the same, so this window holds the file's turn even when the core outlived a reload.
  const opened = await docOpened(file, turned());
  if (!draft) return opened;
  // The save landed and the app went before its draft did: nothing is left to weave.
  if (tailless(opened.body) === tailless(draft.words)) {
    letDraftGo(file);
    return opened;
  }
  // The disk still holds the body they were typed on, or the last save of them landed: the save writes them as any
  // other, and nothing was stirred.
  const now = tailless(opened.body);
  if (now === tailless(draft.base) || draft.sent?.some((one) => now === tailless(one)))
    return { body: draft.words, print: opened.print, left: true, base: opened.body };
  // No print, so the save weaves the words over the body they were typed on instead of writing over the disk.
  return { body: draft.words, print: "", left: true, base: draft.base };
};

const MARK_WAITS_MS = 200;

// The draft's mark goes first, unless the disk is too slow to say so: the save never waits long on it.
const marked = (mark: Promise<void>): Promise<void> =>
  new Promise<void>((done) => {
    const late = setTimeout(done, MARK_WAITS_MS);
    void mark.finally(() => {
      clearTimeout(late);
      done();
    });
  });

const wove = (merged: Woven | Clashing | null): merged is Woven =>
  merged !== null && "body" in merged;

/** How many places clashed, or `null` when standing by mine would put the whole page back; `front` when the properties did too. */
export type Clash = { torn?: number | null; front?: boolean };

type Saved = { fresh: Awaited<ReturnType<typeof docWrite>> | null; woven: Woven | null };

export const savedOnce = (
  id: string,
  text: string,
  mineStands: boolean | undefined,
  read: () => Read | undefined,
) => {
  // Marked as the save is asked for, while the draft still holds these very words: a save waiting behind another
  // would find more typed by the time it goes.
  const mark = draftSent(id, text);
  return kept(id, text, async (turn): Promise<Saved> => {
    await marked(mark);
    const landed = (saved: Saved) => {
      draftLanded(id, text);
      return saved;
    };
    // Words a clash leaves unsaved stay on this computer with the body they were typed over.
    const drafted = (base: string | undefined) => keepDraft(id, { words: text, base: base ?? "" });
    if (mineStands) {
      const merged = await docMerge(id, read()?.text, text, turn, "mine").catch((e) => {
        drafted(read()?.text);
        throw e;
      });
      if (!wove(merged)) throw { code: "documentMoved" };
      return landed({ fresh: null, woven: merged });
    }
    try {
      return landed({
        fresh: await docWrite(id, text, undefined, read()?.print, turn),
        woven: null,
      });
    } catch (e) {
      const refused = e as { code?: string; landed?: number } | null;
      const base = landedWords(id, refused?.landed) ?? read()?.text;
      if (refused?.code !== "documentMoved") throw e;
      if (base === undefined || lostTrack(id, refused.landed)) {
        drafted(base);
        throw e;
      }
      const merged = await docMerge(id, base, text, turn).catch((problem) => {
        drafted(base);
        throw problem;
      });
      // A page that drew the woven words before its next key typed on them, so they are the base it clashed over.
      const handed = read()?.woven;
      const again =
        !wove(merged) && handed !== undefined && handed !== base
          ? await docMerge(id, handed, text, turn).catch(() => merged)
          : merged;
      if (wove(again)) return landed({ fresh: null, woven: again });
      drafted(base);
      const clash = wove(merged) ? null : merged;
      throw { ...refused, torn: clash?.torn, front: clash?.front };
    }
  });
};
