// The real Docs around the real Sheet, so a key pays for what the window does with it, not only the page.
import "tisty-editor/tokens.css";
import "tisty-editor/side.css";
import "/src/index.css";
import { createElement, Profiler } from "react";
import { createRoot } from "react-dom/client";

const BRIDGED = new Set(["doc_placed", "doc_drawn", "doc_placed_near"]);
const DRAWN = new Set(["doc_placed", "doc_drawn"]);
const TITLE = "Un documento largo";
const KEEP_NOW = "tisty:keep-now";
const WHOLE_ASKED = "tisty:whole";
const SAVE_PATIENCE_MS = 5000;
const OPEN_PATIENCE_MS = 60_000;

const errors: string[] = [];
const noted = (where: string) => (event: ErrorEvent | PromiseRejectionEvent) => {
  const why = "reason" in event ? event.reason : (event.error ?? event.message);
  errors.push(`${where}: ${why?.stack ?? why}`);
};
window.addEventListener("error", noted("window"));
window.addEventListener("unhandledrejection", noted("window"));

const bodies = new Map<string, string>();
let file = "";
let awaited = 0;
let saves = 0;
const asked = new Map<string, number>();

const bodyOf = (args: Record<string, unknown> | undefined) => bodies.get(String(args?.id)) ?? "";

const answered = (cmd: string, args: Record<string, unknown> | undefined) => {
  asked.set(cmd, (asked.get(cmd) ?? 0) + 1);
  switch (cmd) {
    case "doc_opened":
      return { body: bodyOf(args), print: `print:${String(args?.id)}:0` };
    case "doc_read":
      return bodyOf(args);
    case "doc_facts":
      return {
        made: 1772668800,
        wrote: 1772755200,
        bytes: new TextEncoder().encode(bodyOf(args)).length,
        author: null,
        editor: null,
        born: null,
        edited: null,
      };
    case "doc_write": {
      const id = String(args?.id);
      bodies.set(id, String(args?.body ?? bodies.get(id) ?? ""));
      if (id === file) saves += 1;
      return { id, title: TITLE, print: `print:${id}:${saves}` };
    }
    default:
      return null;
  }
};

Object.assign(window, {
  __TAURI_INTERNALS__: {
    invoke: async (cmd: string, args: Record<string, unknown> | undefined) => {
      if (!BRIDGED.has(cmd)) return answered(cmd, args);
      awaited += 1;
      try {
        const answer = await fetch("/bridge", { method: "POST", body: JSON.stringify({ cmd, args }) });
        const said = await answer.json();
        if (said && typeof said === "object" && "refused" in said)
          throw new Error(`the core refused ${cmd}: ${said.refused}`);
        return DRAWN.has(cmd) ? new TextEncoder().encode(said).buffer : said;
      } finally {
        awaited -= 1;
      }
    },
    transformCallback: () => 0,
    convertFileSrc: (path: string) => path,
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  },
  __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
});

const { default: Docs } = await import("/src/ui/Docs.tsx");
const { unnavigated } = await import("/src/unnavigated.ts");
window.addEventListener("keydown", unnavigated);

let count = 0;
let root: ReturnType<typeof createRoot> | null = null;
let holder: HTMLElement | null = null;
const ignored = () => {};
const rested = () => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));
const paused = (ms: number) => new Promise((done) => setTimeout(done, ms));

const pageIn = () => holder?.querySelector("iframe")?.contentDocument?.querySelector<HTMLElement>(".page") ?? null;
const writable = () => pageIn()?.getAttribute("contenteditable") === "true";

const until = async (ready: () => boolean, patience: number, what: string) => {
  const end = performance.now() + patience;
  while (!ready()) {
    if (performance.now() > end) throw new Error(`${what} within ${patience} ms`);
    await paused(2);
  }
};

const rendered = (_id: string, _phase: string, ms: number) => {
  (window as { paced?: { rendered: (ms: number) => void } }).paced?.rendered(ms);
};

const open = async (doc: string) => {
  root?.unmount();
  document.getElementById("root")?.replaceChildren();
  errors.length = 0;
  asked.clear();
  saves = 0;
  bodies.delete(file);
  count += 1;
  file = `pace-${String(count).padStart(4, "0")}`;
  bodies.set(file, doc);
  const known = [{ id: `01PACE${count}`, file, title: TITLE, folder: null, archived: false, away: false }];
  holder = document.createElement("div");
  holder.style.cssText = "display:flex;flex-direction:column;width:1000px;height:1400px";
  document.getElementById("root")?.append(holder);
  root = createRoot(holder);
  const began = performance.now();
  root.render(
    createElement(
      Profiler,
      { id: "docs", onRender: rendered },
      createElement(Docs, {
        key: count,
        open: file,
        known,
        onKept: ignored,
        onError: (problem: unknown) =>
          errors.push(`docs: ${problem instanceof Error ? problem.message : JSON.stringify(problem)}`),
      }),
    ),
  );
  await until(() => writable() && awaited === 0, OPEN_PATIENCE_MS, "the window never opened a page to write on");
  await rested();
  return performance.now() - began;
};

const kept = async () => {
  const before = saves;
  window.dispatchEvent(new CustomEvent(KEEP_NOW));
  await until(() => saves > before, SAVE_PATIENCE_MS, "the window kept nothing when asked").catch((error) =>
    errors.push(`harness: ${error.message}`),
  );
  return bodies.get(file) ?? "";
};

const pasted = async (said: string, mark: string) => {
  const page = pageIn();
  if (!page) throw new Error("no page to paste on");
  const held = new DataTransfer();
  held.setData("text/plain", said);
  const began = performance.now();
  const view = page.ownerDocument.defaultView ?? window;
  const asPaste = { inputType: "insertFromPaste", dataTransfer: held, bubbles: true, cancelable: true };
  const paste = new view.InputEvent("beforeinput", asPaste);
  // WebKit drops a dataTransfer given to the constructor, so the event carries it as its own.
  Object.defineProperty(paste, "dataTransfer", { value: held });
  page.dispatchEvent(paste);
  await until(() => awaited === 0 && Boolean(pageIn()?.textContent?.includes(mark)), OPEN_PATIENCE_MS, "the paste never showed");
  await rested();
  return performance.now() - began;
};

const turned = async () => {
  const wasWhole = Boolean(pageIn()?.classList.contains("whole"));
  const began = performance.now();
  window.dispatchEvent(new CustomEvent(WHOLE_ASKED));
  const done = wasWhole
    ? () => !pageIn()?.classList.contains("whole") && writable()
    : () => Boolean(pageIn()?.classList.contains("whole") && pageIn()?.querySelector(".cm-editor"));
  await until(() => awaited === 0 && done(), OPEN_PATIENCE_MS, "the view never turned");
  await rested();
  return performance.now() - began;
};

Object.assign(window, {
  engines: {
    open,
    pasted,
    turned,
    drawn: () => awaited === 0,
    text: kept,
    errors: () => [...errors],
    asked: () => Object.fromEntries(asked),
    consistent: async () => "ok",
    heard: () => [],
    hear: () => {},
  },
  enginesReady: true,
});
