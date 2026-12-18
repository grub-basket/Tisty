import { useEffect, useState } from "react";
import { call, type Reminding, type Standing, version } from "../bridge";
import { CloudIcon } from "../icons";
import { usePhone } from "../phone";
import { clock } from "../when";
import { locale, plainly, t, type Word } from "../words";

type Look = { title: string; line: string; tone: "" | "warn" | "busy" };

export const lookOf = (
  standing: Standing,
  {
    offline,
    syncing,
    synced,
    needs,
  }: { offline: boolean; syncing: boolean; synced: string | null; needs: string | null },
): Look => {
  const at = standing.synced_at ? clock(locale(), new Date(standing.synced_at)) : null;
  const when = at ? t("syncResultAt", at) : t("mobileNeverSynced");
  if (syncing) return { title: t("syncing_"), line: t("mobileSyncingLine"), tone: "busy" };
  if (needs !== null) return { title: t("mobileUnsynced"), line: t("mobileNewer"), tone: "warn" };
  if (offline) return { title: t("footOffline"), line: when, tone: "warn" };
  const line = at && synced === "nothing" ? t("mobileSyncedNothing", at) : when;
  return { title: t("mobileSynced"), line, tone: "" };
};

const remindersSaid = (one: Reminding | null): Word | null => {
  if (!one) return null;
  if (one.shows) return "mobileRemindersAllowed";
  return one.notifications === "denied" ? "mobileRemindersDenied" : "mobileRemindersAsked";
};

export const Settings = () => {
  const phone = usePhone();
  const { standing, offline, syncing, trouble, needs } = phone;
  const [reminding, setReminding] = useState<Reminding | null>(null);
  const [running, setRunning] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    void call("reminders_standing", {})
      .then((one) => live && setReminding(one))
      .catch(() => undefined);
    void version()
      .then((one) => live && setRunning(one))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, []);
  if (!standing) return null;
  const look = lookOf(standing, phone);
  const unplugged = offline && typeof navigator !== "undefined" && navigator.onLine === false;
  const cantSync = unplugged || syncing || needs !== null;
  const reminders = remindersSaid(reminding);

  // The phone asks only from a tap, never on its own; once refused, neither Android nor iOS asks again.
  const askable = Boolean(reminding && !reminding.shows && reminding.notifications === "prompt");
  const ask = async () => {
    if (!askable) return;
    setReminding(await call("reminders_ask", {}).catch(() => reminding));
  };

  return (
    <>
      <header className="head">
        <h1 className="title">{t("keeping")}</h1>
      </header>
      <main className="settings-scroll">
        {needs !== null && (
          <div role="alert" className="alert">
            <strong>{t("mobileUpdateTitle", needs)}</strong>
            <span>{t("mobileUpdateBody")}</span>
          </div>
        )}

        <section className="card">
          <div className="status">
            <span className={`status-icon ${look.tone}`}>
              <CloudIcon size={22} />
            </span>
            <span className="status-text" role="status">
              <span className="status-title">{look.title}</span>
              <span className="status-line">{look.line}</span>
            </span>
          </div>
          {trouble && !offline && <p className="queued trouble">{plainly(trouble)}</p>}
          <button
            type="button"
            className="primary"
            disabled={cantSync}
            onClick={() => void phone.sync()}
          >
            {syncing ? t("syncing_") : t("syncNow")}
          </button>
        </section>

        <section className="table">
          <h2>{t("mobileThisDevice")}</h2>
          <div className="table-row">
            <span>{t("mobileCloud")}</span>
            <span className="ellipsis">{standing.cloud}</span>
          </div>
          <div className="table-row">
            <span>{t("docs")}</span>
            <span>{standing.docs}</span>
          </div>
          {reminders && askable && (
            <button type="button" className="table-row" onClick={() => void ask()}>
              <span>{t("mobileReminders")}</span>
              <span>{t(reminders)}</span>
            </button>
          )}
          {reminders && !askable && (
            <div className="table-row">
              <span>{t("mobileReminders")}</span>
              <span className={reminding?.shows ? "good" : undefined}>{t(reminders)}</span>
            </div>
          )}
          {running && (
            <div className="table-row">
              <span>{t("pdfVersion")}</span>
              <span>{needs ? t("mobileVersionNewer", running) : running}</span>
            </div>
          )}
        </section>

        <p className="note" style={{ margin: "0 4px" }}>
          {t("mobileLost", t("machineDrop"))}
        </p>
      </main>
    </>
  );
};
