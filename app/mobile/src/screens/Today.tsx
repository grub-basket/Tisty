import { useCallback, useEffect, useMemo, useState } from "react";
import { call, type Photo, type Task, type Urgency } from "../bridge";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { isDone, TaskRow, useLoaded, useTicking } from "../tasks";
import { todayLine } from "../when";
import { locale, perCount, t, type Word } from "../words";
import { OfflineNote, Segmented, SyncPill } from "./TasksHead";

const LATE: readonly Urgency[] = ["late", "overdue"];
const AHEAD_SHOWN = 20;

type Day = { readonly near: Photo; readonly ahead: Photo };

type Band = { readonly name: Word; readonly late: boolean; readonly tasks: readonly Task[] };

export const bandsOf = ({ near, ahead }: Day): Band[] => {
  const standing = near.standings ?? {};
  const late = near.tasks.filter((one) => LATE.includes(standing[one.id] ?? "ahead"));
  const today = near.tasks.filter((one) => !late.includes(one));
  return [
    { name: "lateBand" as const, late: true, tasks: late },
    { name: "todayBand" as const, late: false, tasks: today },
    { name: "upcoming" as const, late: false, tasks: ahead.tasks.slice(0, AHEAD_SHOWN) },
  ].filter((band) => band.tasks.length > 0);
};

// A task completed here stays where it was, struck, until the screen is left, even after a round.
export const withTicked = (fresh: Day, before: Day | null): Day => {
  if (!before) return fresh;
  const present = new Set([...fresh.near.tasks, ...fresh.ahead.tasks].map((one) => one.id));
  const kept = (now: Photo, then: Photo): Photo => {
    const tasks = [...now.tasks];
    then.tasks.forEach((one, at) => {
      if (isDone(one) && !present.has(one.id)) tasks.splice(Math.min(at, tasks.length), 0, one);
    });
    return { ...now, tasks, standings: { ...then.standings, ...now.standings } };
  };
  return { near: kept(fresh.near, before.near), ahead: kept(fresh.ahead, before.ahead) };
};

export const Today = ({ nav }: { nav: Nav }) => {
  const phone = usePhone();
  const { remember } = phone;
  const day = useLoaded<Day>(async () => {
    const [near, ahead] = await Promise.all([
      call("phone_photo", { view: { window: "today" } }),
      call("phone_photo", { view: { window: "upcoming" } }),
    ]);
    return { near, ahead };
  }, `${phone.turn}`);
  const [shown, setShown] = useState<Day | null>(null);
  useEffect(() => {
    if (!day.value) return;
    const fresh = day.value;
    setShown((before) => withTicked(fresh, before));
    remember(day.value.near.lists);
  }, [day.value, remember]);

  const changed = useCallback((task: Task) => {
    const swap = (photo: Photo): Photo => ({
      ...photo,
      tasks: photo.tasks.map((one) => (one.id === task.id ? task : one)),
    });
    setShown((one) => one && { near: swap(one.near), ahead: swap(one.ahead) });
  }, []);
  const tick = useTicking(changed);

  const now = new Date();
  const bands = useMemo(() => (shown ? bandsOf(shown) : []), [shown]);
  const pending = bands.flatMap((band) => band.tasks).filter((one) => !isDone(one)).length;
  const lists = new Map((shown?.near.lists ?? []).map((one) => [one.id, one]));

  return (
    <>
      <header className="head">
        <div className="head-row">
          <h1 className="title">{t("today")}</h1>
          <SyncPill nav={nav} />
        </div>
        <p className="subtitle">
          {todayLine(locale(), now)}
          {shown && ` · ${perCount("mobilePending", pending)}`}
        </p>
        <Segmented nav={nav} on="today" />
      </header>
      <OfflineNote />
      <main className="scroll">
        {day.failed && !shown && (
          <p className="empty trouble">{t("mobileRefusal", day.failed.code)}</p>
        )}
        {shown && bands.length === 0 && <p className="empty">{t("mobileNothingToday")}</p>}
        {bands.map((band) => (
          <section className="band" key={band.name} aria-label={t(band.name)}>
            <h2 className={`band-name${band.late ? " late" : ""}`}>{t(band.name)}</h2>
            {band.tasks.map((task) => (
              <TaskRow
                key={task.id}
                task={task}
                list={task.list ? lists.get(task.list) : undefined}
                late={band.late}
                now={now}
                onTick={tick}
                onOpen={(one) => nav.open({ at: "task", id: one.id, from: "today" })}
              />
            ))}
          </section>
        ))}
      </main>
    </>
  );
};
