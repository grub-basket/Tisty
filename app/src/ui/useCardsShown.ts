import { useMemo } from "react";
import type { Filed } from "../core";
import { namesIn } from "../paging";

export const useCardsShown = (
  known: Filed[],
  body: string,
  pages: Filed[],
  here?: string,
  heard?: unknown,
) => {
  const named = useMemo(() => namesIn(body), [body]);
  // A card says what its document is now: new words, a rename, an archive, a deletion or a new page draws it again.
  const docsHeard = useMemo(
    () =>
      named
        .map((file) => {
          const one = known.find((doc) => doc.file === file);
          const wrote = one?.wrote ?? one?.bytes ?? "";
          return one
            ? `${file}:${one.title}:${one.archived}:${one.away}:${one.gone}:${one.pageOf ?? ""}:${wrote}`
            : `${file}:-`;
        })
        .concat(pages.map((one) => `${one.file}:${one.archived}:${one.away}`))
        .join("|"),
    [known, named, pages],
  );
  return useMemo(
    () => ({ docs: true, tasks: true, here, heard: { heard, docsHeard } }),
    [here, heard, docsHeard],
  );
};
