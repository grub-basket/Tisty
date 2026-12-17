import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { AGENTS_CHANGED } from "../agentsSync";
import { useDeskActsIfAny } from "../desk";
import { fill, perCount, t } from "../locales";
import { saidPlainly } from "../refusal";
import { type Short, shortLeft, skillsShort, skillsToAll } from "../skillMaking";
import { useStored } from "../stored";
import Modal from "./Modal";

interface Props {
  depth: number;
  step: number;
}

export function useShort(): Short[] {
  const [found, setFound] = useState<Short[]>([]);
  const left = useStored(shortLeft);
  useEffect(() => {
    let live = true;
    const look = () => {
      skillsShort()
        .then((all) => live && setFound(all))
        .catch(() => undefined);
    };
    look();
    window.addEventListener(AGENTS_CHANGED, look);
    return () => {
      live = false;
      window.removeEventListener(AGENTS_CHANGED, look);
    };
  }, []);
  return found.filter((one) => !left.includes(one.file));
}

function Review({ short, onClose }: Readonly<{ short: readonly Short[]; onClose: () => void }>) {
  const [trouble, setTrouble] = useState<string | null>(null);
  const desk = useDeskActsIfAny();
  const give = () =>
    skillsToAll(short.map((one) => one.file))
      .then(() => desk?.papersChanged())
      .then(onClose)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  const leave = () => {
    shortLeft.put([...new Set([...shortLeft.current(), ...short.map((one) => one.file)])]);
    onClose();
  };
  return createPortal(
    <Modal title={t("skillsShortTitle")} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">{t("skillsShortWhy")}</p>
      <ul className="mt-2 flex flex-col gap-1.5">
        {short.map((one) => (
          <li key={one.file} className="rounded-md bg-desk px-2.5 py-1.5 text-[13px]">
            <span className="font-medium">{one.name}</span>
            {one.readers.length > 0 && (
              <span className="block text-[11.5px] text-soft">
                {fill("skillsShortReads", one.readers.join(", "))}
              </span>
            )}
          </li>
        ))}
      </ul>
      <p className="mt-3 text-[12.5px] text-soft">{t("skillsShortLeaveSaid")}</p>
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={leave}
          className="rounded-md border border-line px-2.5 py-1 text-[12.5px] text-soft"
        >
          {t("skillsShortLeave")}
        </button>
        <button
          type="button"
          onClick={give}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg"
        >
          {t("skillsShortGive")}
        </button>
      </div>
    </Modal>,
    document.body,
  );
}

export default function SkillsShort({ depth, step }: Readonly<Props>) {
  const short = useShort();
  const [open, setOpen] = useState(false);
  if (short.length === 0) return null;
  return (
    <li className="py-1 pr-2" style={{ paddingLeft: `${8 + depth * step}px` }}>
      <div
        role="status"
        className="flex items-center gap-2 rounded-[10px] border border-hue-amber/40 bg-sheet px-3 py-2"
      >
        <span className="min-w-0 flex-1 text-[12.5px]">
          {perCount("skillsShortMany", short.length)}
        </span>
        <button
          type="button"
          onClick={() => setOpen(true)}
          className="shrink-0 rounded-md bg-accent px-2.5 py-0.5 text-[12.5px] font-semibold text-bg"
        >
          {t("skillsShortReview")}
        </button>
      </div>
      {open && <Review short={short} onClose={() => setOpen(false)} />}
    </li>
  );
}
