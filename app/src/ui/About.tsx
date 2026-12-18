import { type ReactNode, useCallback, useEffect, useState } from "react";
import copanda from "../assets/copanda.svg";
import tabear from "../assets/tabear.svg";
import mark from "../assets/tisty-light.svg";
import { heardToday } from "../attention";
import {
  about,
  type About as Build,
  licences,
  notices,
  openLink,
  type Ready,
  type Underway,
  updateAutomatic,
  updateCandidates,
  updateInstall,
  updateReady,
} from "../core";
import { stamped } from "../format";
import { fill, locale, t } from "../locales";
import { offerMoved, saidPlainly } from "../refusal";
import { settingAt } from "../settingsRows";
import { useMinute } from "../today";
import { updateLook, updateSource } from "../updateSources";
import { downloadPage } from "../website";
import Glyph from "./Glyph";
import { nothingFound, waitingOn } from "./Older";
import { Feedback, Note, RowsContext } from "./RowNotes";
import { useCards } from "./useCards";
import Written from "./Written";

const COFFEE = "https://buymeacoffee.com/rgdevment";
const SPONSOR = "https://github.com/sponsors/rgdevment";
const STARS = "https://github.com/rgdevment/Tisty";
const ALTERNATIVE = "https://alternativeto.net/software/tisty/about/";
const RATING = "ms-windows-store://review/?ProductId=9PGVWXD8X93N";
const SHELF = "ms-windows-store://downloadsandupdates";

const TOOLS = [
  {
    icon: copanda,
    name: "CoPanda",
    said: "toolCoPanda",
    at: "https://www.copanda.app/",
  },
  {
    icon: tabear,
    name: "TaBear",
    said: "toolTaBear",
    at: "https://www.tabear.app/",
  },
] as const;

