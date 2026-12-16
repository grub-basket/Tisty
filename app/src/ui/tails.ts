// Walked from the end by hand: a regex anchored only at `$` starts over at every place and turns quadratic on long runs.
export const runFrom = (text: string, chars: string) => {
  let at = text.length;
  while (at > 0 && chars.includes(text[at - 1])) at--;
  return at;
};

export const breaksFrom = (text: string) => runFrom(text, "\r\n");

export const tailless = (said: string): string => {
  const even = said.replace(/\r\n/g, "\n");
  return even.slice(0, runFrom(even, "\n"));
};

// Equal as `tailless` reads them, without copying either text while neither carries a carriage return.
export const sameTailless = (one: string, other: string): boolean => {
  if (one.includes("\r") || other.includes("\r")) return tailless(one) === tailless(other);
  const end = runFrom(one, "\n");
  return end === runFrom(other, "\n") && one.slice(0, end) === other.slice(0, end);
};

export const unbroken = (text: string) => text.slice(0, breaksFrom(text));

export const feedsFrom = (text: string) => {
  let at = text.length;
  while (at > 0 && text[at - 1] === "\n") {
    at--;
    if (at > 0 && text[at - 1] === "\r") at--;
  }
  return at;
};

export const wordRunFrom = (text: string) => {
  let at = text.trimEnd().length;
  while (at > 0 && !/\s/.test(text[at - 1])) at--;
  return at;
};

export const oneFeedLeft = (text: string) => {
  const from = feedsFrom(text);
  const first = text[from] === "\r" ? 2 : 1;
  return text.length - from > first ? text.slice(0, from + first) : text;
};

export const oneFeedOf = (text: string) => {
  const from = feedsFrom(text);
  return from < text.length ? `${text.slice(0, from)}\n` : text;
};

const BLANK = "&nbsp;";

const pastFeed = (text: string, at: number) => {
  if (text[at - 1] !== "\n") return -1;
  return text[at - 2] === "\r" ? at - 2 : at - 1;
};

export const blanksFrom = (text: string): number | null => {
  const end = text.trimEnd().length;
  let at = end;
  while (text.endsWith(BLANK, at)) {
    const second = pastFeed(text, at - BLANK.length);
    const first = second < 0 ? -1 : pastFeed(text, second);
    if (first < 0) break;
    at = first;
  }
  return at < end ? at : null;
};
