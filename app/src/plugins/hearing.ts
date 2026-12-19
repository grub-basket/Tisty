import { onTold } from "../api/events";
import { pluginsHear } from "../api/plugins";
import { PLUGINS } from "../featureFlags";
import { type EventKind, type Hall, isEventKind, openHall } from "./events";

type Unlisten = () => void;

let shared: Hall | null = null;

// One hall for the window: every plugin frame that hears joins it, and the core is heard once for all of them.
export function theHall(): Hall {
  shared ??= hearTheCore();
  return shared;
}

// The core is heard only while some plugin hears a kind, and told which kinds, so it does nothing more until then.
export function hearTheCore(timeoutMs?: number): Hall {
  let stopping: Promise<Unlisten[]> | null = null;
  let latest: string[] = [];
  let sending: Promise<void> = Promise.resolve();
  const hall = openHall(timeoutMs, (kinds: ReadonlySet<EventKind>) => {
    if (!PLUGINS) return;
    latest = [...kinds];
    sending = sending.then(() => pluginsHear(latest)).catch(() => undefined);
    if (kinds.size && !stopping) {
      const coming: Promise<Unlisten[]> = heardFrom(hall).catch(() => {
        if (stopping === coming) stopping = null;
        return [];
      });
      stopping = coming;
    }
    if (!kinds.size && stopping) {
      const going = stopping;
      stopping = null;
      void going.then((all) => {
        for (const one of all) one();
      });
    }
  });
  return hall;
}

const heardFrom = (hall: Hall): Promise<Unlisten[]> =>
  Promise.all([
    onTold("saved", (said) => {
      for (const kind of said.payload ?? []) if (isEventKind(kind)) hall.tell(kind);
    }),
    onTold("brain", () => hall.tell("links")),
    onTold("brought", () => hall.tell("sync")),
  ]);
