import { useEffect, useRef, useState } from "react";
import { designNamed, dressed, readAs, shell } from "tisty-editor/read";
import { type Attached, call, type Drawn, type Progress, refusalOf } from "../bridge";
import { Backward, Download, Forward } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { useLoaded } from "../tasks";
import { weighed } from "../when";
import { locale, say, t } from "../words";
import { editedSaid } from "./Docs";

const isDark = (): boolean => document.documentElement.dataset.theme === "dark";

const ON_A_PHONE =
  "html.tall .page{max-width:none;padding:0 0 8px}html,body{background:transparent}";

// The sheet is drawn in a frame of its own, so its page styles never reach the phone's screens.
export const Sheet = ({ doc }: { doc: Drawn }) => {
  const frame = useRef<HTMLIFrameElement>(null);
  const [height, setHeight] = useState(0);
  const [shade, setShade] = useState(isDark);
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
    const read = readAs(page, { say, locale: locale(), live: () => live });
    measure();
    read.drawn.then(measure, measure);
    const watching = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    if (page.body) watching?.observe(page.body);
    return () => {
      live = false;
      watching?.disconnect();
      page.removeEventListener("click", held);
      for (const drop of read.kept) drop();
    };
  }, [doc, shade]);
  return (
    <iframe
      ref={frame}
      className="sheet-frame"
      title={doc.title}
      style={height ? { height } : undefined}
    />
  );
};

type Fetching =
  | { readonly at: "idle" }
  | { readonly at: "loading"; readonly progress: Progress | null }
  | { readonly at: "failed" };

const kindOf = (name: string): string => {
  const cut = name.lastIndexOf(".");
  return cut > 0 ? name.slice(cut + 1, cut + 5).toUpperCase() : "";
};

const percentOf = (progress: Progress | null): number | null =>
  progress?.of ? Math.min(100, Math.round((progress.got / progress.of) * 100)) : null;

export const AttachmentRow = ({
  one,
  onHere,
}: {
  one: Attached;
  onHere: (one: Attached) => void;
}) => {
  const phone = usePhone();
  const [fetching, setFetching] = useState<Fetching>({ at: "idle" });
  const size = weighed(locale(), one.bytes);
  const loading = fetching.at === "loading";
  const percent = loading ? percentOf(fetching.progress) : null;

  const act = async () => {
    if (loading) return;
    if (one.here) {
      await call("phone_open", { reference: one.reference }).catch((thrown) =>
        phone.tell({ text: t("mobileRefusal", refusalOf(thrown).code) }),
      );
      return;
    }
    setFetching({ at: "loading", progress: null });
    try {
      const kept = await call("phone_bring", {
        reference: one.reference,
        progress: (progress) => setFetching({ at: "loading", progress }),
      });
      setFetching({ at: "idle" });
      onHere(kept);
      void phone.reload().catch(() => undefined);
    } catch {
      setFetching({ at: "failed" });
    }
  };

  const status = one.here
    ? t("mobileAttachSaved", size)
    : loading
      ? percent === null
        ? t("mobileAttachWaiting")
        : t("mobileAttachLoading", percent)
      : fetching.at === "failed"
        ? t("mobileAttachFailed")
        : t("mobileAttachTap", size);

  return (
    <button type="button" className="attachment" aria-busy={loading} onClick={() => void act()}>
      <span className="kind" aria-hidden="true">
        {kindOf(one.name)}
      </span>
      <span className="attachment-text">
        <span className="ellipsis" style={{ fontSize: 15 }}>
          {one.name}
        </span>
        {loading && (
          <span
            role="progressbar"
            aria-label={t("mobileAttachWaiting")}
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent ?? undefined}
            className={`progress${percent === null ? " unknown" : ""}`}
          >
            <span style={percent === null ? undefined : { width: `${percent}%` }} />
          </span>
        )}
        <span
          className={`attachment-status${one.here ? " here" : fetching.at === "failed" ? " failed" : ""}`}
        >
          {status}
        </span>
      </span>
      <span className={`attachment-icon${one.here ? "" : " away"}`}>
        {one.here ? <Forward size={22} /> : <Download size={22} />}
      </span>
    </button>
  );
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

  return (
    <>
      <header className="bar">
        <button type="button" className="back" onClick={nav.back}>
          <Backward size={22} width={2.2} />
          {t("docs")}
        </button>
        <span className="tag">{t("mobileReadOnly")}</span>
      </header>
      {loaded.failed && !doc && (
        <p className="empty trouble">{t("mobileRefusal", loaded.failed.code)}</p>
      )}
      {doc && (
        <main className="reading">
          {(doc.place || doc.edited) && (
            <p className="doc-meta">
              {[doc.place, editedSaid(doc.edited, now)].filter(Boolean).join(" · ")}
            </p>
          )}
          <Sheet doc={doc} />
          {doc.attachments.length > 0 && (
            <section className="section" style={{ gap: 8 }}>
              <h2 className="section-name">{t("attachTitle")}</h2>
              {doc.attachments.map((one) => (
                <AttachmentRow key={one.reference} one={one} onHere={here} />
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
