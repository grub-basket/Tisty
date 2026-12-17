const errors: string[] = [];
const noted = (where: string) => (event: ErrorEvent | PromiseRejectionEvent) => {
  const why = "reason" in event ? event.reason : (event.error ?? event.message);
  errors.splice(errors.length, 0, `${where}: ${why?.stack ?? why}`);
};
window.addEventListener("error", noted("window"));
window.addEventListener("unhandledrejection", noted("window"));

const DRAWN = new Set(["doc_placed", "doc_drawn"]);
// How much later than it could the core answers, as on a busy machine, so keys come before their drawings.
let lateBy = 0;
const PICTURE =
  "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAADAAAAAgCAIAAADbtmxLAAAAMklEQVR42u3OQQ0AAAgEoOsfwBCGMJstnA82ApDqeSVCQkJCQkJCQkJCQkJCQkJCQpcWu0j0ppZpK1kAAAAASUVORK5CYII=";

Object.assign(window, {
  __TAURI_INTERNALS__: {
    invoke: async (cmd: string, args: unknown) => {
      if (cmd === "served") {
        if (String((args as { reference?: string }).reference).includes("missing"))
          throw new Error("the harness keeps no picture by that name");
        return PICTURE;
      }
      const answer = await fetch("/bridge", { method: "POST", body: JSON.stringify({ cmd, args }) });
      const said = await answer.json();
      if (lateBy > 0) await new Promise((done) => setTimeout(done, lateBy));
      if (said && typeof said === "object" && "refused" in said)
        throw new Error(`the core refused ${cmd}: ${said.refused}`);
      return DRAWN.has(cmd) ? new TextEncoder().encode(said).buffer : said;
    },
    transformCallback: () => 0,
    convertFileSrc: (path: string) => path,
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  },
});

const { framed, dressedAsWindow } = await import("/src/ui/framed.ts");
const { writtenOn } = await import("/src/ui/pageWriting.ts");
const { docPlaced, docPlacedNear } = await import("/src/placing.ts");
const { wired, worn, fitted } = await import("/src/ui/dressing.ts");
const { diagrams, sheeting } = await import("tisty-editor/read");
const { unnavigated } = await import("/src/unnavigated.ts");
const { sourceAt } = await import("/src/ui/pageSpots.ts");
const { colonPairs } = await import("/src/ui/pageColons.ts");
const { charsAt } = await import("tisty-editor/read");
window.addEventListener("keydown", unnavigated);

const freshen = (sheet: Element, html: string) => {
  for (const name of sheet.getAttributeNames()) if (name !== "class") sheet.removeAttribute(name);
  sheet.className = "page";
  sheet.innerHTML = html;
};

let text = "";
let writer: ReturnType<typeof writtenOn> | null = null;
let frame: HTMLIFrameElement | null = null;
const heard: unknown[] = [];
const told: string[] = [];
const translated: string[] = [];
let listening = false;

const named = (node: Node | null) => {
  if (!node) return "nothing";
  if (node.nodeType === Node.TEXT_NODE) return `text ${JSON.stringify((node as Text).data.slice(0, 40))}`;
  const element = node as Element;
  const marks = ["class", "data-src", "data-at", "contenteditable", "hidden"]
    .filter((name) => element.hasAttribute?.(name))
    .map((name) => `${name}=${JSON.stringify(element.getAttribute(name))}`);
  return [element.nodeName.toLowerCase(), ...marks].join(" ");
};

const pointSaid = (node: Node | null, offset: number) => ({
  node: named(node),
  offset,
  source: node ? sourceAt(text, node, offset) : null,
});

const rangeSaid = (range: AbstractRange) => ({
  from: pointSaid(range.startContainer, range.startOffset),
  to: pointSaid(range.endContainer, range.endOffset),
});

const hearing = (page: Document) => (event: InputEvent) => {
  const held = page.getSelection();
  heard.push({
    inputType: event.inputType,
    data: event.data,
    targets: (event.getTargetRanges?.() ?? []).map(rangeSaid),
    chosen: held?.rangeCount ? rangeSaid(held.getRangeAt(0)) : null,
    caretAt: writer?.caretAt() ?? null,
  });
};

