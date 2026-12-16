import { attachPastedAbort, attachPastedPart } from "./core";
import { saidPlainly } from "./refusal";

export const keptAll = async (tries: Promise<string>[], onError: (said: string) => void) => {
  const done = await Promise.allSettled(tries);
  const failed = done.flatMap((one) =>
    one.status === "rejected" ? [saidPlainly(one.reason)] : [],
  );
  if (failed.length) onError([...new Set(failed)].join(" · "));
  return done.flatMap((one) => (one.status === "fulfilled" ? [one.value] : [])).join("\n\n");
};

export const keptInTurn = async (
  tries: readonly (() => Promise<string>)[],
  onError: (said: string) => void,
) => {
  const done: Promise<string>[] = [];
  for (const next of tries) {
    const one = Promise.resolve().then(next);
    done.push(one);
    await one.catch(() => undefined);
  }
  return keptAll(done, onError);
};

// What fits in a document; a bigger one is refused before the window reads it into memory.
export const PASTED_UP_TO = 650 * 1024 * 1024;

export const PASTED_PART = 4 * 1024 * 1024;

const uploadId = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (one) =>
    one.toString(16).padStart(2, "0"),
  ).join("");

const sent = async (one: File, upload: string): Promise<string> => {
  for (let at = 0; ; at += PASTED_PART) {
    const last = at + PASTED_PART >= one.size;
    const bytes = new Uint8Array(await one.slice(at, at + PASTED_PART).arrayBuffer());
    const said = await attachPastedPart(
      { upload, name: one.name, kind: one.type, at, last },
      bytes,
    );
    if (last) return said;
  }
};

const pastedOne = (one: File) => async () => {
  if (one.size > PASTED_UP_TO) throw { code: "attachmentTooBig", name: "650 MB" };
  const upload = uploadId();
  try {
    return await sent(one, upload);
  } catch (problem) {
    await attachPastedAbort(upload).catch(() => undefined);
    throw problem;
  }
};

export const pastedKept = (files: readonly File[], onError: (said: string) => void) =>
  keptInTurn(files.map(pastedOne), onError);