export default function About({
  ready,
  step,
  onError,
  onGaveUp,
  head,
  help,
}: {
  head?: ReactNode;
  help?: ReactNode;
  ready: Ready | null;
  step?: Underway | null;
  onError: (problem: unknown) => void;
  onGaveUp?: () => void;
}) {
  const minute = useMinute();
  const [build, setBuild] = useState<Build | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [asked, setAsked] = useState(false);
  const [stumbled, setStumbled] = useState(false);
  const [said, setSaid] = useState<string | null>(null);
  const [texts, setTexts] = useState<string | null>(null);
  const [looking, setLooking] = useState(false);
  const [found, setFound] = useState<Ready | "none" | null>(null);
  const [source, setSource] = useState<string | null>(null);

  const look = useCallback(() => {
    setTrouble(null);
    about()
      .then(setBuild)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  }, []);

  useEffect(look, [look]);

  // A look made since outlives the answer to an earlier press.
  useEffect(() => {
    setFound(null);
  }, [ready]);

  const offeredVersion = ready?.version;
  useEffect(() => {
    if (offeredVersion !== undefined) setStumbled(false);
  }, [offeredVersion]);

  const cards = useCards(() => {});
  const failed =
    (card: "update" | "candidates" | "autoUpdates" | "lookAlone" | "ownSource") =>
    (problem: unknown) =>
      cards.fail({ card, text: saidPlainly(problem) });

  const lookAgain = () => {
    setLooking(true);
    setFound(null);
    cards.clear("update");
    updateReady("pressed")
      .then((one) => {
        setFound(one ?? "none");
        look();
      })
      .catch(failed("update"))
      .finally(() => setLooking(false));
  };

  const newer = found === "none" ? null : (found ?? ready);
  // A copy that updates itself says it is on the newest one only after a look that got an answer today.
  const looked = build?.standing?.looked;
  const unheard = !build?.keptByTheStore && found !== "none" && !heardToday(looked, minute);

  return (
    <RowsContext.Provider value={cards}>
      <main className="flex flex-col overflow-hidden">
        <div data-tauri-drag-region className="h-9 shrink-0" />
        {/* The whole width scrolls, so the wheel moves the page wherever the pointer is. */}
        <div className="scroller min-h-0 flex-1">
          <div className="mx-auto w-full max-w-[560px] px-6 pb-12">
            {head}
            {build?.sandbox && (
              <p className="mb-4 rounded-[10px] bg-mark-priority px-4 py-3 text-[12.5px] text-ink">
                {fill("inSandbox", build.sandbox)}
              </p>
            )}

            <div className="flex items-center gap-3.5">
              <img src={mark} alt="" className="size-[52px] shrink-0" />
              <span className="min-w-0">
                <h3 className="text-[21px] font-semibold tracking-[-0.015em]">Tisty</h3>
                <span className="mt-px flex items-center gap-2 text-[11.5px] text-faint tabular-nums">
                  <span>{build?.version ?? "—"}</span>
                  <span aria-hidden="true" className="size-[3px] rounded-full bg-line" />
                  <span>{build?.license ?? t("aboutBuild")}</span>
                </span>
              </span>
            </div>

            <div className="mt-4 rounded-[10px] border border-hair bg-panel px-4 py-3.5">
              <p className="flex items-center gap-1.5 text-[10.5px] font-semibold tracking-[0.06em] text-faint uppercase">
                <Glyph name="badge-info" className="size-[13px]" />
                Tisty
              </p>
              <p className="mt-2.5 text-[12.5px] leading-relaxed text-soft">{t("aboutWhat")}</p>
              <p className="mt-1 text-[12.5px] leading-relaxed text-faint">{t("aboutPrivacy")}</p>
              <div className="mt-3 flex flex-wrap gap-1.5">
                <Badge icon="key" said={t("badgeLocal")} />
                <Badge icon="code" said={t("badgeOpen")} />
                <Badge icon="gift" said={t("badgeFree")} />
                <Badge icon="cloud-off" said={t("badgeQuiet")} />
              </div>
            </div>

            {trouble && (
              <div className="mt-4">
                <p role="alert" className="text-[12.5px] leading-relaxed text-urgent">
                  {t("aboutFailed")}
                </p>
                <p className="mt-1 text-[11.5px] leading-relaxed text-faint">{trouble}</p>
                <button type="button" onClick={look} className={`mt-2 ${mild}`}>
                  {t("tryAgain")}
                </button>
              </div>
            )}

            {newer ? (
              <div
                {...settingAt("update")}
                className="mt-5 flex flex-wrap items-center gap-3 rounded-[10px] border border-hair bg-accent-soft px-3.5 py-3"
              >
                <Pip />
                <span className="min-w-0 flex-1">
                  <span className="block text-[13px] font-semibold">
                    {newer.version
                      ? fill("updateThere", newer.version)
                      : t(
                          newer.installs || newer.coming === "paused"
                            ? "updateOffered"
                            : "updateComing",
                        )}
                  </span>
                  {step ? (
                    step.stage === "installing" ? (
                      <span className="mt-0.5 block text-[12.5px] text-soft">
                        {t(newer.route === "store" ? "updateInstallingStore" : "updateInstalling")}
                      </span>
                    ) : (
                      <>
                        <span className="mt-0.5 block text-[12.5px] text-soft">
                          {fill("updateGetting", `${step.far} %`)}
                        </span>
                        <span className="mt-1.5 block h-1 overflow-hidden rounded-full bg-desk">
                          <span
                            className="block h-full rounded-full bg-accent motion-safe:transition-[width]"
                            style={{ width: `${step.far}%` }}
                          />
                        </span>
                      </>
                    )
                  ) : (
                    <span className="mt-0.5 block text-[12.5px] text-soft">
                      {t(newer.installs ? "updateAsk" : waitingOn(newer))}
                    </span>
                  )}
                </span>
                {!step && newer.coming && (
                  <button
                    type="button"
                    onClick={() => openLink(SHELF).catch(onError)}
                    className={mild}
                  >
                    {t("updateOpenShop")}
                  </button>
                )}
                {!step && newer.installs && (
                  <button
                    type="button"
                    disabled={asked}
                    onClick={() => {
                      setAsked(true);
                      updateInstall()
                        // Every other route takes the process with it, and a button handed back there
                        // would only offer an update to a copy on its way out.
                        .then(() => {
                          if (newer.route !== "store") return;
                          setAsked(false);
                          onGaveUp?.();
                          lookAgain();
                        })
                        .catch((problem) => {
                          setAsked(false);
                          setStumbled(true);
                          onGaveUp?.();
                          if (offerMoved(problem)) lookAgain();
                          failed("update")(problem);
                        });
                    }}
                    className="shrink-0 rounded-[10px] bg-accent px-3 py-1.5 text-[12.5px] font-medium text-white disabled:opacity-60"
                  >
                    {t("updateInstall")}
                  </button>
                )}
                {!step &&
                  newer.route !== "store" &&
                  (stumbled || build?.autoFailed === newer.version) && (
                    <button
                      type="button"
                      onClick={() => openLink(downloadPage(locale())).catch(onError)}
                      className={mild}
                    >
                      {t("updateFromWeb")}
                    </button>
                  )}
                {build?.autoFailed === newer.version && (
                  <span className="w-full text-[11.5px] text-faint">
                    {fill("updateAloneFailed", newer.version)}
                  </span>
                )}
                <span className="w-full">
                  <Feedback which="update" />
                </span>
              </div>
            ) : (
              <div {...settingAt("update")} className="mt-5 flex flex-wrap items-center gap-3">
                <Pip ok={!unheard} quiet={unheard} />
                <span className="flex-1 text-[12.5px] text-soft">
                  {looking
                    ? t("lookingNow")
                    : unheard
                      ? looked
                        ? fill("lookLastHeard", stamped(looked, minute))
                        : t("lookNotHeard")
                      : t(
                          found === "none" || !build?.keptByTheStore || build.notSold
                            ? nothingFound(build)
                            : "lookStoreKeeps",
                        )}
                </span>
                <button type="button" disabled={looking} onClick={lookAgain} className={mild}>
                  {t("lookNow")}
                </button>
                <span className="w-full">
                  <Feedback which="update" />
                </span>
              </div>
            )}

            {build?.keptByTheStore && !build.notSold && !build.candidatesApply && (
              <div {...settingAt("candidates")} className="mt-3">
                <span className="block text-[12.5px]">{t("betaTake")}</span>
                <Note kind="na">{t("betaStore")}</Note>
              </div>
            )}

            {build?.autoUpdatesApply && (
              <div {...settingAt("autoUpdates")} className="mt-3">
                <label className="flex cursor-pointer items-start gap-2.5">
                  <input
                    type="checkbox"
                    checked={build.autoUpdates}
                    onChange={(e) => {
                      const wants = e.target.checked;
                      setBuild((was) => (was ? { ...was, autoUpdates: wants } : was));
                      cards.clear("autoUpdates");
                      updateAutomatic(wants)
                        .then(() => cards.tell({ card: "autoUpdates", text: t("settingsKept") }))
                        .catch((problem) => {
                          setBuild((was) => (was ? { ...was, autoUpdates: !wants } : was));
                          failed("autoUpdates")(problem);
                        });
                    }}
                    className="mt-px size-[13px] shrink-0 accent-accent"
                  />
                  <span className="min-w-0">
                    <span className="block text-[12.5px]">{t("autoTake")}</span>
                    <span className="mt-0.5 block text-[11.5px] leading-relaxed text-faint">
                      {t("autoWhy")}
                    </span>
                  </span>
                </label>
                <Feedback which="autoUpdates" />
              </div>
            )}

            {build?.candidatesApply && (
              <div {...settingAt("candidates")} className="mt-3">
                <label className="flex cursor-pointer items-start gap-2.5">
                  <input
                    type="checkbox"
                    checked={build?.candidates ?? false}
                    onChange={(e) => {
                      const wants = e.target.checked;
                      setBuild((was) => (was ? { ...was, candidates: wants } : was));
                      cards.clear("candidates");
                      updateCandidates(wants)
                        .then(() => {
                          cards.tell({ card: "candidates", text: t("settingsKept") });
                          lookAgain();
                        })
                        .catch((problem) => {
                          setBuild((was) => (was ? { ...was, candidates: !wants } : was));
                          failed("candidates")(problem);
                        });
                    }}
                    className="mt-px size-[13px] shrink-0 accent-accent"
                  />
                  <span className="min-w-0">
                    <span className="block text-[12.5px]">{t("betaTake")}</span>
                    <span className="mt-0.5 block text-[11.5px] leading-relaxed text-faint">
                      {t("betaWarns")}
                    </span>
                  </span>
                </label>
                <Feedback which="candidates" />
              </div>
            )}

            {build && (
              <div {...settingAt("lookAlone")} className="mt-3">
                <label className="flex cursor-pointer items-start gap-2.5">
                  <input
                    type="checkbox"
                    checked={build.lookAlone ?? true}
                    onChange={(e) => {
                      const wants = e.target.checked;
                      setBuild((was) => (was ? { ...was, lookAlone: wants } : was));
                      cards.clear("lookAlone");
                      updateLook(wants)
                        .then(() => cards.tell({ card: "lookAlone", text: t("settingsKept") }))
                        .catch((problem) => {
                          setBuild((was) => (was ? { ...was, lookAlone: !wants } : was));
                          failed("lookAlone")(problem);
                        });
                    }}
                    className="mt-px size-[13px] shrink-0 accent-accent"
                  />
                  <span className="min-w-0">
                    <span className="block text-[12.5px]">{t("lookAlone")}</span>
                    <span className="mt-0.5 block text-[11.5px] leading-relaxed text-faint">
                      {t("lookAloneWhy")}
                    </span>
                  </span>
                </label>
                <Feedback which="lookAlone" />
              </div>
            )}

            {build && !build.keptByTheStore && (
              <details {...settingAt("ownSource")} className="mt-3" open={!!build.ownSource}>
                <summary className="cursor-pointer text-[12.5px]">{t("ownSource")}</summary>
                <span className="mt-1 block text-[11.5px] leading-relaxed text-faint">
                  {t("ownSourceWhy")}
                </span>
                <form
                  className="mt-2 flex items-center gap-2"
                  onSubmit={(e) => {
                    e.preventDefault();
                    const said = (source ?? build.ownSource ?? "").trim() || null;
                    cards.clear("ownSource");
                    updateSource(said)
                      .then((kept) => {
                        setBuild((was) => (was ? { ...was, ownSource: kept } : was));
                        setSource(null);
                        cards.tell({ card: "ownSource", text: t("settingsKept") });
                        lookAgain();
                      })
                      .catch(failed("ownSource"));
                  }}
                >
                  <input
                    type="url"
                    inputMode="url"
                    spellCheck={false}
                    aria-label={t("ownSource")}
                    placeholder="https://"
                    value={source ?? build.ownSource ?? ""}
                    onChange={(e) => setSource(e.target.value)}
                    className="min-w-0 flex-1 rounded-[10px] border border-line bg-transparent px-2 py-1 text-[12.5px]"
                  />
                  <button type="submit" className={mild}>
                    {t("ownSourceSave")}
                  </button>
                  {build.ownSource && (
                    <button
                      type="button"
                      className={mild}
                      onClick={() => {
                        cards.clear("ownSource");
                        updateSource(null)
                          .then(() => {
                            setBuild((was) => (was ? { ...was, ownSource: null } : was));
                            setSource(null);
                            cards.tell({ card: "ownSource", text: t("settingsKept") });
                            lookAgain();
                          })
                          .catch(failed("ownSource"));
                      }}
                    >
                      {t("remove")}
                    </button>
                  )}
                </form>
                <Feedback which="ownSource" />
              </details>
            )}

            {help}

            <div {...settingAt("support")}>
              <Rule said={t("supportTitle")} />
              <p className="text-[13px] leading-relaxed text-soft">{t("supportWhy")}</p>
              <div className="mt-2.5 grid grid-cols-2 gap-2.5">
                <Gives
                  wide={!build?.keptByTheStore}
                  said={t("supportStar")}
                  where="github.com/rgdevment/Tisty"
                  onPick={() => openLink(STARS).catch(onError)}
                >
                  <path
                    fill="#e3b341"
                    d="M8 1.2l2.1 4.3 4.7.7-3.4 3.3.8 4.7L8 12l-4.2 2.2.8-4.7L1.2 6.2l4.7-.7L8 1.2z"
                  />
                </Gives>
                {build?.keptByTheStore && (
                  <Gives
                    said={t("supportRate")}
                    where="Microsoft Store"
                    onPick={() => openLink(RATING).catch(onError)}
                  >
                    <path
                      fill="#0078d4"
                      d="M2 3h12a1 1 0 0 1 1 1v7a1 1 0 0 1-1 1H6l-4 3V4a1 1 0 0 1 1-1Z"
                    />
                  </Gives>
                )}
                <Gives
                  said={t("supportSponsor")}
                  where="github.com/sponsors"
                  onPick={() => openLink(SPONSOR).catch(onError)}
                >
                  <path
                    fill="#db61a2"
                    d="M8 14.25 6.84 13.2C2.72 9.47 0 7.01 0 4.5 0 2.42 1.57 1 3.5 1c1.1 0 2.16.51 2.84 1.32h1.32C8.34 1.51 9.4 1 10.5 1 12.43 1 14 2.42 14 4.5c0 2.51-2.72 4.97-6.84 8.7L8 14.25Z"
                  />
                </Gives>
                <Gives
                  said={t("supportCoffee")}
                  where="buymeacoffee.com"
                  onPick={() => openLink(COFFEE).catch(onError)}
                >
                  <path
                    fill="#c8892a"
                    d="M2 5h9v5a3 3 0 0 1-3 3H5a3 3 0 0 1-3-3V5Zm10 0h1.5A2.5 2.5 0 0 1 16 7.5 2.5 2.5 0 0 1 13.5 10H12V5ZM2 14h9v1H2v-1Z"
                  />
                </Gives>
              </div>
            </div>

            <div {...settingAt("tools")}>
              <Rule said={t("otherTools")} />
              {TOOLS.map((tool) => (
                <button
                  key={tool.name}
                  type="button"
                  onClick={() => openLink(tool.at).catch(onError)}
                  className="mb-2 flex w-full items-start gap-3 rounded-[10px] border border-hair px-3.5 py-3 text-left outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent"
                >
                  <img
                    src={tool.icon}
                    alt=""
                    className="mt-px size-7 shrink-0 object-contain dark:drop-shadow-[0_0_1px_rgb(248_250_255/0.9)]"
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block text-[13px] font-semibold">{tool.name}</span>
                    <span className="mt-0.5 block text-[12.5px] leading-relaxed text-soft">
                      {t(tool.said)}
                    </span>
                  </span>
                  <span aria-hidden="true" className="mt-0.5 text-[13px] text-faint">
                    ↗
                  </span>
                </button>
              ))}
            </div>

            {build && (
              <>
                <div className="mt-4 flex flex-wrap gap-2">
                  <Away
                    said={t("aboutSite")}
                    onPick={() => openLink(t("aboutSiteAt")).catch(onError)}
                  />
                  <Away
                    said={t("aboutRepo")}
                    onPick={() => openLink(build.repository).catch(onError)}
                  />
                  <Away
                    said={t("aboutAlternative")}
                    onPick={() => openLink(ALTERNATIVE).catch(onError)}
                  />
                </div>
                <div className="mt-3 flex flex-wrap gap-x-4 gap-y-1 text-[11.5px]">
                  <button
                    type="button"
                    onClick={() => {
                      if (said !== null) return setSaid(null);
                      notices().then(setSaid).catch(onError);
                    }}
                    aria-expanded={said !== null}
                    className="text-faint hover:text-ink"
                  >
                    {t("aboutNotices")}
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      if (texts !== null) return setTexts(null);
                      licences().then(setTexts).catch(onError);
                    }}
                    aria-expanded={texts !== null}
                    className="text-faint hover:text-ink"
                  >
                    {t("aboutLicences")}
                  </button>
                </div>
              </>
            )}
            {said !== null && (
              <Written
                label={t("aboutNotices")}
                text={said}
                onError={onError}
                className="prose mt-2.5 rounded-[10px] border border-hair px-3 py-2 text-[12.5px] leading-relaxed text-soft"
              />
            )}
            {texts !== null && (
              <Written
                label={t("aboutLicences")}
                text={texts}
                onError={onError}
                className="prose mt-2.5 rounded-[10px] border border-hair px-3 py-2 text-[12.5px] leading-relaxed text-soft"
              />
            )}
          </div>
        </div>
      </main>
    </RowsContext.Provider>
  );
}