// What was written shows only once the core has drawn it, so the hands ask before they aim a click or set the caret.
let awaited = 0;
let answered = 0;
const drawing = <T>(asked: Promise<T>): Promise<T> => {
  awaited += 1;
  return asked.finally(() => {
    awaited -= 1;
    answered += 1;
  });
};

let answersHeld: (() => void)[] | null = null;
// Whether what the page draws whole waits with the drawings near a key, as it does when a tab is slow to paint.
let redrawsHeld = false;
const heldBack = <T>(answer: Promise<T>): Promise<T> => {
  const waiting = answersHeld;
  if (!waiting) return answer;
  answer.catch(() => {});
  return new Promise<T>((done, failed) => {
    waiting.push(() => answer.then(done, failed));
  });
};
const answersLet = () => {
  const waiting = answersHeld ?? [];
  answersHeld = null;
  redrawsHeld = false;
  for (const one of waiting) one();
};

const reaching = () => ({
  body: text,
  onDoc: () => {},
  onBegin: (at: number, seed: string, near: Element) => writer?.begin(at, seed, near),
  onHintWords: (at: [number, number], hint: HTMLElement) => writer?.hintWords(at, hint),
});

const dressedUp = (page: Document) => {
  wired(page, reaching);
  dressedAsWindow(page);
  fitted(page);
  worn(page, () => true, reaching());
  sheeting(page, () => undefined);
  void diagrams(page, false, () => true).catch(noted("diagrams"));
};

let redrawn = 0;

const writtenIn = (page: Document) => {
  writer = writtenOn(page, {
    text: () => text,
    write: (next) => {
      text = next;
    },
    shown: () => {},
    redraw: (now) => {
      redrawn += 1;
      const turn = redrawn;
      void drawing(
        (redrawsHeld ? heldBack(docPlaced(now)) : docPlaced(now)).then((drawn) => {
          // The app's page drops a drawing that a newer one took the place of, and so does this one.
          if (turn !== redrawn) return;
          const sheet = page.querySelector(".page");
          if (sheet) freshen(sheet, drawn);
          worn(page, () => true, reaching());
          writer?.drawn();
        }),
      );
    },
    near: (...asked) => drawing(heldBack(docPlacedNear(...asked))),
    dressed: () => {},
    translated: (_html, plain) => Promise.resolve(plain),
    // The bench's core answers only drawings: pasted words land as they came, as when the core cannot translate them.
    translator: {
      fromHtml: () => Promise.reject(new Error("the bench's core translates no html")),
      fromText: (said: string) => {
        translated.push(said);
        return Promise.resolve(null);
      },
    },
    ask: () => {},
    blocks: () => {},
    acts: () => {},
  });
  writer.drawn();
  const slot = page.querySelector<HTMLElement>(".page > h1[data-title]");
  if (slot && !text.trim()) {
    page.defaultView?.focus();
    writer.begin(0, "# ", slot);
  }
};

const open = async (body: string) => {
  writer?.stop();
  answersLet();
  frame?.remove();
  errors.length = 0;
  heard.length = 0;
  told.length = 0;
  translated.length = 0;
  text = body;
  const held = document.createElement("iframe");
  held.style.cssText = "display:block;width:900px;height:760px;border:0";
  document.getElementById("root")?.append(held);
  frame = held;
  const html = await docPlaced(text);
  await new Promise<void>((ready) => {
    held.addEventListener("load", function loaded() {
      const page = held.contentDocument;
      const sheet = page?.querySelector(".page");
      if (!page || !sheet) return;
      held.removeEventListener("load", loaded);
      page.defaultView?.addEventListener("error", noted("page"));
      page.defaultView?.addEventListener("unhandledrejection", noted("page"));
      sheet.removeAttribute("inert");
      page.addEventListener("keydown", unnavigated);
      if (listening) page.addEventListener("beforeinput", hearing(page), true);
      dressedUp(page);
      writtenIn(page);
      tracedIn(page);
      ready();
    });
    held.srcdoc = framed(html);
  });
};

