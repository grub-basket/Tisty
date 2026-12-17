import { Tick, Unplugged } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { clock } from "../when";
import { locale, t } from "../words";

export const SyncPill = ({ nav }: { nav: Nav }) => {
  const { standing, offline } = usePhone();
  const at = standing?.synced_at ? clock(locale(), new Date(standing.synced_at)) : null;
  const held = offline || Boolean(standing?.needs);
  const said = offline
    ? t("footOffline")
    : standing?.needs
      ? t("mobileUnsynced")
      : (at ?? t("mobileNeverSynced"));
  const full = !held && at ? t("syncResultAt", at) : said;
  return (
    <button
      type="button"
      className={`pill${held ? " off" : ""}`}
      aria-label={full}
      onClick={() => nav.switchTo({ at: "settings" })}
    >
      {held ? <Unplugged size={16} /> : <Tick size={16} />}
      <span aria-hidden="true">{said}</span>
    </button>
  );
};

export const OfflineNote = () => {
  const { offline } = usePhone();
  if (!offline) return null;
  return (
    <div role="status" className="notice">
      <Unplugged size={18} />
      <span>{t("mobileOfflineNote")}</span>
    </div>
  );
};

export const Segmented = ({ nav, on }: { nav: Nav; on: "today" | "lists" }) => (
  <div className="segmented">
    <button
      type="button"
      aria-pressed={on === "today"}
      onClick={() => nav.switchTo({ at: "today" })}
    >
      {t("today")}
    </button>
    <button
      type="button"
      aria-pressed={on === "lists"}
      onClick={() => nav.switchTo({ at: "lists" })}
    >
      {t("lists")}
    </button>
  </div>
);
