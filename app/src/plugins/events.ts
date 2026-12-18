import type { Bridge, Grant } from "./bridge";

export const EVENT_KINDS = ["tasks", "docs", "links", "sync"] as const;
export type EventKind = (typeof EVENT_KINDS)[number];
export const EVENT_TIMEOUT_MS = 2_000;
const HEAR = "events.hear";

export const isEventKind = (said: unknown): said is EventKind =>
  typeof said === "string" && (EVENT_KINDS as readonly string[]).includes(said);

export function kindsHeard(approved: readonly Grant[]): ReadonlySet<EventKind> {
  const kinds = new Set<EventKind>();
  for (const grant of approved) {
    if (grant.permission !== HEAR) continue;
    for (const one of grant.within ?? []) if (isEventKind(one)) kinds.add(one);
  }
  return kinds;
}

export interface Listener {
  bridge: Bridge;
  hears: ReadonlySet<EventKind>;
}

export interface Hall {
  join(id: string, listener: Listener): () => void;
  tell(kind: EventKind): void;
  readonly listening: number;
}

interface Line {
  listener: Listener;
  busy: Set<EventKind>;
  more: Set<EventKind>;
}

// One delivery in flight and one mark of more per plugin and kind: a stuck plugin never piles anything up.
export function openHall(
  timeoutMs = EVENT_TIMEOUT_MS,
  onWants?: (kinds: ReadonlySet<EventKind>) => void,
): Hall {
  const lines = new Map<string, Line>();
  let wanted = "";

  const wantsChanged = () => {
    const kinds = new Set<EventKind>();
    for (const line of lines.values()) for (const kind of line.listener.hears) kinds.add(kind);
    const now = [...kinds].sort((a, b) => a.localeCompare(b)).join(",");
    if (now === wanted) return;
    wanted = now;
    onWants?.(kinds);
  };

  const drop = (id: string) => {
    lines.delete(id);
    wantsChanged();
  };

  const deliver = (id: string, line: Line, kind: EventKind) => {
    line.busy.add(kind);
    line.listener.bridge
      .call("event", { kind }, timeoutMs)
      .catch(() => undefined)
      .finally(() => {
        line.busy.delete(kind);
        if (lines.get(id) !== line || line.listener.bridge.stopped) {
          if (lines.get(id) === line) drop(id);
          return;
        }
        if (line.more.delete(kind)) deliver(id, line, kind);
      });
  };

  return {
    get listening() {
      return lines.size;
    },
    join(id, listener) {
      const line: Line = { listener, busy: new Set(), more: new Set() };
      lines.set(id, line);
      wantsChanged();
      return () => {
        if (lines.get(id) === line) drop(id);
      };
    },
    tell(kind) {
      for (const [id, line] of lines) {
        if (line.listener.bridge.stopped) {
          drop(id);
          continue;
        }
        if (!line.listener.hears.has(kind)) continue;
        if (line.busy.has(kind)) line.more.add(kind);
        else deliver(id, line, kind);
      }
    },
  };
}
