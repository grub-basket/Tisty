import { useCallback, useEffect } from "react";
import { call, refusalOf, type Task } from "../bridge";
import { Backward, Bell, Calendar, Clock, Tick } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { hueOf, isDone, useLoaded, useTicking } from "../tasks";
import { civilOf, clock, dayOf, daysFrom } from "../when";
import { locale, t } from "../words";

type Spec = NonNullable<Task["date"]>;

const ringSaid = (spec: Spec, now: Date): string => {
  const at = civilOf(spec);
  const said =
    spec.has_time && daysFrom(now, at) === 0 ? clock(locale(), at) : dayOf(locale(), spec, now);
  return t("mobileRingsHere", said);
};

export const TaskDetail = ({
  nav,
  id,
  from,
}: {
  nav: Nav;
  id: string;
  from: "today" | "lists";
}) => {
  const phone = usePhone();
  const loaded = useLoaded(() => call("phone_task", { id }), `${id}:${phone.turn}`);
  const { set } = loaded;
  const changed = useCallback((one: Task) => set(one), [set]);
  const tick = useTicking(changed);
  const task = loaded.value;
  const now = new Date();
  const list = phone.lists.find((one) => one.id === task?.list);
  const { lists, remember } = phone;
  useEffect(() => {
    if (lists.length > 0) return;
    call("phone_photo", { view: { most: 1 } }).then(
      (photo) => remember(photo.lists),
      () => undefined,
    );
  }, [lists.length, remember]);

  const step = async (stepId: string, done: boolean) => {
    if (!task) return;
    try {
      set(await call("phone_step", { id: task.id, step: stepId, done }));
      phone.wrote();
    } catch (thrown) {
      phone.tell({ text: t("mobileRefusal", refusalOf(thrown).code) });
    }
  };

  const steps = task?.steps ?? [];
  const stepsDone = steps.filter((one) => one.done).length;
  const done = task ? isDone(task) : false;
  const reminder = task?.reminders?.[0];

  return (
    <>
      <header className="bar">
        <button type="button" className="back" onClick={nav.back}>
          <Backward size={22} width={2.2} />
          {t(from === "today" ? "today" : "lists")}
        </button>
      </header>
      {loaded.failed && !task && (
        <p className="empty trouble">{t("mobileRefusal", loaded.failed.code)}</p>
      )}
      {task && (
        <>
          <main className="detail">
            <div className="section">
              {list && (
                <span className="fact" style={{ fontSize: 13, color: "var(--tisty-soft)" }}>
                  <span className="dot" style={{ background: hueOf(list.color) }} />
                  {list.name}
                </span>
              )}
              <h1 className={done ? "done-title" : undefined}>{task.title}</h1>
            </div>

            {(task.date || reminder || task.deadline) && (
              <div className="fields">
                {task.date && (
                  <>
                    <Calendar size={20} />
                    <div>
                      <div className="field-name">{t("fieldDate")}</div>
                      <div className="field-value">{dayOf(locale(), task.date, now)}</div>
                    </div>
                  </>
                )}
                {reminder && (
                  <>
                    <Bell size={20} />
                    <div>
                      <div className="field-name">{t("reminder")}</div>
                      <div className="field-value">{ringSaid(reminder, now)}</div>
                    </div>
                  </>
                )}
                {task.deadline && (
                  <div className="deadline" style={{ display: "contents" }}>
                    <Clock size={20} />
                    <div>
                      <div className="field-name">{t("fieldDeadline")}</div>
                      <div className="field-value">{dayOf(locale(), task.deadline, now)}</div>
                    </div>
                  </div>
                )}
              </div>
            )}

            {reminder && <p className="hint">{t("mobileRingsAfterSync")}</p>}

            {steps.length > 0 && (
              <section className="section">
                <h2 className="section-name">
                  {t("brainstyFactSteps")} · {t("mobileOf", stepsDone, steps.length)}
                </h2>
                {steps.map((one) => (
                  <button
                    type="button"
                    className="step"
                    key={one.id}
                    aria-pressed={one.done}
                    onClick={() => void step(one.id, !one.done)}
                  >
                    <span className="box">{one.done && <Tick size={12} width={3.5} />}</span>
                    <span className="text">{one.text}</span>
                  </button>
                ))}
              </section>
            )}

            {task.description && (
              <section className="section">
                <h2 className="section-name">{t("mobileNotes")}</h2>
                <p className="prose">{task.description}</p>
              </section>
            )}
          </main>
          <div className="foot">
            <button
              type="button"
              className={done ? "secondary" : "primary"}
              onClick={() => void tick(task)}
            >
              {t(done ? "reopenIt" : "markDone")}
            </button>
          </div>
        </>
      )}
    </>
  );
};
