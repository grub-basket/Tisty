import { useEffect, useRef, useState } from "react";
import { onTold } from "../api/events";
import { PICK_UP_AND_RELAY } from "../featureFlags";
import { cardOf, markSeen, type RelayRow, relayCard, seenUntil, unseen } from "../relaying";

export const RELAY_HEARD = ["stirred", "carried", "brought", "relayed"] as const;
/// Rows leave by the clock too (8 hours, a day, a week), so the number is read again now and then.
const LOOKED_AGAIN = 10 * 60_000;

const alike = (was: RelayRow[], got: RelayRow[]): boolean =>
  was.length === got.length &&
  was.every((one, at) => one.task === got[at].task && one.at === got[at].at);

/// How many of the rows Pick up shows came after the last look at it; with the view open, each new row counts as seen.
export function useRelayWaiting(open: boolean): number {
  const [rows, setRows] = useState<RelayRow[]>([]);
  const [seen, setSeen] = useState(seenUntil);
  const asked = useRef(0);

  useEffect(() => {
    if (!PICK_UP_AND_RELAY) return;
    const look = () => {
      const mine = ++asked.current;
      const take = (got: RelayRow[]) => {
        if (mine === asked.current) setRows((was) => (alike(was, got) ? was : got));
      };
      relayCard()
        .then((got) => take(cardOf(got).rows))
        .catch(() => take([]));
    };
    look();
    const heard = RELAY_HEARD.map((name) => onTold(name, look));
    const again = window.setInterval(look, LOOKED_AGAIN);
    return () => {
      window.clearInterval(again);
      asked.current += 1;
      for (const one of heard) void one.then((stop) => stop()).catch(() => {});
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    markSeen(rows);
    setSeen(seenUntil());
  }, [open, rows]);

  return open ? 0 : unseen(rows, seen);
}
