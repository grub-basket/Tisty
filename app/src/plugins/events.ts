import type { Bridge, Fault, Grant } from "./bridge";
import { answered, counted, failed, PING_WITHIN_MS, worked } from "./health";

export const EVENT_KINDS = ["tasks", "docs", "links", "sync"] as const;
export type EventKind = (typeof EVENT_KINDS)[number];
// As long as the watch waits for a ping: a frame busy drawing is slow, not gone.
export const EVENT_TIMEOUT_MS = PING_WITHIN_MS;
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

// The kinds a plugin was let hear, as its open record lists them; any other word is dropped.
export function kindsOf(hears: readonly string[] | undefined): ReadonlySet<EventKind> {
  return new Set((hears ?? []).filter(isEventKind));
}

// One per frame: a plugin has a hidden page and its views, and each hears on its own; its health is the plugin's.
export interface Listener {
  plugin: string;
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

export interface Ward {
  failed(id: string, fault: Fault): unknown;
  worked(id: string): unknown;
}

const HEALTH: Ward = { failed, worked };

// One delivery in flight and one mark of more per plugin and kind: a stuck plugin never piles anything up.
export function openHall(
  timeoutMs = EVENT_TIMEOUT_MS,
  onWants?: (kinds: ReadonlySet<EventKind>) => void,
  ward: Ward = HEALTH,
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
    // An event answered in time shows the plugin works; silence or garbage is a failure told to its health.
    const { plugin, bridge } = line.listener;
    const asked = Date.now();
    bridge
      .call("event", { kind }, timeoutMs)
      .then(
        () => ward.worked(plugin),
        (error: unknown) => {
          const fault = counted(bridge, error, asked, timeoutMs);
          if (fault) ward.failed(plugin, fault);
          else if (answered(error)) ward.worked(plugin);
        },
      )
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
