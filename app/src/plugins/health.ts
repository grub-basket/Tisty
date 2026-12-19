import { pluginFailed, pluginsOpen, pluginWorked } from "../api/plugins";
import type { Bridge, Fault } from "./bridge";
import { openPlugins, setOpen } from "./host";

// The watch asks each frame that talks to Tisty whether it is still there; any answer will do.
export const PING_METHOD = "ping";
// Well past a heavy layout on the frame's own thread, such as the brain viewer's first drawing.
export const PING_EVERY_MS = 20_000;
export const PING_WITHIN_MS = 10_000;
const SLEPT_PAST = 2;

const frames = new Map<string, Set<() => void>>();

// Each frame of a plugin, so a stop reaches all of them at once.
export function held(id: string, stop: () => void): () => void {
  const all = frames.get(id) ?? new Set();
  all.add(stop);
  frames.set(id, all);
  return () => {
    all.delete(stop);
    if (all.size === 0 && frames.get(id) === all) frames.delete(id);
  };
}

function stopAll(id: string) {
  for (const stop of [...(frames.get(id) ?? [])]) stop();
}

// A failure is told to Rust and never dropped; what Rust answers decides what the window does with the plugin.
export function failed(id: string, fault: Fault): Promise<void> {
  return pluginFailed(id, fault).then(
    async (said) => {
      if (said === "stopped") {
        stopAll(id);
        setOpen(openPlugins().filter((one) => one.id !== id));
      } else if (said === "restored") {
        stopAll(id);
        setOpen(await pluginsOpen());
      }
    },
    () => undefined,
  );
}

export function worked(id: string): void {
  void pluginWorked(id).catch(() => undefined);
}

// What counts against a plugin from a call of Tisty's: only a frame that talks to Tisty is expected to answer,
// and a wait far past its limit means the computer slept with the timer, so no frame could have answered.
export function counted(
  bridge: Bridge,
  error: unknown,
  asked: number,
  withinMs: number,
): Fault | undefined {
  const fault = faultOf(error);
  if (!fault || bridge.stopped || !bridge.heard) return undefined;
  if (fault === "silent" && Date.now() - asked > withinMs * SLEPT_PAST) return undefined;
  return fault;
}

// Only a reply the plugin sent, even one that says no, shows it is there; a refusal Tisty made before sending shows nothing.
export function answered(error: unknown): boolean {
  return (error as { code?: unknown } | null)?.code === "failed";
}

// What a call of Tisty's to a plugin found: silence and garbage count, any answer at all shows it is there.
export function faultOf(error: unknown): Fault | undefined {
  const code = (error as { code?: unknown } | null)?.code;
  if (code === "timeout") return "silent";
  if (code === "invalid") return "unreadable";
  return undefined;
}

// Only a frame that talks to Tisty is asked; silence or garbage counts, any answer, even a refusal, does not.
export function watched(
  id: string,
  bridge: Bridge,
  everyMs = PING_EVERY_MS,
  withinMs = PING_WITHIN_MS,
): () => void {
  const watch = setInterval(() => {
    if (bridge.stopped || !bridge.heard) return;
    const asked = Date.now();
    bridge.call(PING_METHOD, null, withinMs).catch((error: unknown) => {
      const fault = counted(bridge, error, asked, withinMs);
      if (fault) void failed(id, fault);
    });
  }, everyMs);
  return () => clearInterval(watch);
}
