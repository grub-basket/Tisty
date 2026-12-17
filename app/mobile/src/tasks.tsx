import {
  type Dispatch,
  type SetStateAction,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import { call, type List, type Refusal, refusalOf, type Task } from "./bridge";
import { Bell, Calendar, Tick } from "./icons";
import { usePhone } from "./phone";
import { ringOf, whenOf } from "./when";
import { locale, t } from "./words";

export const hueOf = (color?: string): string =>
  !color ? "var(--tisty-hue-gray)" : color.startsWith("#") ? color : `var(--tisty-hue-${color})`;

export const tintOf = (color?: string): string =>
  `color-mix(in srgb, ${hueOf(color)} 14%, var(--tisty-sheet))`;

export interface Loaded<T> {
  readonly value: T | null;
  readonly failed: Refusal | null;
  readonly set: Dispatch<SetStateAction<T | null>>;
}

export const useLoaded = <T,>(load: () => Promise<T>, key: string): Loaded<T> => {
  const [value, set] = useState<T | null>(null);
  const [failed, setFailed] = useState<Refusal | null>(null);
  const loading = useRef(load);
  loading.current = load;
  useEffect(() => {
    let live = true;
    loading.current().then(
      (one) => {
        if (!live) return;
        set(one);
        setFailed(null);
      },
      (thrown) => live && setFailed(refusalOf(thrown)),
    );
    return () => {
      live = false;
    };
  }, [key]);
  return { value, failed, set };
};

export const isDone = (task: Task): boolean => task.status !== "open";

/** Completing and its undo, said on the toast; both are local writes a later round carries up. */
export const useTicking = (changed: (task: Task) => void) => {
  const phone = usePhone();
  return useCallback(
    async (task: Task) => {
      try {
        if (isDone(task)) {
          changed(await call("phone_reopen", { id: task.id }));
          phone.tell(null);
        } else {
          const done = await call("phone_complete", { id: task.id });
          changed(done);
          phone.tell({
            text: t("mobileDoneToast", task.title),
            undo: async () => {
              phone.tell(null);
              try {
                changed(await call("phone_undo", { id: task.id }));
                phone.wrote();
              } catch (thrown) {
                phone.tell({ text: t("mobileRefusal", refusalOf(thrown).code) });
              }
            },
          });
        }
        phone.wrote();
      } catch (thrown) {
        phone.tell({ text: t("mobileRefusal", refusalOf(thrown).code) });
      }
    },
    [changed, phone],
  );
};

export const Ring = ({ task, late }: { task: Task; late?: boolean }) => {
  const done = isDone(task);
  return (
    <span className={`ring${done ? " done" : late ? " late" : ""}`}>
      {done && <Tick size={14} width={3} />}
    </span>
  );
};

export const TaskRow = ({
  task,
  list,
  late,
  now,
  onTick,
  onOpen,
}: {
  task: Task;
  list?: List;
  late?: boolean;
  now: Date;
  onTick: (task: Task) => void;
  onOpen: (task: Task) => void;
}) => {
  const done = isDone(task);
  const ring = ringOf(task);
  const steps = task.steps ?? [];
  const stepsDone = steps.filter((one) => one.done).length;
  return (
    <div className={`row${done ? " done" : ""}`}>
      <button
        type="button"
        className="check"
        aria-label={t(done ? "mobileCheckOpen" : "mobileCheckDone", task.title)}
        onClick={() => onTick(task)}
      >
        <Ring task={task} late={late} />
      </button>
      <button type="button" className="row-body" onClick={() => onOpen(task)}>
        <span className="row-title">{task.title}</span>
        <span className="facts">
          <span className="fact">
            <span className="dot" style={{ background: hueOf(list?.color) }} />
            {list?.name ?? t("mobileNoList")}
          </span>
          {ring && (
            <span className={`fact${late && !done ? " late" : ""}`}>
              {task.reminders?.length ? <Bell size={13} /> : <Calendar size={13} />}
              {whenOf(locale(), ring, now)}
            </span>
          )}
          {steps.length > 0 && <span>{t("mobileStepsCount", stepsDone, steps.length)}</span>}
        </span>
      </button>
    </div>
  );
};
