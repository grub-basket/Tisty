import { createPortal } from "react-dom";
import type { Afoot as Going, Ready, Underway } from "../core";
import { fill, t, type Word } from "../locales";
import { keepsWords } from "./wordsBack";

interface Alarming {
  error: string;
  stuck: boolean;
  offer: Ready | null;
  underway: Underway | null;
  foot?: HTMLElement | null;
  onTakeMe: () => void;
  onInstall: () => void;
  onDownload?: () => void;
  onClose: () => void;
}

const ACT = "shrink-0 rounded-[10px] border border-line px-2 py-0.5 text-[11.5px] hover:bg-hover";

// A notice that loses nothing is one line: under the open page's words, or at the window's foot.
export function Alarm({
  error,
  stuck,
  offer,
  underway,
  foot,
  onTakeMe,
  onInstall,
  onDownload,
  onClose,
}: Alarming) {
  const line = (
    <div
      data-notice=""
      className={
        foot
          ? "flex w-full items-center gap-x-3 gap-y-1 pb-2 text-[11.5px] leading-snug"
          : "fixed bottom-1.5 left-1/2 z-[60] flex w-max max-w-[min(720px,calc(100vw-2rem))] -translate-x-1/2 items-center gap-x-3 rounded-[10px] border border-hair bg-rail px-3 py-1 text-[11.5px] leading-snug shadow-sm"
      }
    >
      <span aria-hidden="true" className="size-1.5 shrink-0 rounded-full bg-urgent/70" />
      <span title={error} className="line-clamp-2 min-w-0 select-text text-soft">
        {error}
      </span>
      {stuck && (
        <button type="button" onMouseDown={keepsWords} onClick={onTakeMe} className={ACT}>
          {t("stuckTakeMe")}
        </button>
      )}
      {offer?.installs && (
        <button
          type="button"
          onMouseDown={keepsWords}
          disabled={!!underway}
          onClick={onInstall}
          className={ACT}
        >
          {t(
            underway
              ? offer.route === "store"
                ? "updateInstallingStore"
                : "updateInstalling"
              : "updateInstall",
          )}
        </button>
      )}
      {onDownload && (
        <button type="button" onMouseDown={keepsWords} onClick={onDownload} className={ACT}>
          {t("updateFromWeb")}
        </button>
      )}
      <button
        type="button"
        onMouseDown={keepsWords}
        aria-label={t("close")}
        onClick={onClose}
        className="-mr-1 ml-auto shrink-0 rounded-md px-1 text-faint hover:bg-hover hover:text-ink"
      >
        ✕
      </button>
    </div>
  );
  return foot ? createPortal(line, foot) : line;
}

// Only what can lose work stands red at the top, in the window's own band above the page.
export function Loss({ said, onClose }: { said: string; onClose: () => void }) {
  // Its band runs between the sidebar and the window's buttons, so it never covers what is used.
  return (
    <div
      className="pointer-events-none fixed top-1 z-[60] flex justify-center"
      style={{ left: "calc(var(--tisty-side-live, var(--tisty-side, 0px)) + 8px)", right: 132 }}
    >
      <div
        role="alert"
        data-notice=""
        className="pointer-events-auto flex max-w-[640px] min-w-0 items-center gap-2 rounded-md bg-urgent/10 px-2.5 py-1 text-[11.5px] leading-snug text-urgent"
      >
        <span title={said} className="line-clamp-2 min-w-0 select-text">
          {said}
        </span>
        <button
          type="button"
          aria-label={t("close")}
          onClick={onClose}
          className="-mr-1 shrink-0 rounded-md px-1 hover:bg-urgent/10"
        >
          ✕
        </button>
      </div>
    </div>
  );
}

export function Progress({
  settling,
  note,
  afoot,
}: {
  settling: boolean;
  note: string | null;
  afoot: Going | null;
}) {
  return (
    <>
      {settling && (
        <p
          role="status"
          className="pointer-events-none fixed inset-x-0 top-11 z-[60] mx-auto w-fit rounded-md bg-accent-soft px-3 py-1.5 text-[11.5px] text-accent"
        >
          {t("settlingIn")}
        </p>
      )}

      {note && (
        <p
          role="status"
          className="pointer-events-none fixed bottom-5 left-1/2 z-[60] w-fit -translate-x-1/2 rounded-[10px] border border-hair bg-rail px-3.5 py-2 text-[11.5px] text-ink shadow-xl"
        >
          {note}
        </p>
      )}

      {afoot && (
        <p
          role="status"
          aria-live="polite"
          className="pointer-events-none fixed bottom-5 left-1/2 z-[60] w-64 -translate-x-1/2 rounded-[10px] border border-hair bg-rail px-3.5 py-2 text-[11.5px] text-ink shadow-xl"
        >
          <span className="block">
            {fill(`${afoot.stage}On` as Word, afoot.far ? `${afoot.far} %` : "").trim()}
          </span>
          <span className="mt-0.5 block text-[11.5px] text-soft">{t("aWhileYet")}</span>
          <span className="mt-1.5 block h-1 overflow-hidden rounded-full bg-desk">
            <span
              className="block h-full rounded-full bg-accent motion-safe:transition-[width]"
              style={{ width: `${afoot.far}%` }}
            />
          </span>
        </p>
      )}
    </>
  );
}
