import { type RefObject, useCallback, useEffect, useRef } from "react";
import { saidPlainly } from "../refusal";

export type Notices = { onQuiet?: (said: string) => void; onLoss?: (said: string) => void };

interface Owning extends Notices {
  tell: (problem: unknown) => void;
  onScreen: RefObject<string | null>;
  looked: string | null;
}

// Another document still failing with the same words keeps the notice up: hiding it would hide a real loss.
const stillUnsaved = (unsaved: Map<string, string>, said: string) =>
  [...unsaved.values()].includes(said);

// A notice a document raised leaves with that document; one about its save, with its next good save.
type Owned = {
  onError: (problem: unknown) => void;
  onUnsaved: (id: string, said: string) => void;
  onSaved: (id: string) => void;
};

export function useOwnedNotices({ tell, onQuiet, onLoss, onScreen, looked }: Owning): Owned {
  const raised = useRef(new Map<string, string>());
  const unsaved = useRef(new Map<string, string>());
  const onError = useCallback(
    (problem: unknown) => {
      const said = typeof problem === "string" ? problem : saidPlainly(problem);
      if (onScreen.current) raised.current.set(said, onScreen.current);
      tell(said);
    },
    [tell, onScreen],
  );
  const onUnsaved = useCallback(
    (id: string, said: string) => {
      unsaved.current.set(id, said);
      (onLoss ?? tell)(said);
    },
    [tell, onLoss],
  );
  const onSaved = useCallback(
    (id: string) => {
      const said = unsaved.current.get(id);
      if (said === undefined) return;
      unsaved.current.delete(id);
      if (!stillUnsaved(unsaved.current, said)) onQuiet?.(said);
    },
    [onQuiet],
  );
  useEffect(() => {
    for (const [said, file] of raised.current) {
      if (file === looked) continue;
      raised.current.delete(said);
      if (!stillUnsaved(unsaved.current, said)) onQuiet?.(said);
    }
  }, [looked, onQuiet]);
  return { onError, onUnsaved, onSaved };
}
