import { useEffect, useRef, useState } from "react";
import { prepare, ring } from "./chime";
import { complete, letGo, owed, type Task, taskOf } from "./core";
import { fill } from "./locales";
import { saidPlainly } from "./refusal";
import { afoot, landed, paint, taskShown, unpaint } from "./ticking";
import type { Cheered } from "./ui/Cheer";
import Owed from "./ui/Owed";
import type { Chosen } from "./views";

interface Hands {
  chosen: Chosen;
  act: (work: Promise<Task>) => void;
  say: (words: string) => void;
  setError: (text: string | null) => void;
  lookForAStar: () => void;
  cheer?: (task: Cheered) => void;
}

export function useMarking({ chosen, act, say, setError, lookForAStar, cheer }: Hands) {
  const [asking, setAsking] = useState<{
    id: string;
    title: string;
    days: string[];
    summary?: string;
    at?: Chosen;
  } | null>(null);
  const asked = useRef(0);

  useEffect(prepare, []);

  useEffect(() => {
    /// A slow answer must not open a strip over the view the person moved on to.
    asked.current += 1;
    setAsking((was) => (was?.at === chosen ? was : null));
  }, [chosen]);

  const finished = (id: string, title: string, summary?: string) => {
    ring("done");
    paint(id);
    const done = complete(id, undefined, summary, { rung: true, asking: () => unpaint(id) });
    act(done);
    done.then(
      () => landed(id),
      () => unpaint(id),
    );
    done
      .then((task) => {
        // Called off at the question, the task is still open and nothing is said.
        if (task.status === "open") return;
        say(fill("saidDone", title));
        if (task.repeat) return;
        // A part closing alone is said aloud; one that let its own parts go can still take them back.
        letGo(task.id)
          .catch(() => [])
          .then((parts) => (!task.part_of || parts.length) && cheer?.({ ...task, letGo: parts }))
          .catch(() => {});
      })
      .catch(() => {});
    lookForAStar();
  };

  const marking = (id: string, title: string, summary?: string) => {
    if (afoot(id)) return;
    setError(null);
    const mine = ++asked.current;
    const shown = taskShown(id);
    // Only a repeating task with a date can owe missed days, and only those are asked about.
    if (shown && !(shown.repeat && shown.date)) return finished(id, title, summary);
    paint(id);
    owed(id)
      .then((days) => {
        if (!days.length) return finished(id, title, summary);
        unpaint(id);
        // A slow answer must not open a strip over the task the person moved on to.
        if (mine === asked.current) setAsking({ id, title, days, summary });
      })
      .catch((e) => {
        unpaint(id);
        setError(saidPlainly(e));
      });
  };

  // Missed days are chosen on a strip only the task's own view shows, so it is taken there to choose them.
  const markingAway = (id: string, title: string, there: (task: Task) => Chosen) => {
    if (afoot(id)) return;
    setError(null);
    owed(id)
      .then((days) => {
        if (!days.length) return finished(id, title);
        return taskOf(id).then((task) => setAsking({ id, title, days, at: there(task) }));
      })
      .catch((e) => setError(saidPlainly(e)));
  };

  const strip = asking ? (
    <Owed
      days={asking.days}
      onConfirm={(days) => {
        const { id, title } = asking;
        ring("done");
        paint(id);
        const done = complete(id, days, asking.summary, { rung: true, asking: () => unpaint(id) });
        act(done);
        done.then(
          () => landed(id),
          () => unpaint(id),
        );
        done.then((task) => task.status !== "open" && say(fill("saidDone", title))).catch(() => {});
        setAsking(null);
        lookForAStar();
      }}
    />
  ) : null;

  return { asking, marking, markingAway, strip };
}
