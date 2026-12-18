// The real Sheet, for what lives outside the page's writer: the Markdown view and a task's page.
import "tisty-editor/tokens.css";
import "/src/index.css";
import { createElement, useState } from "react";
import { createRoot } from "react-dom/client";
import { t } from "/src/locales";

const BRIDGED = new Set([
  "doc_placed",
  "doc_drawn",
  "doc_placed_near",
  "table_edit",
  "table_written",
  "table_canon",
]);
const DRAWN = new Set(["doc_placed", "doc_drawn"]);

const errors: string[] = [];
const told: string[] = [];
// The notices the page gives on purpose, which the window shows in a bar of its own.
const NOTICES = () => [t("headingIsSection")];
const shown = (notice: string) => {
  const bar = document.createElement("output");
  bar.textContent = notice;
  document.body.append(bar);
};
const noted = (where: string) => (event: ErrorEvent | PromiseRejectionEvent) => {
  const why = "reason" in event ? event.reason : (event.error ?? event.message);
  errors.push(`${where}: ${why?.stack ?? why}`);
};
window.addEventListener("error", noted("window"));
window.addEventListener("unhandledrejection", noted("window"));

let awaited = 0;

Object.assign(window, {
  __TAURI_INTERNALS__: {
    invoke: async (cmd: string, args: unknown) => {
      if (!BRIDGED.has(cmd)) return null;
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

const { default: Sheet } = await import("/src/ui/Sheet.tsx");
const { useWholeKeys } = await import("/src/ui/wholeKeys.ts");
const { unnavigated } = await import("/src/unnavigated.ts");
const { pageReach } = await import("/src/ui/editorReach.ts");
const { pageActions } = await import("/src/editorActions.ts");
const { sifted } = await import("/src/paletteSearch.ts");
window.addEventListener("keydown", unnavigated);

let text = "";
let count = 0;
let root: ReturnType<typeof createRoot> | null = null;

// `shaping` is a task's Secciones, as its window opens the page in it.
type Held = { readonly doc: string; readonly inline: boolean; readonly shaping: boolean; readonly file: string };

const Held = ({ doc, inline, shaping, file }: Held) => {
  const [value, setValue] = useState(doc);
  const { wholeAsked, allAsked } = useWholeKeys(true, !inline);
  return createElement(Sheet, {
    file,
    value,
    label: "harness",
    inline,
    shaping,
    wholeable: !inline,
    wholeAsked,
    allAsked,
    onWrite: (next: string) => {
      text = next;
      setValue(next);
    },
    onFail: (problem: unknown) => {
      // A notice the page gives on purpose is shown, as the window shows it, and is no error.
      if (typeof problem === "string" && NOTICES().includes(problem)) return shown(problem);
      errors.push(`sheet: ${problem instanceof Error ? problem.message : JSON.stringify(problem)}`);
    },
  });
};

const open = async (doc: string, inline = false, shaping = false) => {
  root?.unmount();
  document.getElementById("root")?.replaceChildren();
  errors.length = 0;
  told.length = 0;
  for (const one of document.querySelectorAll("body > output")) one.remove();
  text = doc;
  count += 1;
  const holder = document.createElement("div");
  holder.style.cssText = "display:flex;flex-direction:column;width:900px;height:760px";
  document.getElementById("root")?.append(holder);
  root = createRoot(holder);
  root.render(createElement(Held, { key: count, doc, inline, shaping, file: `case-${count}.md` }));
  const shownPage = () =>
    holder.querySelector("iframe")?.contentDocument?.querySelector(".page[contenteditable='true']");
  const until = Date.now() + 20_000;
  while (!shownPage()) {
    if (Date.now() > until) throw new Error("the sheet never opened a page to write on");
    await new Promise((done) => setTimeout(done, 20));
  }
};

const reached = () => pageActions(pageReach());

Object.assign(window, {
  engines: {
    open,
    reached: () => reached().map((one) => one.key),
    reachedFromAField: () => {
      const field = document.createElement("input");
      document.body.append(field);
      field.focus();
      const keys = reached().map((one) => one.key);
      field.remove();
      return keys;
    },
    reachedBy: (asked: string) => sifted(reached(), asked).map((one) => one.key),
    act: (key: string) => {
      const row = reached().find((one) => one.key === key);
      if (!row) throw new Error(`no action ${key} reaches the page`);
      row.onPick();
    },
    // As the palette does: the rows are read while the page holds the focus, a field of the window takes it, then the act runs.
    actAway: (key: string) =>
      new Promise<void>((done, failed) => {
        const row = reached().find((one) => one.key === key);
        if (!row) return failed(new Error(`no action ${key} reaches the page`));
        const field = document.createElement("input");
        document.body.append(field);
        field.focus();
        setTimeout(() => {
          field.remove();
          row.onPick();
          done();
        }, 80);
      }),
    drawn: () => awaited === 0,
    text: () => text,
    errors: () => [...errors],
    consistent: async () => "ok",
    heard: () => [],
    tell: (said: string) => {
      told.push(said);
    },
    told: () => [...told],
    hear: () => {},
  },
  enginesReady: true,
});
