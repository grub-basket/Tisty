import { call, type Reminders, type Standing } from "../bridge";
import { CloudIcon } from "../icons";
import { usePhone } from "../phone";
import { clock, weighed } from "../when";
import { locale, perCount, t, type Word } from "../words";

const CLOUDS: Record<string, string> = {
  google: "Google Drive",
  onedrive: "OneDrive",
  dropbox: "Dropbox",
  webdav: "WebDAV",
};

const REMINDERS: Record<Reminders, Word> = {
  allowed: "mobileRemindersAllowed",
  asked: "mobileRemindersAsked",
  denied: "mobileRemindersDenied",
};

type Look = { title: string; line: string; tone: "" | "warn" | "busy" };

export const lookOf = (
  standing: Standing,
  { offline, syncing, synced }: { offline: boolean; syncing: boolean; synced: string | null },
): Look => {
  const at = standing.synced_at ? clock(locale(), new Date(standing.synced_at)) : null;
  const when = at ? t("syncResultAt", at) : t("mobileNeverSynced");
  if (syncing) return { title: t("syncing_"), line: t("mobileSyncingLine"), tone: "busy" };
  if (standing.needs) return { title: t("mobileUnsynced"), line: t("mobileNewer"), tone: "warn" };
  if (offline) return { title: t("footOffline"), line: when, tone: "warn" };
  const line = at && synced === "nothing" ? t("mobileSyncedNothing", at) : when;
  return { title: t("mobileSynced"), line, tone: "" };
};

export const Settings = () => {
  const phone = usePhone();
  const { standing, offline, syncing, trouble } = phone;
  if (!standing) return null;
  const look = lookOf(standing, phone);
  const unplugged = offline && typeof navigator !== "undefined" && navigator.onLine === false;
  const cantSync = unplugged || syncing || Boolean(standing.needs);
  const cloud = [CLOUDS[standing.provider ?? ""] ?? standing.provider, standing.cloud]
    .filter(Boolean)
    .join(" · ");

  return (
    <>
      <header className="head">
        <h1 className="title">{t("keeping")}</h1>
      </header>
      <main className="settings-scroll">
        {standing.needs && (
          <div role="alert" className="alert">
            <strong>{t("mobileUpdateTitle", standing.needs)}</strong>
            <span>{t("mobileUpdateBody")}</span>
            <button type="button" onClick={() => void call("phone_store", {})}>
              {t("mobileOpenPlay")}
            </button>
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
          {offline && standing.waiting > 0 && (
            <p className="queued">{perCount("mobileQueued", standing.waiting)}</p>
          )}
          {trouble && !offline && (
            <p className="queued trouble">{t("mobileRefusal", trouble.name ?? trouble.code)}</p>
          )}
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
            <span>{cloud}</span>
          </div>
          <div className="table-row">
            <span>{t("docs")}</span>
            <span>
              {standing.docs} · {weighed(locale(), standing.docs_bytes)}
            </span>
          </div>
          <div className="table-row">
            <span>{t("mobileKept")}</span>
            <span>
              {standing.kept} · {weighed(locale(), standing.kept_bytes)}
            </span>
          </div>
          <div className="table-row">
            <span>{t("mobileReminders")}</span>
            <span className={standing.reminders === "allowed" ? "good" : undefined}>
              {t(REMINDERS[standing.reminders])}
            </span>
          </div>
          <div className="table-row">
            <span>{t("pdfVersion")}</span>
            <span>
              {standing.needs ? t("mobileVersionNewer", standing.version) : standing.version}
            </span>
          </div>
        </section>

        <p className="note" style={{ margin: "0 4px" }}>
          {t("mobileLost", t("machineDrop"))}
        </p>
      </main>
    </>
  );
};
