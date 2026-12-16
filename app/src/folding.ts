const ACCENTS = /[\u0300-\u036f]/g;
// Only the width forms take NFKC, which would also read `①` as `1`.
const WIDTH_FORMS = /[\u3000\uff01-\uffee]/gu;
const VOICED_KANA = /[\u3040-\u30ff][\u3099\u309a]/gu;
const KANA = /^[\u3040-\u30ff]$/u;
const DAKUTEN = /^[\u3099\u309a]$/u;

const widened = (text: string): string => text.replace(WIDTH_FORMS, (one) => one.normalize("NFKC"));

export const unaccented = (text: string): string =>
  text.toLowerCase().normalize("NFD").replace(ACCENTS, "");

export const folded = (text: string): string =>
  unaccented(widened(text)).replace(VOICED_KANA, (kana) => kana.normalize("NFC"));

const voiced = (kana: string, mark: string): string | null => {
  if (!KANA.test(kana) || !DAKUTEN.test(mark)) return null;
  const joined = (kana + mark).normalize("NFC");
  return [...joined].length === 1 ? joined : null;
};

const joinedOnto = (chunks: string[], letters: string): boolean => {
  const last = chunks[chunks.length - 1] ?? "";
  const kana = voiced(last.slice(-1), letters);
  if (kana) chunks[chunks.length - 1] = last.slice(0, -1) + kana;
  return kana !== null;
};

/** Folds letter by letter, as Ctrl+F needs; `took` hears each piece and where in the text it began. */
export const foldWith = (text: string, took?: (letters: string, at: number) => void): string => {
  const chunks: string[] = [];
  let at = 0;
  for (const one of text) {
    const letters = folded(one);
    if (letters && !joinedOnto(chunks, letters)) {
      chunks.push(letters);
      took?.(letters, at);
    }
    at += one.length;
  }
  return chunks.join("");
};
