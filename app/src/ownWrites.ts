const STEPS = 16;

const stepsByFile = new Map<string, Map<string, string>>();

export const wroteHere = (file: string, was: string | undefined, print: string | undefined) => {
  if (!was || !print || was === print) return;
  const chain = stepsByFile.get(file) ?? new Map<string, string>();
  chain.delete(was);
  chain.set(was, print);
  while (chain.size > STEPS) {
    const oldest = chain.keys().next().value;
    if (oldest === undefined) break;
    chain.delete(oldest);
  }
  stepsByFile.set(file, chain);
};

const told = (heard: unknown): heard is { file: string; was: string; print: string } => {
  const one = heard as Record<string, unknown> | null | undefined;
  return (
    typeof one?.file === "string" && typeof one.was === "string" && typeof one.print === "string"
  );
};

export const heardStirred = (heard: unknown) => {
  if (told(heard)) wroteHere(heard.file, heard.was, heard.print);
};

/** Whether only this app's windows wrote the document from the print last read to the one read now. */
export const ownSince = (file: string, from: string | undefined, to: string | undefined) => {
  const chain = stepsByFile.get(file);
  if (!chain || !from || !to) return false;
  let at = from;
  for (let step = 0; step < chain.size; step++) {
    const next = chain.get(at);
    if (next === undefined) return false;
    if (next === to) return true;
    at = next;
  }
  return false;
};
