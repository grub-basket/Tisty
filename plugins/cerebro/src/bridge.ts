import type { LinkMethods } from "tisty-api";

const BRIDGE_VERSION = 1;
const CALL_TIMEOUT_MS = 10_000;

type Reply = { kind: "reply"; id: number; ok: boolean; value?: string };

let asked = 0;
const waiting = new Map<number, { done: (value: unknown) => void; refuse: (why: Error) => void }>();

let opened: (port: MessagePort) => void;
const port = new Promise<MessagePort>((done) => {
  opened = done;
});

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function heard(event: MessageEvent) {
  const data: unknown = event.data;
  if (!isRecord(data)) return;
  if (data.kind === "reply") {
    const reply = data as Reply;
    const pending = waiting.get(reply.id);
    if (!pending) return;
    waiting.delete(reply.id);
    if (!reply.ok || typeof reply.value !== "string") return pending.refuse(new Error("refused"));
    try {
      pending.done(JSON.parse(reply.value));
    } catch {
      pending.refuse(new Error("unreadable"));
    }
  } else if (data.kind === "call" && typeof data.id === "number") {
    (event.target as MessagePort).postMessage({ kind: "reply", id: data.id, ok: false });
  }
}

// The host says hello once, on load, with the only port this frame gets: listen before anything else runs.
window.addEventListener("message", (event: MessageEvent) => {
  if (event.source !== window.parent || !isRecord(event.data)) return;
  if (event.data.tisty !== BRIDGE_VERSION || event.data.kind !== "hello") return;
  const given = event.ports[0];
  if (!given) return;
  given.onmessage = heard;
  opened(given);
});

export async function call<M extends keyof LinkMethods>(
  method: M,
  args: LinkMethods[M]["args"],
): Promise<LinkMethods[M]["value"]> {
  const to = await port;
  asked += 1;
  const id = asked;
  return new Promise((done, refuse) => {
    const timer = setTimeout(() => {
      waiting.delete(id);
      refuse(new Error("timeout"));
    }, CALL_TIMEOUT_MS);
    waiting.set(id, {
      done: (value) => {
        clearTimeout(timer);
        done(value as LinkMethods[M]["value"]);
      },
      refuse: (why) => {
        clearTimeout(timer);
        refuse(why);
      },
    });
    to.postMessage({ kind: "call", id, method, args: JSON.stringify(args) });
  });
}
