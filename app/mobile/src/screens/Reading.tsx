import { useEffect, useRef, useState } from "react";
import { designNamed, dressed, readAs, shell } from "tisty-editor/read";
import { type Attached, call, type Drawn, hearBringing, refusalOf } from "../bridge";
import { Backward, Download, Forward } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { useLoaded } from "../tasks";
import { weighed } from "../when";
import { locale, plainly, say, t } from "../words";
import { editedSaid } from "./Docs";

const isDark = (): boolean => document.documentElement.dataset.theme === "dark";

const ON_A_PHONE =
  "html.tall .page{max-width:none;padding:0 0 8px}html,body{background:transparent}" +
  ".picture-bring{display:flex;flex-direction:column;gap:6px;width:100%;margin:4px 0;padding:14px 16px;border:1px dashed currentColor;border-radius:12px;background:transparent;color:inherit;font:inherit;text-align:left;opacity:.8}" +
  ".picture-bring[aria-busy=true]{opacity:.6}.picture-bring .bar{display:block;height:4px;border-radius:2px;background:rgba(127,127,127,.25);overflow:hidden}" +
  ".picture-bring .bar>span{display:block;height:4px;background:currentColor}.picture-bring .bar[hidden]{display:none}";

export type Fetching =
  | { readonly at: "idle" }
  | { readonly at: "loading"; readonly got: number; readonly of: number | null }
  | { readonly at: "failed" };

const IDLE: Fetching = { at: "idle" };

// The same bound as `PICTURED_UP_TO` in papers.rs: a picture past it is never read into the sheet.
export const PICTURED_UP_TO = 16 * 1024 * 1024;
// Said in round megabytes, which the bound above passes.
const PICTURED_SAID = 16_000_000;

const tooBig = (one: Attached): boolean => one.bytes != null && one.bytes > PICTURED_UP_TO;

const share = (fetching: Fetching): number | null =>
  fetching.at === "loading" && fetching.of ? Math.min(1, fetching.got / fetching.of) : null;

export const fetchingSaid = (one: Attached, fetching: Fetching): string => {
  const size = one.bytes == null ? null : weighed(locale(), one.bytes);
  if (one.here) return size === null ? t("mobileAttachSavedPlain") : t("mobileAttachSaved", size);
  if (fetching.at === "loading") {
    const part = share(fetching);
    return part === null
      ? t("mobileAttachWaiting")
      : `${t("mobileAttachWaiting")} ${new Intl.NumberFormat(locale(), { style: "percent" }).format(part)}`;
  }
  if (fetching.at === "failed") return t("mobileAttachFailed");
  return size === null ? t("mobileAttachTapPlain") : t("mobileAttachTap", size);
};