// The last keys and compositions the page heard, in order, so a page that never catches up says which path wrote them.
const TRAIL_MOST = 16;
let trail: string[] = [];
const tracedIn = (page: Document) => {
  trail = [];
  const noted = (event: Event) => {
    const input = event as InputEvent;
    const said = "data" in event ? JSON.stringify((event as InputEvent).data ?? "") : "";
    const anchor = page.getSelection()?.anchorNode ?? null;
    const holder = anchor?.nodeType === Node.ELEMENT_NODE ? (anchor as Element) : anchor?.parentElement;
    const at = holder?.closest?.("[data-ghost], [data-at]");
    const where = at?.hasAttribute("data-ghost") ? "ghost" : (at?.getAttribute("data-at") ?? "-");
    const kind = input.inputType ? `:${input.inputType}` : "";
    const composing = input.isComposing ? "*" : "";
    trail = [...trail, `${event.type}${kind}${composing} ${said} @${where}${event.defaultPrevented ? " x" : ""}`].slice(-TRAIL_MOST);
  };
  for (const type of ["compositionstart", "compositionupdate", "compositionend", "beforeinput", "input"])
    page.addEventListener(type, noted, false);
};

const places = (holder: ParentNode) =>
  [...holder.children]
    .filter((one) => one.hasAttribute("data-at"))
    .map((one) => one.getAttribute("data-at"))
    .join(" ");

const consistent = async () => {
  const page = frame?.contentDocument;
  const sheet = page?.querySelector(".page");
  if (!page || !sheet) return "no page";
  const fresh = page.createElement("template");
  fresh.innerHTML = await docPlaced(text);
  const shown = places(sheet);
  const drawn = places(fresh.content);
  if (shown === drawn) return "ok";
  // A page that never catches up says how it ends and what is still on its way, so a flake on CI tells which step fell.
  const tail = [...sheet.children]
    .slice(-2)
    .map((one) => one.outerHTML.replace(/\s+/g, " ").slice(0, 240))
    .join(" | ");
  const left = `${awaited} drawings on their way, ${answersHeld?.length ?? 0} held`;
  return `the page shows [${shown}] but the text draws [${drawn}]; it ends ${tail}; ${left}; the text ends ${JSON.stringify(text.slice(-24))}; it heard ${trail.join(" > ") || "nothing"}`;
};

const CONTAINERS = "details[data-at], blockquote[data-callout][data-at]";

const colonsDrawn = () => {
  const sheet = frame?.contentDocument?.querySelector(".page");
  const coloned = [...(sheet?.querySelectorAll(CONTAINERS) ?? [])].flatMap((one) => {
    const [from = 0, to = 0] = (one.getAttribute("data-at") ?? "").split("-").map(Number);
    const start = text.lastIndexOf("\n", charsAt(text, from) - 1) + 1;
    const line = text.slice(start, text.indexOf("\n", start) < 0 ? text.length : text.indexOf("\n", start));
    const end = charsAt(text, to);
    return /^[ \t>]*:::/.test(line) ? [`${start}-${text.slice(0, end).replace(/\s+$/, "").length}`] : [];
  });
  const paired = colonPairs(text).map(({ from, to }: { from: number; to: number }) => `${from}-${to}`);
  const said = (spans: string[]) => [...spans].sort().join(" ");
  return said(coloned) === said(paired)
    ? "ok"
    : `the core draws [${said(coloned)}] but the editor pairs [${said(paired)}]`;
};

Object.assign(window, {
  engines: {
    open,
    consistent,
    colonsDrawn,
    drawn: () => awaited === 0,
    text: () => text,
    caret: () => writer?.caretAt() ?? null,
    shown: () => frame?.contentDocument?.querySelector<HTMLElement>(".page")?.innerText ?? "",
    errors: () => [...errors],
    heard: () => [...heard],
    tell: (said: string) => {
      told.push(said);
    },
    told: () => [...told],
    translated: () => [...translated],
    lately: () =>
      `${awaited} drawings on their way, ${answersHeld?.length ?? 0} held; it heard ${trail.join(" > ") || "nothing"}`,
    hear: () => {
      listening = true;
    },
    hold: (redraws = false) => {
      answersHeld ??= [];
      redrawsHeld = redraws;
    },
    letOne: () => answersHeld?.shift()?.(),
    letGo: answersLet,
    holding: () => answersHeld?.length ?? 0,
    answered: () => answered,
    late: (ms: number) => {
      lateBy = ms;
    },
  },
  enginesReady: true,
});
