import { useState } from "react";
import { useAttended } from "../attended";
import { type List, listAdd, listUnarchive, type Task } from "../core";
import type { Standing } from "../deadlines";
import { running, whenLabel } from "../format";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import { useMinute } from "../today";
import Glyph from "./Glyph";
import { painted } from "./Hue";
import ListNaming from "./ListNaming";
import Pick from "./Pick";

const whenOf = (task: Task, stands?: Standing) =>
  task.deadline && running(stands) ? task.deadline : (task.date ?? task.deadline);

const TONE: Partial<Record<Standing, string>> = {
  overdue: "text-urgent",
  due_soon: "text-hue-amber",
  late: "text-hue-amber",
  today: "text-accent",
};

interface Props {
  lists: List[];
  counts: Record<string, number>;
  soonest: Record<string, Task[]>;
  standings?: Record<string, Standing>;
  onOpen: (id: string) => void;
  onChanged: () => void;
  onError: (problem: unknown) => void;
}

export default function Lists({
  lists: every,
  counts,
  soonest,
  standings,
  onOpen,
  onChanged,
  onError,
}: Props) {
  const minute = useMinute();
  const away = (one: List) => one.archived && !counts[one.id];
  const lists = every.filter((one) => !away(one));
  const shelved = every.filter(away);
  const [making, setMaking] = useState(false);
  const [name, setName] = useState("");
  const [icon, setIcon] = useState<string>();
  const [hue, setHue] = useState<string>();
  const [editing, setEditing] = useState<List | null>(null);

  const held = lists.reduce((sum, list) => sum + (counts[list.id] ?? 0), 0);

  const make = () => {
    const wanted = name.trim();
    if (!wanted) return;
    listAdd(wanted, icon, hue)
      .then(() => {
        setName("");
        setIcon(undefined);
        setHue(undefined);
        setMaking(false);
        onChanged();
      })
      .catch((e) => onError(saidPlainly(e)));
  };

  const field = useAttended<HTMLInputElement>(making);

  const restore = (list: List) => {
    listUnarchive(list.id)
      .then(onChanged)
      .catch((e) => onError(saidPlainly(e)));
  };

  return (
    <main className="scroller flex min-w-0 flex-1 flex-col">
      <div data-tauri-drag-region className="h-9 shrink-0" />
      <div className="@container w-full px-6 pb-8">
        <div className="flex items-baseline justify-between">
          <h2 className="text-[21px] font-semibold">{t("lists")}</h2>
          <button
            type="button"
            onClick={() => setMaking((open) => !open)}
            className="rounded-[10px] px-2.5 py-1 text-[12.5px] text-soft hover:bg-hover"
          >
            {t("newList")}
          </button>
        </div>
        <p className="mt-0.5 mb-4 text-[12.5px] text-faint">
          {lists.length === 0
            ? t("noListsYet")
            : `${fill("listsAre", String(lists.length))} · ${fill("openTasks", String(held))}`}
        </p>

        {making && (
          <div className="mb-4 rounded-[10px] border border-hair bg-sheet p-3.5 shadow-lift">
            <input
              ref={field}
              value={name}
              onChange={(e) => setName(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && make()}
              placeholder={t("listName")}
              aria-label={t("listName")}
              className="w-full rounded-[10px] bg-hover px-3 py-2 text-[13px] outline-none placeholder:text-faint"
            />
            <div className="mt-2.5">
              <Pick icon={icon} colour={hue} onIcon={setIcon} onColour={setHue} />
            </div>
            <div className="mt-3 flex gap-2">
              <button
                type="button"
                onClick={make}
                className="rounded-[10px] bg-accent px-3 py-1.5 text-[12.5px] text-bg"
              >
                {t("create")}
              </button>
              <button
                type="button"
                onClick={() => setMaking(false)}
                className="rounded-[10px] px-3 py-1.5 text-[12.5px] text-soft hover:bg-hover"
              >
                {t("cancel")}
              </button>
            </div>
          </div>
        )}

        <div className="grid grid-cols-1 gap-3.5 @min-[620px]:grid-cols-2 @min-[1040px]:grid-cols-3">
          {lists.map((list) => {
            const next = soonest[list.id] ?? [];
            return (
              <div
                key={list.id}
                className="rounded-[10px] border border-hair bg-sheet px-4 py-3 shadow-lift"
              >
                <div className="flex items-center gap-2 border-b border-hair pb-1.5">
                  <button
                    type="button"
                    onClick={() => setEditing(list)}
                    aria-label={fill("iconOf", list.name)}
                    className={`grid h-6 w-6 shrink-0 place-items-center rounded-md text-[13px] hover:bg-hover ${painted(list.color)}`}
                  >
                    {list.icon ? (
                      <Glyph name={list.icon ?? ""} className="h-3.5 w-3.5" />
                    ) : (
                      <span className="text-[12.5px] text-faint">○</span>
                    )}
                  </button>
                  <button
                    type="button"
                    onClick={() => onOpen(list.id)}
                    className="min-w-0 flex-1 truncate text-left text-[13px] font-semibold text-ink hover:text-accent"
                  >
                    {list.name}
                  </button>
                  <span className="shrink-0 text-[11.5px] tabular-nums text-faint">
                    {counts[list.id] ?? 0}
                  </span>
                </div>

                <div className="mt-1.5">
                  {next.length === 0 ? (
                    <p className="text-[11.5px] text-faint italic">{t("listSettled")}</p>
                  ) : (
                    next.map((task) => {
                      const when = whenOf(task, standings?.[task.id]);
                      return (
                        <button
                          key={task.id}
                          type="button"
                          onClick={() => onOpen(list.id)}
                          className="flex w-full items-baseline gap-3 rounded-md py-0.5 text-left text-[12.5px] text-soft hover:bg-hover hover:text-ink"
                        >
                          <span className="min-w-0 truncate">{task.title}</span>
                          <span
                            className={`ml-auto shrink-0 text-[11.5px] tabular-nums ${
                              (when && TONE[standings?.[task.id] ?? "ahead"]) || "text-faint"
                            }`}
                          >
                            {when ? whenLabel(when, minute) : "—"}
                          </span>
                        </button>
                      );
                    })
                  )}
                </div>
              </div>
            );
          })}
        </div>

        {shelved.length > 0 && (
          <section aria-label={t("listShelved")} className="mt-6">
            <h3 className="mb-2 text-[10.5px] font-semibold tracking-[0.06em] text-faint uppercase">
              {t("listShelved")}
            </h3>
            <ul className="flex flex-col gap-1">
              {shelved.map((list) => (
                <li
                  key={list.id}
                  className="flex items-center gap-2 rounded-md px-2 py-1 text-[12.5px] text-soft hover:bg-hover"
                >
                  <span className="min-w-0 flex-1 truncate">{list.name}</span>
                  <button
                    type="button"
                    aria-label={`${t("listRestore")} ${list.name}`}
                    onClick={() => restore(list)}
                    className="rounded-md px-2 py-0.5 text-[11.5px] text-faint hover:bg-line hover:text-ink"
                  >
                    {t("listRestore")}
                  </button>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>
      {editing && (
        <ListNaming
          key={editing.id}
          list={editing}
          held={counts[editing.id] ?? 0}
          onClose={() => setEditing(null)}
          onChanged={onChanged}
          onError={onError}
        />
      )}
    </main>
  );
}
