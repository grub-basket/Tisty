import { type ReactNode, useState } from "react";
import {
  adviceSaid,
  calendar,
  countsSaid,
  factsSaid,
  type Meter,
  type Part,
  partNamed,
  partSaid,
  restSaid,
  type ScorePart,
  signalSaid,
  slowSaid,
  sparkShown,
  toolSaid,
  versionGraded,
  waitSaid,
  weakestSaid,
} from "../hookMeter";
import { fill, perCount, t } from "../locales";
import { useMinute } from "../today";
import type { HookEvent } from "../userHooks";
import Sparkline from "./Sparkline";

const GRADES = [1, 2, 3, 4, 5] as const;
const LOW = 2;

function Dots({ grade }: Readonly<{ grade: number }>) {
  const tone = grade <= LOW ? "bg-hue-amber" : "bg-ink";
  return (
    <span aria-hidden="true" className="inline-flex items-center gap-[3px] self-center">
      {GRADES.map((one) => (
        <span
          key={one}
          data-on={one <= grade ? "" : undefined}
          className={`h-[7px] w-[7px] rounded-full ${one <= grade ? tone : "bg-hair"}`}
        />
      ))}
    </span>
  );
}

function Section({ label, children }: Readonly<{ label: string; children: ReactNode }>) {
  return (
    <section aria-label={label} className="mt-2.5 first:mt-0">
      <h4 className="font-medium text-ink">{label}</h4>
      <div className="mt-0.5 flex flex-col gap-0.5">{children}</div>
    </section>
  );
}

function Component({
  part,
  meter,
  event,
}: Readonly<{ part: ScorePart; meter: Meter; event?: HookEvent }>) {
  const said = partSaid(part, meter, event, true);
  if (part.grade === null && said === null) return null;
  const advice = adviceSaid(part);
  return (
    <>
      <span className="text-ink">{partNamed(part.kind)}</span>
      <span className="text-right tabular-nums text-ink">{part.grade ?? "–"}</span>
      <span>
        {said}
        {advice && <span className="block text-faint">→ {advice}</span>}
      </span>
    </>
  );
}

function Places({
  label,
  parts,
  named,
}: Readonly<{ label: string; parts: readonly Part[]; named: (name: string | null) => string }>) {
  if (parts.length < 2) return null;
  return (
    <Section label={label}>
      {parts.map((one) => (
        <p key={one.name ?? ""} className="[overflow-wrap:anywhere]">
          {named(one.name)} · {perCount("hookFactRan", one.calls)}
        </p>
      ))}
    </Section>
  );
}

function Versions({
  meter,
  named,
}: Readonly<{ meter: Meter; named: (name: string | null) => string }>) {
  if (meter.versions.length < 2) return null;
  return (
    <Section label={t("hookMeterByVersion")}>
      {meter.versions.map((one) => {
        const graded = versionGraded(meter, one.name);
        return (
          <p key={one.name ?? ""} className="[overflow-wrap:anywhere]">
            {named(one.name)}
            {graded && <span className="tabular-nums"> · {graded}</span>} ·{" "}
            {perCount("hookFactRan", one.calls)}
          </p>
        );
      })}
    </Section>
  );
}

function Details({
  meter,
  event,
  place,
  version,
}: Readonly<{
  meter: Meter;
  event?: HookEvent;
  place: (name: string | null) => string;
  version: (name: string | null) => string;
}>) {
  const minute = useMinute();
  const score = meter.score;
  const signals = score?.signals ?? null;
  const unchecked = meter.unchecked > 0 ? countsSaid(meter.counts) : [];
  return (
    <dd className="m-0 basis-full pt-2 pb-1 text-left text-[11.5px] leading-relaxed text-soft">
      {score && score.parts.length > 0 && (
        <div className="grid grid-cols-[auto_auto_1fr] gap-x-3 gap-y-1">
          {score.parts.map((part) => (
            <Component key={part.kind} part={part} meter={meter} event={event} />
          ))}
        </div>
      )}
      {signals !== null && (
        <Section label={t("hookSignalsLabel")}>
          {signals.length === 0 ? (
            <p>{t("hookSignalsNone")}</p>
          ) : (
            signals.map((one) => (
              <p key={one.kind} className={one.level === "medium" ? undefined : "text-hue-amber"}>
                {signalSaid(one)}
              </p>
            ))
          )}
        </Section>
      )}
      {meter.tools.length > 0 && (
        <Section label={t("hookMoreTools")}>
          {meter.tools.map((one) => (
            <p key={one.name ?? ""} className="[overflow-wrap:anywhere]">
              {toolSaid(one, event)}
            </p>
          ))}
          {meter.toolsRest && <p>{restSaid(meter.toolsRest)}</p>}
        </Section>
      )}
      {meter.slowest.length > 0 && (
        <Section label={t("hookMoreSlowest")}>
          {meter.slowest.map((one) => (
            <p key={`${one.at}:${one.tookMs}`} className="tabular-nums">
              {slowSaid(one, event, minute)}
            </p>
          ))}
        </Section>
      )}
      {unchecked.length > 0 && (
        <Section label={t("hookMoreUnchecked")}>
          <p>{unchecked.join(" · ")}</p>
        </Section>
      )}
      <Places label={t("hookMeterBySeat")} parts={meter.seats} named={place} />
      <Versions meter={meter} named={version} />
    </dd>
  );
}

/// A hook's grade from one to five, the three figures and its month; the reasons open under «Details».
export default function HookScore({
  meter,
  event,
  notes,
  place,
  version,
}: Readonly<{
  meter: Meter;
  event?: HookEvent;
  notes?: ReactNode;
  place: (name: string | null) => string;
  version: (name: string | null) => string;
}>) {
  const minute = useMinute();
  const [open, setOpen] = useState(false);
  const score = meter.score;
  const grade = score?.grade ?? null;
  const line = grade === null ? null : weakestSaid(meter, event);
  const secret = score?.cap !== "secret" && score?.signals?.find((one) => one.kind === "secret");
  return (
    <div
      data-grade={grade ?? undefined}
      className="flex flex-wrap items-baseline justify-between gap-x-4 border-b border-hair py-1.5 last:border-b-0"
    >
      <dt className="shrink-0 text-soft">{t("hookScoreLabel")}</dt>
      <dd className="m-0 flex min-w-0 flex-1 flex-col items-end gap-0.5 text-right">
        <span className="flex flex-wrap items-baseline justify-end gap-x-1.5 text-ink">
          {grade === null ? (
            <span>{waitSaid(meter)}</span>
          ) : (
            <>
              <Dots grade={grade} />
              <span className="font-medium">{fill("hookScoreOf", String(grade))}</span>
            </>
          )}
          {score?.before != null && (
            <span className="text-faint">· {fill("hookScoreBefore", String(score.before))}</span>
          )}
        </span>
        {line && <span className="text-soft">{line}</span>}
        {secret && (
          <span role="note" className="text-hue-amber">
            {signalSaid(secret)}
          </span>
        )}
        <span className="text-[11.5px] text-soft">{factsSaid(meter, event).join(" · ")}</span>
        <span className="flex items-center gap-3">
          {sparkShown(meter) && (
            <Sparkline bars={calendar(meter, minute)} label={t("hookSparkSaid")} />
          )}
          <button
            type="button"
            aria-expanded={open}
            onClick={() => setOpen(!open)}
            className="text-accent hover:underline"
          >
            {t(open ? "hookScoreLess" : "hookScoreMore")}
          </button>
        </span>
        {notes}
      </dd>
      {open && <Details meter={meter} event={event} place={place} version={version} />}
    </div>
  );
}
