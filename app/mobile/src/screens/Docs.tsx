import { useState } from "react";
import { call, type Folder, type Paper } from "../bridge";
import { Clip, DocTab, FolderIcon, Lens } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { hueOf, useLoaded } from "../tasks";
import { clock, daysFrom } from "../when";
import { locale, t } from "../words";

const RECENT_SHOWN = 20;

const folded = (said: string): string =>
  said
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLocaleLowerCase();

export const editedSaid = (edited: string | null | undefined, now: Date): string => {
  if (!edited) return "";
  const at = new Date(edited);
  const days = daysFrom(now, at);
  if (days === 0) return clock(locale(), at);
  const said = new Intl.RelativeTimeFormat(locale(), { numeric: "auto" });
  if (days > -7) return said.format(days, "day");
  if (days > -30) return said.format(Math.round(days / 7), "week");
  if (days > -365) return said.format(Math.round(days / 30), "month");
  return said.format(Math.round(days / 365), "year");
};

export const chosen = (
  docs: readonly Paper[],
  query: string,
  folder: string | null,
): readonly Paper[] => {
  const sought = folded(query.trim());
  const when = (one: Paper) => (one.edited ? Date.parse(one.edited) : 0);
  const newest = [...docs].sort((a, b) => when(b) - when(a));
  if (sought) return newest.filter((one) => folded(one.title).includes(sought));
  if (folder) return newest.filter((one) => one.folder === folder);
  return newest.slice(0, RECENT_SHOWN);
};

export const Docs = ({ nav }: { nav: Nav }) => {
  const phone = usePhone();
  const papers = useLoaded(() => call("phone_papers", {}), `${phone.turn}`);
  const [query, setQuery] = useState("");
  const [folder, setFolder] = useState<string | null>(null);
  const now = new Date();
  const all = papers.value?.docs ?? [];
  const folders = papers.value?.folders ?? [];
  const names = new Map<string, Folder>(folders.map((one) => [one.id, one]));
  const shown = chosen(all, query, folder);
  const searching = query.trim().length > 0;
  const heading = searching
    ? t("mobileResults")
    : folder
      ? (names.get(folder)?.name ?? "")
      : t("mobileRecent");

  return (
    <>
      <header className="head" style={{ gap: 12 }}>
        <h1 className="title">{t("docs")}</h1>
        <label className="search">
          <Lens size={18} />
          <span className="sr-only">{t("mobileSearchLabel")}</span>
          <input
            type="search"
            enterKeyHint="search"
            autoComplete="off"
            value={query}
            placeholder={t("mobileSearchDocs")}
            onChange={(event) => setQuery(event.target.value)}
          />
        </label>
      </header>
      <main className="scroll">
        {papers.failed && !papers.value && (
          <p className="empty trouble">{t("mobileRefusal", papers.failed.code)}</p>
        )}
        {!searching && folders.length > 0 && (
          <section className="band">
            <h2 className="band-name">{t("paletteFolders")}</h2>
            <div className="folders">
              {folders.map((one) => (
                <button
                  type="button"
                  className="folder"
                  key={one.id}
                  aria-pressed={folder === one.id}
                  onClick={() => setFolder(folder === one.id ? null : one.id)}
                >
                  <span style={{ color: hueOf(one.color) }}>
                    <FolderIcon size={22} />
                  </span>
                  <span className="folder-line">
                    <span>{one.name}</span>
                    <span className="count">
                      {all.filter((paper) => paper.folder === one.id).length}
                    </span>
                  </span>
                </button>
              ))}
            </div>
          </section>
        )}
        {papers.value && (
          <section className="band">
            <h2 className="band-name">{heading}</h2>
            {shown.map((one) => (
              <button
                type="button"
                className="doc-row"
                key={one.id}
                onClick={() => nav.open({ at: "doc", id: one.id })}
              >
                <DocTab size={22} width={1.8} />
                <span className="doc-text">
                  <span className="doc-title ellipsis">{one.title}</span>
                  <span className="doc-meta">
                    {[one.folder ? names.get(one.folder)?.name : null, editedSaid(one.edited, now)]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                </span>
                {one.attachments > 0 && (
                  <span className="clip">
                    <Clip size={14} />
                    {one.attachments}
                  </span>
                )}
              </button>
            ))}
            {searching && shown.length === 0 && (
              <p className="empty">{t("mobileNoMatch", query.trim())}</p>
            )}
          </section>
        )}
      </main>
    </>
  );
};
