import { invoke } from "@tauri-apps/api/core";
import type { Task } from "./core";
import { settled, settledFor } from "./saving";

/** A document that would leave the library with the task being closed. */
export interface Leaving {
  task: string;
  file: string;
  title: string;
}

/** Answers with the files to keep in the library, or null when the person cancels. */
export type Asker = (leaving: Leaving[]) => Promise<string[] | null>;

let asker: Asker | null = null;

export const askWith = (one: Asker | null): void => {
  asker = one;
};

interface Answer {
  staying: string[] | null;
  theirs: number;
}

interface Waiting {
  id: string;
  answer: (answer: Answer) => void;
  fail: (problem: unknown) => void;
  asking?: () => void;
}

// One question at a time: a second asked while the first shows waits for its answer.
let line: Promise<unknown> = Promise.resolve();
const inTurn = (leaving: Leaving[], one: Asker): Promise<string[] | null> => {
  const turn = line.then(() => one(leaving));
  line = turn.catch(() => {});
  return turn;
};

const batches: Record<"done" | "dropped", Waiting[]> = { done: [], dropped: [] };

// Closings that arrive in the same turn, as a whole board closing at once, are asked once.
const asked = async (drop: boolean, waiting: Waiting[]): Promise<void> => {
  try {
    const raw = await invoke<unknown>("docs_leaving", {
      ids: waiting.map((one) => one.id),
      drop,
    });
    // A window without the answer, as a test's stand-in, asks nothing.
    const leaving: Leaving[] = Array.isArray(raw) ? raw : [];
    if (leaving.length && asker) for (const one of waiting) one.asking?.();
    // With no one to ask, nothing is taken from the library.
    const staying = !leaving.length
      ? []
      : asker
        ? await inTurn(leaving, asker)
        : leaving.map((doc) => doc.file);
    for (const one of waiting) {
      const its = new Set(leaving.filter((doc) => doc.task === one.id).map((doc) => doc.file));
      one.answer({
        staying: staying === null ? null : staying.filter((file) => its.has(file)),
        theirs: its.size,
      });
    }
  } catch (problem) {
    for (const one of waiting) one.fail(problem);
  }
};

/** The documents of this task that stay in the library, or null when the closing is called off. */
export const stayingFor = (id: string, drop: boolean): Promise<string[] | null> =>
  answerFor(id, drop).then((one) => one.staying);

const answerFor = (id: string, drop: boolean, asking?: () => void): Promise<Answer> =>
  new Promise((answer, fail) => {
    const batch = batches[drop ? "dropped" : "done"];
    batch.push({ id, answer, fail, asking });
    if (batch.length > 1) return;
    setTimeout(() => {
      const waiting = batch.splice(0);
      void asked(drop, waiting);
    }, 0);
  });

export const docBackToLibrary = (doc: string): Promise<void> =>
  invoke("doc_back_to_library", { doc });
export const docWithTaskAgreed = (doc: string): Promise<void> =>
  invoke("doc_with_task_agreed", { doc });

/// Called off by the person, the task comes back as it was, still open.
// A document leaving with the task is settled before it moves; other saves land behind the closing.
export const closed = async (
  id: string,
  drop: boolean,
  closing: (staying: string[]) => Promise<Task>,
  asking?: () => void,
): Promise<Task> => {
  await settledFor(id);
  const { staying, theirs } = await answerFor(id, drop, asking);
  if (staying === null) return invoke<Task>("task_of", { id });
  // A page closed with the task settles on leaving, after the first wait.
  await (theirs ? settled() : settledFor(id, false));
  return closing(staying);
};
