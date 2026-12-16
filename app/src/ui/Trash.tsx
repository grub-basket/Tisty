import { useCallback, useEffect, useState } from "react";
import { fill, perCount, t } from "../locales";
import { saidPlainly } from "../refusal";
import { sure } from "../sure";
import {
  daysLeft,
  type Thrown,
  TRASH_OPEN,
  trashEmpty,
  trashList,
  trashPurge,
  trashRestore,
} from "../trashing";
import Modal from "./Modal";

interface Props {
  onChanged: () => void;
  onTrouble: (text: string) => void;
}

const QUIET = "rounded-md px-2 py-0.5 text-[12.5px] hover:bg-hover disabled:opacity-50";

const leftOf = (one: Thrown): string => {
  const days = daysLeft(one.until);
  return days === 0 ? t("trashGoesToday") : perCount("trashDaysLeft", days);
};

const besideOf = (one: Thrown): string =>
  [
    one.pages ? perCount("trashPages", one.pages) : "",
    one.tongues ? perCount("trashTongues", one.tongues) : "",
    one.by ? fill("trashBy", one.by) : "",
    leftOf(one),
  ]
    .filter(Boolean)
    .join(" · ");

export default function Trash({ onChanged, onTrouble }: Readonly<Props>) {
  const [rows, setRows] = useState<Thrown[] | null>(null);
  const [busy, setBusy] = useState(false);

  const look = useCallback(
    () =>
      trashList()
        .then(setRows)
        .catch((e) => {
          setRows(null);
          onTrouble(saidPlainly(e));
        }),
    [onTrouble],
  );

  useEffect(() => {
    const opened = () => void look();
    window.addEventListener(TRASH_OPEN, opened);
    return () => window.removeEventListener(TRASH_OPEN, opened);
  }, [look]);

  if (!rows) return null;

  const titled = (one: Thrown) => one.title || t("untitledDoc");

  const done = (work: Promise<unknown>) => {
    setBusy(true);
    return work
      .catch((e) => onTrouble(saidPlainly(e)))
      .finally(() => {
        setBusy(false);
        onChanged();
        void look();
      });
  };

  const purge = async (one: Thrown) => {
    if (await sure(fill("trashPurgeSure", titled(one)))) void done(trashPurge(one.id));
  };

  const empty = async () => {
    if (await sure(perCount("trashEmptySure", rows.length))) void done(trashEmpty());
  };

  return (
    <Modal title={t("trashTitle")} wide onClose={() => setRows(null)} closable>
      <p className="px-1 text-[13px] leading-relaxed text-soft">{t("trashLead")}</p>
      {rows.length === 0 ? (
        <p className="mt-4 px-1 text-[13px] text-faint">{t("trashNothing")}</p>
      ) : (
        <ul className="mt-3 divide-y divide-hair">
          {rows.map((one) => (
            <li key={one.id} className="flex items-center gap-3 px-1 py-2">
              <div className="min-w-0 flex-1">
                <div className="truncate text-[13px]">{titled(one)}</div>
                <div className="truncate text-[11.5px] text-faint">{besideOf(one)}</div>
              </div>
              <button
                type="button"
                disabled={busy}
                onClick={() => void done(trashRestore(one.id))}
                className={`${QUIET} text-accent`}
              >
                {t("trashRestore")}
              </button>
              <button
                type="button"
                disabled={busy}
                onClick={() => void purge(one)}
                className={`${QUIET} text-soft hover:text-ink`}
              >
                {t("trashPurge")}
              </button>
            </li>
          ))}
        </ul>
      )}
      {rows.length > 0 && (
        <div className="mt-4 flex justify-end">
          <button
            type="button"
            disabled={busy}
            onClick={() => void empty()}
            className="rounded-md border border-line px-3 py-1 text-[12.5px] text-urgent hover:bg-hover disabled:opacity-50"
          >
            {t("trashEmptyAll")}
          </button>
        </div>
      )}
    </Modal>
  );
}
