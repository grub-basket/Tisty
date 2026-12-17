import { useEffect, useId, useState } from "react";
import { type Heard, sealingHeard, sealingPhrase } from "../core";
import { stamped } from "../format";
import { fill, t } from "../locales";
import { doorShut, saidPlainly } from "../refusal";
import { useMinute } from "../today";
import Modal from "./Modal";
import { mild, strong } from "./Rows";

export default function Entering({
  onClose,
  onIn,
  onReconnect,
}: {
  onClose: () => void;
  onIn: () => void;
  onReconnect: () => void;
}) {
  const minute = useMinute();
  const [said, setSaid] = useState("");
  const [heard, setHeard] = useState<Heard[]>([]);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [shut, setShut] = useState(false);
  const onlyHere = useId();
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    sealingHeard()
      .then((said) => setHeard(said ?? []))
      .catch(() => setHeard([]));
  }, []);

  const enter = () => {
    setBusy(true);
    setTrouble(null);
    setShut(false);
    sealingPhrase(said.trim())
      .then(() => {
        setSaid("");
        onIn();
        onClose();
      })
      .catch((e) => {
        setTrouble(saidPlainly(e));
        setShut(doorShut(e));
      })
      .finally(() => setBusy(false));
  };

  return (
    <Modal title={t("enterTitle")} wide onClose={() => !busy && onClose()}>
      <p className="text-[12.5px] leading-relaxed text-soft">{t("enterWhat")}</p>
      <p className="mt-2 text-[11.5px] leading-relaxed text-faint">{t("enterOther")}</p>
      {heard.length > 0 && !shut && (
        <>
          <p className="mt-3 text-[12.5px] leading-relaxed">{t("enterOthers")}</p>
          <ul className="mt-1.5 flex flex-col gap-1 text-[12.5px]">
            {heard.map((one) => (
              <li key={one.device} className="flex gap-2">
                <span className="min-w-0 flex-1 truncate">
                  {[one.name, one.os].filter(Boolean).join(" · ")}
                </span>
                <span className="shrink-0 text-faint">
                  {fill("enterSeen", stamped(new Date(one.at * 1000).toISOString(), minute))}
                </span>
              </li>
            ))}
          </ul>
        </>
      )}
      <p id={onlyHere} className="mt-3 text-[11.5px] font-semibold">
        {t("phraseTypeOnlyHere")}
      </p>
      <textarea
        aria-label={t("enterTitle")}
        aria-describedby={onlyHere}
        value={said}
        onChange={(event) => setSaid(event.target.value)}
        rows={4}
        spellCheck={false}
        autoComplete="off"
        className="mt-1.5 w-full rounded-[10px] border border-line bg-bg px-2.5 py-2 font-mono text-[12.5px]"
      />
      {trouble && (
        <p role="alert" className="mt-2 text-[12.5px] text-urgent">
          {trouble}
        </p>
      )}
      <div className="mt-4 flex flex-wrap justify-end gap-2">
        <button type="button" className={mild} disabled={busy} onClick={onClose}>
          {t("cancel")}
        </button>
        {shut && (
          <button type="button" className={strong} disabled={busy} onClick={onReconnect}>
            {t("stateReconnectDo")}
          </button>
        )}
        <button
          type="button"
          className={shut ? mild : strong}
          disabled={busy || said.trim().length === 0}
          onClick={enter}
        >
          {t("enterGo")}
        </button>
      </div>
    </Modal>
  );
}
