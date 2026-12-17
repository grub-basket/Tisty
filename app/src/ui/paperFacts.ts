import { kept } from "tisty-editor/read";
import type { DocFacts } from "../core";
import { stamped } from "../format";
import { perCount } from "../locales";
import { DOC } from "../markdown";

export const held = (pages: number): string => perCount("pagesHeld", pages);

export const counted = (body: string, needle: string): number => body.split(needle).length - 1;

export const dated = (when: number | null, now = new Date()): string =>
  when ? stamped(new Date(when * 1000).toISOString(), now) : "—";

// What a document holds besides its words, each said on its own: its pages, the documents and the files it names.
export const holdsOf = (body: string, facts: DocFacts | null): string[] => {
  const papers = counted(body, DOC);
  const files = [...body.matchAll(/\]\(<?([^)\s>]+)>?/g)].filter((one) => kept(one[1])).length;
  return [
    facts?.pages ? held(facts.pages) : "",
    papers > 0 ? perCount("paperDocs", papers) : "",
    files > 0 ? perCount("paperFiles", files) : "",
  ].filter(Boolean);
};
