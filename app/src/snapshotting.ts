import { type MutableRefObject, useCallback, useEffect, useRef, useState } from "react";
import { type Snapshot, settleIn, snapshot } from "./core";
import { adopt, t } from "./locales";
import { saidPlainly } from "./refusal";
import { steady } from "./steady";
import { useTicked } from "./ticking";
import { onDayTurn } from "./today";
import { asView, type Chosen } from "./views";
import { knowAgents } from "./who";

interface Hands {
  seen: Chosen;
  reach: number;
  acted: MutableRefObject<string | null>;
  setError: (text: string | null) => void;
}

export function useSnapshot({ seen, reach, acted, setError }: Hands) {
  const [data, setData] = useState<Snapshot | null>(null);
  const [settling, setSettling] = useState(true);
  const [stuck, setStuck] = useState(false);

  // Moving between settings sections reads no tasks, so it never reads them again.
  const asked = seen.named === "keeping" ? "keeping" : seen;

  // Anew, every task comes as a new object, so each row is drawn again even if nothing it shows moved.
  const fetched = useCallback(
    (anew: boolean) => {
      snapshot(asView(typeof asked === "string" ? { named: asked } : asked, reach))
        .then((fresh) => {
          adopt(fresh.locale);
          knowAgents(fresh.agents, {
            tag: fresh.agent_tag,
            hosts: fresh.hosts,
            machines: fresh.machines,
            here: fresh.machine_here,
            clients: fresh.clients,
          });
          setData((was) => (was && !anew ? steady(was, fresh) : fresh));
          acted.current = null;
        })
        .catch((e) => setError(saidPlainly(e)));
    },
    [asked, reach, setError, acted],
  );
  const load = useCallback(() => fetched(false), [fetched]);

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

  return { data: shown, load, latest, settling, stuck, setStuck };
}
