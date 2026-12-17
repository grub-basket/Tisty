import { useEffect, useState } from "react";
import { call, type List, type Task } from "../bridge";
import { Forward } from "../icons";
import type { Nav } from "../nav";
import { usePhone } from "../phone";
import { hueOf, tintOf, useLoaded } from "../tasks";
import { whenOf } from "../when";
import { locale, perCount, t } from "../words";
import { OfflineNote, Segmented } from "./TasksHead";

const LOOSE = "";

type Shelf = { readonly list: List; readonly tasks: readonly Task[] };

export const shelvesOf = (lists: readonly List[], tasks: readonly Task[]): Shelf[] => {
  const known = new Set(lists.map((one) => one.id));
  const shelves = lists
    .filter((one) => !one.archived)
    .map((list) => ({ list, tasks: tasks.filter((one) => one.list === list.id) }));
  const loose = tasks.filter((one) => !one.list || !known.has(one.list));
  if (loose.length > 0)
    shelves.push({ list: { id: LOOSE, name: t("mobileNoList"), order: "~" }, tasks: loose });
  return shelves;
};

export const Lists = ({ nav }: { nav: Nav }) => {
  const phone = usePhone();
  const { remember } = phone;
  const photo = useLoaded(() => call("phone_photo", { view: {} }), `${phone.turn}`);
  const [open, setOpen] = useState<string | null | undefined>(undefined);
  useEffect(() => {
    if (!photo.value) return;
    remember(photo.value.lists);
    setOpen((one) => (one === undefined ? (photo.value?.lists[0]?.id ?? null) : one));
  }, [photo.value, remember]);

  const now = new Date();
  const shelves = photo.value ? shelvesOf(photo.value.lists, photo.value.tasks) : [];
  const standing = photo.value?.standings ?? {};

  return (
    <>
      <header className="head">
        <h1 className="title">{t("tasks")}</h1>
        <p className="subtitle">
          {photo.value &&
            `${perCount("mobileLists", shelves.filter((one) => one.list.id !== LOOSE).length)} · ${perCount("mobilePending", photo.value.tasks.length)}`}
        </p>
        <Segmented nav={nav} on="lists" />
      </header>
      <OfflineNote />
      <main className="scroll">
        {photo.failed && !photo.value && (
          <p className="empty trouble">{t("mobileRefusal", photo.failed.code)}</p>
        )}
        {shelves.map(({ list, tasks }) => {
          const expanded = open === list.id;
          return (
            <section className="list" key={list.id || "loose"}>
              <button
                type="button"
                className="list-head"
                aria-expanded={expanded}
                onClick={() => setOpen(expanded ? null : list.id)}
              >
                <span className="list-badge" style={{ background: tintOf(list.color) }}>
                  <span className="dot" style={{ background: hueOf(list.color) }} />
                </span>
                <span className="list-name">{list.name}</span>
                <span className="count">{tasks.length}</span>
                <span className="chev">
                  <Forward size={18} />
                </span>
              </button>
              {expanded && (
                <div className="list-tasks">
                  {tasks.map((task) => {
                    const late = ["late", "overdue"].includes(standing[task.id] ?? "");
                    return (
                      <button
                        type="button"
                        className="list-task"
                        key={task.id}
                        onClick={() => nav.open({ at: "task", id: task.id, from: "lists" })}
                      >
                        <span className="small-ring" />
                        <span className="ellipsis">{task.title}</span>
                        {task.date && (
                          <span className={`when${late ? " late" : ""}`}>
                            {whenOf(locale(), task.date, now)}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              )}
            </section>
          );
        })}
        <p className="note">{t("mobileListsNote")}</p>
      </main>
    </>
  );
};
