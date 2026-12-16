import { useEffect, useState } from "react";
import { type DocFacts, docFacts } from "../core";

export const useDocFacts = (file: string | undefined, saved: unknown) => {
  const [facts, setFacts] = useState<(Partial<DocFacts> & { file: string }) | null>(null);
  useEffect(() => {
    if (!file) return;
    let gone = false;
    docFacts(file)
      .then((now) => {
        if (!gone) setFacts({ ...now, file });
      })
      // Facts that cannot be read are known to be none, so the title stops keeping room for a day.
      .catch(() => {
        if (!gone) setFacts({ file });
      });
    return () => {
      gone = true;
    };
  }, [file, saved]);
  return facts;
};
