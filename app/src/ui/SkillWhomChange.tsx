import { useState } from "react";
import { useDeskActsIfAny } from "../desk";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import { skillWhom, type Whom, whomOfLevel } from "../skillMaking";
import Modal from "./Modal";
import SkillWhom from "./SkillWhom";

interface Props {
  file: string;
  name: string;
  level: string;
  start?: Whom;
  onClose: () => void;
}

export default function SkillWhomChange({ file, name, level, start, onClose }: Readonly<Props>) {
  const [whom, setWhom] = useState<Whom>(start ?? whomOfLevel(level));
  const [trouble, setTrouble] = useState<string | null>(null);
  const same = whom === whomOfLevel(level);
  const desk = useDeskActsIfAny();
  const save = () =>
    skillWhom(file, whom)
      .then(() => desk?.papersChanged())
      .then(onClose)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  return (
    <Modal title={fill("skillWhomTitle", name)} wide onClose={onClose}>
      <SkillWhom name={name} from={level} whom={whom} onWhom={setWhom} />
      <p className="mt-3 text-[12.5px] text-soft">{t("skillWhomNote")}</p>
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex justify-end gap-2">
        <button
          type="button"
          onClick={onClose}
          className="rounded-md border border-line px-2.5 py-1 text-[12.5px] text-soft"
        >
          {t("cancel")}
        </button>
        <button
          type="button"
          disabled={same}
          onClick={save}
          className="rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
        >
          {t("skillSave")}
        </button>
      </div>
    </Modal>
  );
}
