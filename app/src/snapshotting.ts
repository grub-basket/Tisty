import { useCallback, useEffect, useRef, useState } from "react";
import { type Snapshot, settleIn, snapshot, type Task } from "./core";
import { adopt, t } from "./locales";
import { saidPlainly } from "./refusal";
import { inPlace, rowIn, settled, withTask } from "./rows";
import { useTicked } from "./ticking";
import { onDayTurn } from "./today";
import { asView, type Chosen } from "./views";
import { knowAgents } from "./who";

interface Hands {
  seen: Chosen;
  reach: number;
  setError: (text: string | null) => void;
}

let placed = 0;

export function useSnapshot({ seen, reach, setError }: Hands) {
  const [data, setData] = useState<Snapshot | null>(null);
  const [settling, setSettling] = useState(true);
  const [stuck, setStuck] = useState(false);

  // Moving between settings sections reads no tasks, so it never reads them again.
  const asked = seen.named === "keeping" ? "keeping" : seen;

  // Anew, every task comes as a new object, so each row is drawn again even if nothing it shows moved.
  const merged = useRef(0);
  const fetched = useCallback(
    (anew: boolean) => {
      const began = merged.current;
      snapshot(asView(typeof asked === "string" ? { named: asked } : asked, reach))
        .then((fresh) => {
          // Asked before an answer was put in its row, it may not hold that answer yet.
          if (merged.current !== began) return void again.current(anew);
          adopt(fresh.locale);
          knowAgents(fresh.agents, {
            tag: fresh.agent_tag,
            hosts: fresh.hosts,
            machines: fresh.machines,
            here: fresh.machine_here,
            clients: fresh.clients,
          });
          setData((was) => (was && !anew ? settled(was, fresh) : fresh));
        })
        .catch((e) => setError(saidPlainly(e)));
    },
    [asked, reach, setError],
  );
  const again = useRef(fetched);
  again.current = fetched;
  const load = useCallback(() => fetched(false), [fetched]);

  const now = useRef(data);
  now.current = data;
  const place = useCallback((task: Task) => {
    const print = `here:${++placed}`;
    const was = now.current;
    const row = was ? rowIn(was, task.id) : undefined;
    if (!was || !row) return { print, asks: true };
    merged.current += 1;
    setData((held) => held && withTask(held, task, print));
    return { print, asks: !inPlace(row, task, was) };
  }, []);

  const latest = useRef(load);
  latest.current = load;

  useEffect(() => {
    settleIn()
      .then((done) => {
        if (done.stuck) {
          const apart = done.stuck.code === "wouldReset" || done.stuck.code === "otherStore";
          setError(apart ? t("stuckApart") : saidPlainly(done.stuck));
          setStuck(apart);
        }
        return done.brought && latest.current();
      })
      .catch((problem) => setError(saidPlainly(problem)))
      .finally(() => setSettling(false));
  }, [setError]);

  useEffect(() => {
    load();
  }, [load]);

  // Past midnight what is due, late or today has moved though no task did.
  useEffect(() => onDayTurn(() => fetched(true)), [fetched]);

  const shown = useTicked(data);

  return { data: shown, load, place, latest, settling, stuck, setStuck };
}
