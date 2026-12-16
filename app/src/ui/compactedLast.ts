import { type Dispatch, type SetStateAction, useEffect, useState } from "react";
import { docCompactedLast, type Filed } from "../core";

// A document marked compacted asks whether its last save was the compaction, so going back can undo it.
export const useCompactedLast = (
  open: Filed | null | undefined,
  marked: unknown,
): [boolean, Dispatch<SetStateAction<boolean>>] => {
  const [compacted, setCompacted] = useState(false);
  useEffect(() => {
    if (!(marked && open)) {
      setCompacted(false);
      return;
    }
    let mine = true;
    docCompactedLast(open.file)
      .then((last) => {
        if (mine) setCompacted(last);
      })
      .catch(() => {
        if (mine) setCompacted(false);
      });
    return () => {
      mine = false;
    };
  }, [open, marked]);
  return [compacted, setCompacted];
};
