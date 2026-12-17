import { useCallback, useEffect, useRef, useState } from "react";
import { type Row, type Snapshot, type Task, taskOf } from "./core";
import { rowIn } from "./rows";

interface Held {
  task: Task;
  print?: string;
}

// The task's own view reads it whole: the row the list holds only says when to ask for it again.
export function useOpened(
  selected: string | undefined,
  data: Snapshot | null,
  fail: (problem: unknown) => void,
  choose: (next: (was: string | undefined) => string | undefined) => void,
) {
  const [held, setHeld] = useState<Held | undefined>();
  const [failed, setFailed] = useState<string | undefined>();
  const turn = useRef(0);
  const chosen = useRef(selected);
  chosen.current = selected;
  const now = useRef(held);
  now.current = held;
  const seen = useRef<string | undefined>(undefined);
  const told = useRef(fail);
  told.current = fail;
  const chosenBy = useRef(choose);
  chosenBy.current = choose;

  const put = useCallback((task: Task, print?: string) => {
    turn.current += 1;
    setHeld({ task, print });
  }, []);

  const hold = useCallback(
    (task: Task | Row | undefined, print?: string) => {
      if (task && !("print" in task) && task.id === chosen.current) put(task, print);
    },
    [put],
  );

  const show = useCallback(
    (task: Task | Row) => {
      if (!("print" in task)) put(task);
    },
    [put],
  );

  const print = selected ? rowIn(data, selected)?.print : undefined;

  useEffect(() => {
    if (!selected) {
      seen.current = undefined;
      return;
    }
    const fresh = seen.current !== selected;
    seen.current = selected;
    const mine = now.current?.task.id === selected ? now.current : undefined;
    if (!fresh && mine && (print === undefined || mine.print === print)) return;
    const began = ++turn.current;
    setFailed(undefined);
    taskOf(selected)
      .then((task) => {
        if (!task) throw new Error("gone");
        if (turn.current === began) setHeld({ task, print });
      })
      .catch((problem: unknown) => {
        if (turn.current !== began) return;
        setFailed(selected);
        told.current(problem);
        // Let go of it, so pressing its row again asks anew.
        chosenBy.current((was) => (was === selected ? undefined : was));
      });
  }, [selected, print]);

  const mine = held?.task.id === selected ? held : undefined;
  return {
    held: mine?.task,
    setHeld: hold,
    show,
    waiting: selected !== undefined && !mine && failed !== selected,
  };
}
