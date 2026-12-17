import {
  type Amiss,
  quiet,
  quieted,
  unheard,
  useMeters,
  useSkillUse,
  warningSaid,
  weakestSaid,
} from "../hookMeter";
import { fill, perCount, t } from "../locales";
import { useStored } from "../stored";
import { mild } from "./Rows";

// A low grade says itself the way the card does, «2 de 5 · …», apart from the warnings before it.
const said = (one: Amiss): string =>
  [
    one.warned ? warningSaid(one.meter).join(" ") : "",
    one.grade !== null ? fill("hookScoreOf", String(one.grade)) : "",
    one.grade !== null ? (weakestSaid(one.meter) ?? "") : "",
  ]
    .filter(Boolean)
    .join(" · ");

/// The person's hooks worth a look, atop Settings › Agents: Tisty measures them and never changes them.
export default function HooksAmiss({ onDoc }: Readonly<{ onDoc?: (file: string) => void }>) {
  const meters = useMeters();
  const graded = useSkillUse();
  const shown = unheard(meters, useStored(quieted).said, graded);
  if (shown.length === 0) return null;
  const title = perCount("hooksAmiss", shown.length);
  return (
    <section
      aria-label={title}
      className="mt-3 rounded-[10px] border border-hair px-3 py-2.5 text-[12.5px]"
    >
      <h3 className="text-[13px] font-semibold">{title}</h3>
      <p className="mt-0.5 leading-relaxed text-soft">{t("hooksAmissWhy")}</p>
      <ul className="mt-1 flex flex-col gap-1 text-soft">
        {shown.map((one) => (
          <li key={one.meter.hook} className="flex items-baseline gap-2 [overflow-wrap:anywhere]">
            <span className="min-w-0 flex-1">
              <span className="font-medium text-ink">{one.meter.hook}</span> · {said(one)}
            </span>
            {onDoc && one.meter.file && (
              <button type="button" onClick={() => onDoc(one.meter.file ?? "")} className={mild}>
                {t("hooksAmissOpen")}
              </button>
            )}
          </li>
        ))}
      </ul>
      <button type="button" onClick={() => quiet(meters, shown)} className={`mt-2 ${mild}`}>
        {t("agentsNotNow")}
      </button>
    </section>
  );
}