function Away({ said, onPick }: Readonly<{ said: string; onPick: () => void }>) {
  return (
    <button
      type="button"
      onClick={onPick}
      className="inline-flex items-center gap-1.5 rounded-full border border-line px-3 py-1 text-[12.5px] hover:bg-hover"
    >
      {said}
      <span aria-hidden="true" className="text-faint">
        ↗
      </span>
    </button>
  );
}

const mild =
  "rounded-[10px] border border-line px-2.5 py-1 text-[12.5px] hover:bg-hover disabled:border-hair disabled:bg-hair disabled:text-soft";

function Pip({ ok, quiet }: { ok?: boolean; quiet?: boolean }) {
  return (
    <span
      aria-hidden="true"
      className={`size-2 shrink-0 rounded-full ${
        ok
          ? "bg-hue-green ring-3 ring-hue-green/10"
          : quiet
            ? "bg-line"
            : "bg-accent ring-3 ring-accent-soft"
      }`}
    />
  );
}

function Rule({ said }: { said: string }) {
  return (
    <div className="mt-6 mb-2 flex items-center gap-2.5 text-[11.5px] font-semibold tracking-[0.05em] text-faint uppercase">
      <span>{said}</span>
      <span className="h-px flex-1 bg-hair" />
    </div>
  );
}

function Badge({ icon, said }: { icon: string; said: string }) {
  return (
    <span className="flex items-center gap-1.5 rounded-full border border-hair px-2.5 py-1 text-[11.5px] text-soft">
      <Glyph name={icon} className="size-[13px]" />
      {said}
    </span>
  );
}

function Gives({
  said,
  where,
  wide,
  onPick,
  children,
}: {
  said: string;
  where: string;
  wide?: boolean;
  onPick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onPick}
      className={`flex items-center gap-2.5 rounded-[10px] border border-hair bg-panel px-3 py-2.5 text-left outline-none hover:bg-hover focus-visible:ring-2 focus-visible:ring-accent ${
        wide ? "col-span-2" : ""
      }`}
    >
      <svg viewBox="0 0 16 16" aria-hidden="true" className="size-[17px] shrink-0">
        {children}
      </svg>
      <span className="min-w-0">
        <span className="block text-[12.5px] font-medium">{said}</span>
        <span className="block truncate text-[11.5px] text-faint">{where}</span>
      </span>
    </button>
  );
}
