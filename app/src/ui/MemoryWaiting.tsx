import { useEffect, useState } from "react";
import { AGENTS_CHANGED, agentsMemoryWaiting, bringMoreAgents } from "../agentsSync";
import type { Folded } from "../core";
import { t } from "../locales";
import { AGENTS_PLUGIN } from "../officialPlugins";

const NONE: ReadonlySet<string> = new Set();

// Only the AGENTS keeper, which the Agents plugin mounts, brings memory in: without it nothing waits.
export function useMemoryWaiting(active: boolean): ReadonlySet<string> {
  const [waiting, setWaiting] = useState<ReadonlySet<string>>(NONE);
  useEffect(() => {
    if (!active || !AGENTS_PLUGIN) {
      setWaiting(NONE);
      return;
    }
    let live = true;
    const look = () =>
      void agentsMemoryWaiting()
        .then((ids) => {
          if (live) setWaiting(new Set(ids));
        })
        .catch(() => undefined);
    look();
    window.addEventListener(AGENTS_CHANGED, look);
    return () => {
      live = false;
      window.removeEventListener(AGENTS_CHANGED, look);
    };
  }, [active]);
  return waiting;
}

export const memoryWaits = (folder: Folded, waiting: ReadonlySet<string>): boolean =>
  !!folder.agents?.mine && !!folder.agents.room && waiting.has(folder.id);

export function BringMemory() {
  return (
    <button
      type="button"
      onClick={bringMoreAgents}
      className="shrink-0 cursor-pointer text-[11.5px] text-accent not-italic hover:underline"
    >
      {t("agentsMoreTitle")}
    </button>
  );
}