const leafOf = (said: string): string => {
  const path = said.split(/[?#]/)[0] ?? "";
  try {
    return decodeURIComponent(path.split("/").pop() ?? "");
  } catch {
    return path.split("/").pop() ?? "";
  }
};

const KINDS: Record<string, string> = {
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
  avif: "image/avif",
  bmp: "image/bmp",
  svg: "image/svg+xml",
};

const kindFor = (name: string): string =>
  KINDS[name.slice(name.lastIndexOf(".") + 1).toLowerCase()] ?? "application/octet-stream";

// A picture written in the doc is one of its attachments: drawn when the phone has it, brought on a tap when not.
const placePictures = (
  page: Document,
  attachments: readonly Attached[],
  live: () => boolean,
  onBring: (one: Attached) => void,
  onOpen: (one: Attached) => void,
): (() => void)[] => {
  const dropped: (() => void)[] = [];
  for (const img of page.querySelectorAll<HTMLImageElement>(".page img[src]")) {
    const at = img.getAttribute("src") ?? "";
    if (/^(https?|data|blob):/i.test(at)) continue;
    const leaf = leafOf(at);
    const one = attachments.find((each) => leafOf(each.reference) === leaf);
    if (!one) continue;
    img.removeAttribute("src");
    img.dataset.kept = at;
    if (!one.here) {
      img.hidden = true;
      const ask = page.createElement("button");
      ask.type = "button";
      ask.className = "picture-bring";
      ask.dataset.bring = one.reference;
      const name = page.createElement("span");
      name.textContent = img.alt.trim() || one.name;
      const bar = page.createElement("span");
      bar.className = "bar";
      bar.hidden = true;
      bar.append(page.createElement("span"));
      const status = page.createElement("span");
      status.className = "status";
      ask.append(name, bar, status);
      ask.addEventListener("click", () => onBring(one));
      img.after(ask);
      continue;
    }
    if (tooBig(one)) {
      img.hidden = true;
      const ask = page.createElement("button");
      ask.type = "button";
      ask.className = "picture-bring";
      ask.dataset.open = one.reference;
      const name = page.createElement("span");
      name.textContent = img.alt.trim() || one.name;
      const status = page.createElement("span");
      status.className = "status";
      status.textContent = t("mobilePictureTooBig", weighed(locale(), PICTURED_SAID));
      ask.append(name, status);
      ask.addEventListener("click", () => onOpen(one));
      img.after(ask);
      continue;
    }
    call("phone_picture", { reference: one.reference })
      .then((bytes) => {
        if (!live()) return;
        const url = URL.createObjectURL(new Blob([bytes], { type: kindFor(one.reference) }));
        dropped.push(() => URL.revokeObjectURL(url));
        img.src = url;
      })
      .catch(() => {
        if (live()) img.hidden = true;
      });
  }
  return dropped;
};

const showFetching = (
  page: Document | null | undefined,
  attachments: readonly Attached[],
  fetching: Readonly<Record<string, Fetching>>,
) => {
  if (!page) return;
  for (const ask of page.querySelectorAll<HTMLButtonElement>("button[data-bring]")) {
    const one = attachments.find((each) => each.reference === ask.dataset.bring);
    if (!one) continue;
    const now = fetching[one.reference] ?? IDLE;
    const part = share(now);
    ask.setAttribute("aria-busy", String(now.at === "loading"));
    const bar = ask.querySelector<HTMLElement>(".bar");
    if (bar) {
      bar.hidden = now.at !== "loading";
      const fill = bar.firstElementChild as HTMLElement | null;
      if (fill) fill.style.width = `${Math.round((part ?? 0.3) * 100)}%`;
    }
    const status = ask.querySelector(".status");
    if (status) status.textContent = fetchingSaid(one, now);
  }
};

// The sheet is drawn in a frame of its own, so its page styles never reach the phone's screens.
export const Sheet = ({
  doc,
  fetching = {},
  onBring = () => undefined,
  onOpen = () => undefined,
}: {
  doc: Drawn;
  fetching?: Readonly<Record<string, Fetching>>;
  onBring?: (one: Attached) => void;
  onOpen?: (one: Attached) => void;
}) => {
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(0);
  const [shade, setShade] = useState(isDark);
  const bring = useRef(onBring);
  bring.current = onBring;
  const opening = useRef(onOpen);
  opening.current = onOpen;
  const seen = useRef(fetching);
  seen.current = fetching;
  useEffect(() => {
    const turned = () => setShade(isDark());
    window.addEventListener("tisty-theme", turned);
    return () => window.removeEventListener("tisty-theme", turned);
  }, []);
  useEffect(() => {
    const page = frame.current?.contentDocument;
    if (!page) return;
    let live = true;
    const dark = shade;
    page.open();
    page.write(shell(doc.pieces.join(""), dark, ON_A_PHONE));
    page.close();
    page.documentElement.classList.add("tall");
    // The sheet comes inert; a phone must still swipe wide tables and code, but nothing in it navigates.
    page.querySelector(".page")?.removeAttribute("inert");
    const held = (event: Event) => {
      if ((event.target as Element | null)?.closest?.("a, input, button, label, summary"))
        event.preventDefault();
    };
    page.addEventListener("click", held);
    dressed(page, dark, designNamed(doc.design ?? undefined));
    const measure = () => live && page.body && setHeight(page.body.scrollHeight);
    let pictures: (() => void)[] = [];
    const read = readAs(page, {
      say,
      locale: locale(),
      live: () => live,
      brought: () => {
        pictures = placePictures(
          page,
          doc.attachments,
          () => live,
          (one) => bring.current(one),
          (one) => opening.current(one),
        );
        showFetching(page, doc.attachments, seen.current);
      },
    });
    measure();
    read.drawn.then(measure, measure);
    const watching = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    if (page.body) watching?.observe(page.body);
    return () => {
      live = false;
      watching?.disconnect();
      page.removeEventListener("click", held);
      for (const drop of read.kept) drop();
      for (const drop of pictures) drop();
    };
  }, [doc, shade]);
  useEffect(() => {
    showFetching(frame.current?.contentDocument, doc.attachments, fetching);
  }, [doc, fetching]);
  return (
    <iframe
      ref={frame}
      className="sheet-frame"
      title={doc.title}
      style={height ? { height } : undefined}
    />
  );
};

const kindOf = (name: string): string => {
  const cut = name.lastIndexOf(".");
  return cut > 0 ? name.slice(cut + 1, cut + 5).toUpperCase() : "";
};

const useOpening = () => {
  const phone = usePhone();
  return (one: Attached) =>
    void call("phone_open", { reference: one.reference }).catch((thrown) =>
      phone.tell({ text: plainly(refusalOf(thrown)) }),
    );
};

export const AttachmentRow = ({
  one,
  fetching = IDLE,
  onBring,
}: {
  one: Attached;
  fetching?: Fetching;
  onBring: (one: Attached) => void;
}) => {
  const open = useOpening();
  const loading = fetching.at === "loading";
  const part = share(fetching);

  const act = () => {
    if (loading) return;
    if (one.here) {
      open(one);
      return;
    }
    onBring(one);
  };

  return (
    <button type="button" className="attachment" aria-busy={loading} onClick={act}>
      <span className="kind" aria-hidden="true">
        {kindOf(one.reference)}
      </span>
      <span className="attachment-text">
        <span className="ellipsis" style={{ fontSize: 15 }}>
          {one.name}
        </span>
        {loading && (
          <span
            role="progressbar"
            aria-label={t("mobileAttachWaiting")}
            aria-valuemin={part === null ? undefined : 0}
            aria-valuemax={part === null ? undefined : 100}
            aria-valuenow={part === null ? undefined : Math.round(part * 100)}
            className={`progress${part === null ? " unknown" : ""}`}
          >
            <span style={part === null ? undefined : { width: `${Math.round(part * 100)}%` }} />
          </span>
        )}
        <span
          className={`attachment-status${one.here ? " here" : fetching.at === "failed" ? " failed" : ""}`}
        >
          {fetchingSaid(one, fetching)}
        </span>
      </span>
      <span className={`attachment-icon${one.here ? "" : " away"}`}>
        {one.here ? <Forward size={22} /> : <Download size={22} />}
      </span>
    </button>
  );
};

// One download per attachment, whether the row or the picture in the text asked for it.
const useBringing = (here: (kept: Attached) => void) => {
  const phone = usePhone();
  const [fetching, setFetching] = useState<Readonly<Record<string, Fetching>>>({});
  const going = useRef(new Set<string>());
  useEffect(
    () =>
      hearBringing(({ reference, got, of }) =>
        setFetching((all) =>
          all[reference]?.at === "loading"
            ? { ...all, [reference]: { at: "loading", got, of: of ?? null } }
            : all,
        ),
      ),
    [],
  );
  const bring = async (one: Attached) => {
    if (one.here || going.current.has(one.reference)) return;
    going.current.add(one.reference);
    const at = (now: Fetching) => setFetching((all) => ({ ...all, [one.reference]: now }));
    at({ at: "loading", got: 0, of: one.bytes ?? null });
    try {
      const kept = await call("phone_bring", { reference: one.reference, label: one.name });
      at(IDLE);
      here({ ...kept, name: one.name });
      void phone.reload().catch(() => undefined);
    } catch {
      at({ at: "failed" });
    } finally {
      going.current.delete(one.reference);
    }
  };
  return { fetching, bring: (one: Attached) => void bring(one) };
};

export const Reading = ({ nav, id }: { nav: Nav; id: string }) => {
  const phone = usePhone();
  const loaded = useLoaded(() => call("phone_doc", { id }), `${id}:${phone.turn}`);
  const doc = loaded.value;
  const { set } = loaded;
  const now = new Date();

  const here = (kept: Attached) =>
    set(
      (one) =>
        one && {
          ...one,
          attachments: one.attachments.map((each) =>
            each.reference === kept.reference ? kept : each,
          ),
        },
    );
  const { fetching, bring } = useBringing(here);
  const open = useOpening();

  return (
    <>
      <header className="bar">
        <button type="button" className="back" onClick={nav.back}>
          <Backward size={22} width={2.2} />
          {t("docs")}
        </button>
        <span className="tag">{t("mobileReadOnly")}</span>
      </header>
      {loaded.failed && !doc && <p className="empty trouble">{plainly(loaded.failed)}</p>}
      {doc && (
        <main className="reading">
          {(doc.place || doc.edited) && (
            <p className="doc-meta">
              {[doc.place, editedSaid(doc.edited, now)].filter(Boolean).join(" · ")}
            </p>
          )}
          <Sheet doc={doc} fetching={fetching} onBring={bring} onOpen={open} />
          {doc.attachments.length > 0 && (
            <section className="section" style={{ gap: 8 }}>
              <h2 className="section-name">{t("attachTitle")}</h2>
              {doc.attachments.map((one) => (
                <AttachmentRow
                  key={one.reference}
                  one={one}
                  fetching={fetching[one.reference]}
                  onBring={bring}
                />
              ))}
              <p className="note" style={{ margin: 0 }}>
                {t("mobileAttachNote")}
              </p>
            </section>
          )}
        </main>
      )}
    </>
  );
};
