import { type Counted, type List, sow } from "../core";
import { PICK_UP_AND_RELAY } from "../featureFlags";
import { capped, exactly, pill, todayLong, todayShort } from "../format";
import { fill, t } from "../locales";
import { keepOnly } from "../only";
import { useMinute } from "../today";
import type { Chosen, Lean, Named } from "../views";
import DayCounts from "./DayCounts";
import { FIND_KEY, FINDER } from "./finding";
import Glyph from "./Glyph";
import { painted } from "./Hue";
import { asksForMenu, menuAt } from "./menuKeys";
import NewButton from "./NewButton";
import QuickLine from "./QuickLine";
import { useFades } from "./room";

const TAGS_SHOWN = 14;

const VIEWS: { key: Named; icon: string }[] = [
  { key: "quadrants", icon: "grid" },
  { key: "spread", icon: "calendar" },
  { key: "lists", icon: "rows" },
  { key: "tags", icon: "tag" },
  { key: "archive", icon: "archive" },
  { key: "weekly", icon: "review" },
  ...(PICK_UP_AND_RELAY ? [{ key: "pickup" as const, icon: "history" }] : []),
];

const viewTab = (on: boolean) =>
  `grid h-7 place-items-center rounded-md transition-colors duration-150 ${
    on ? "bg-sheet text-accent ring-1 ring-hair" : "text-faint hover:text-ink"
  }`;

interface Props {
  counts: Record<string, number>;
  lists: List[];
  tags: Counted[];
  chosen: Chosen;
  acting?: string | null;
  onListMenu?: (list: List, at: { x: number; y: number }) => void;
  leaning: Lean;
  onLean: (on: Lean) => void;
  onChoose: (chosen: Chosen) => void;
  query: string;
  onSearch: (query: string) => void;
  /// Pick up rows that came after its last look.
  pickup?: number;
}

export default function SideTasks({
  counts,
  lists,
  tags,
  chosen,
  acting,
  onListMenu,
  leaning,
  onLean,
  onChoose,
  query,
  onSearch,
  pickup = 0,
}: Props) {
  const minute = useMinute();
  const wide = leaning === "tasks";
  const plain = !chosen.list && !chosen.tags?.length;
  const on = (key: Named) => plain && chosen.named === key;
  const everything =
    on("tasks") && chosen.slice === "all" && !chosen.lists?.length && !chosen.wholes?.length;
  const allSaid = counts.all ? `${t("allTasks")} · ${counts.all}` : t("allTasks");

  return (
    <div className={`flex flex-col px-2.5 pb-1 ${wide ? "min-h-0 flex-1" : "shrink-0"}`}>
      <Finder query={query} onSearch={onSearch} />
      <div className="flex items-center gap-2 pl-2.5">
        <button
          type="button"
          data-testid="nav-tasks"
          onClick={() => onChoose({ named: "tasks" })}
          aria-current={on("tasks") ? "page" : undefined}
          className={`flex items-center gap-2 font-semibold hover:text-accent ${
            wide ? "text-[13px]" : "text-[12.5px]"
          } ${on("tasks") ? "text-accent" : wide ? "text-ink" : "text-faint"}`}
        >
          {wide && <Glyph name="sun" className="h-4 w-4 text-accent" />}
          {t("tasks")}
        </button>
        {counts.tasks ? (
          <span
            title={exactly(counts.tasks)}
            className="shrink-0 rounded-full bg-hover px-1.5 text-[10.5px] leading-[18px] font-semibold text-soft tabular-nums"
          >
            {pill(counts.tasks)}
          </span>
        ) : null}
        <span title={todayLong(minute)} className="min-w-0 truncate text-[11.5px] text-faint">
          {todayShort(minute)}
        </span>
        <span className="ml-auto flex shrink-0 items-center gap-0.5">
          <NewButton
            label={t("newTaskShort")}
            title={t("captureNew")}
            onClick={() => void sow().catch(() => {})}
          />
          <Leaning
            toward={wide ? "docs" : "tasks"}
            label={t(wide ? "shrinkTasks" : "growTasks")}
            onLean={onLean}
          />
        </span>
      </div>
      <QuickLine />
      <div className="mt-1.5">
        <DayCounts
          counts={counts}
          onPick={(slice) => {
            keepOnly([]);
            onChoose({ named: "tasks", slice });
          }}
        />
      </div>
      {counts.said ? (
        <button
          type="button"
          data-testid="nav-said"
          onClick={() => {
            keepOnly([]);
            onChoose({ named: "tasks", slice: "said" });
          }}
          aria-current={on("tasks") && chosen.slice === "said" ? "page" : undefined}
          title={exactly(counts.said)}
          className={`mt-1 flex items-center gap-1.5 rounded-md px-2.5 py-1 text-left text-[11.5px] hover:bg-hover ${
            on("tasks") && chosen.slice === "said" ? "bg-hover text-ink" : "text-soft"
          }`}
        >
          <span aria-hidden="true" className="text-hue-teal">
            ◆
          </span>
          <span className="min-w-0 flex-1 truncate">{t("agentBand")}</span>
          <span className="tabular-nums text-faint">{capped(counts.said)}</span>
        </button>
      ) : null}
      <nav
        aria-label={t("tasksViews")}
        className={`mt-2 grid ${PICK_UP_AND_RELAY ? "grid-cols-8" : "grid-cols-7"} rounded-[10px] bg-hover p-0.5`}
      >
        <button
          type="button"
          onClick={() => {
            keepOnly([]);
            onChoose({ named: "tasks", slice: "all" });
          }}
          aria-label={allSaid}
          aria-current={everything ? "page" : undefined}
          title={allSaid}
          className={viewTab(everything)}
        >
          <Glyph name="inbox" />
        </button>
        {VIEWS.map(({ key, icon }) => {
          const many = key === "pickup" ? pickup : counts[key];
          const said =
            key === "lists" ? `${t(key)} · ${lists.length}` : many ? `${t(key)} · ${many}` : t(key);
          return (
            <button
              key={key}
              type="button"
              onClick={() => onChoose({ named: key })}
              aria-label={said}
              aria-current={on(key) ? "page" : undefined}
              title={said}
              className={`relative ${viewTab(on(key))}`}
            >
              <Glyph name={icon} />
              {key === "pickup" && pickup ? (
                <span
                  aria-hidden="true"
                  className="absolute top-0.5 right-1 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-accent px-1 text-[9px] leading-none font-semibold text-bg"
                >
                  {capped(pickup)}
                </span>
              ) : null}
            </button>
          );
        })}
      </nav>
      {wide && (
        <Wide
          counts={counts}
          lists={lists}
          tags={tags}
          chosen={chosen}
          acting={acting}
          onListMenu={onListMenu}
          onChoose={onChoose}
        />
      )}
    </div>
  );
}

function Wide({
  counts,
  lists,
  tags,
  chosen,
  acting,
  onListMenu,
  onChoose,
}: Omit<Props, "leaning" | "onLean" | "query" | "onSearch">) {
  const pane = useFades<HTMLDivElement>();
  const held = lists.filter((one) => !one.archived);
  const most = [...tags].sort((a, b) => b.tasks - a.tasks).slice(0, TAGS_SHOWN);
  return (
    <div ref={pane} className="scroller fading -mx-2.5 mt-1 min-h-0 flex-1 px-2.5 pb-2">
      <Head said={t("lists")} many={held.length} />
      {held.map((one) => {
        const picked = chosen.list === one.id;
        return (
          <button
            key={one.id}
            type="button"
            onClick={() => onChoose({ named: "lists", list: one.id })}
            onContextMenu={(e) => {
              if (!onListMenu) return;
              e.preventDefault();
              onListMenu(one, { x: e.clientX, y: e.clientY });
            }}
            onKeyDown={(e) => {
              if (!onListMenu || !asksForMenu(e)) return;
              e.preventDefault();
              onListMenu(one, menuAt(e));
            }}
            aria-current={picked ? "page" : undefined}
            className={`flex w-full items-center gap-2.5 rounded-md px-2.5 py-1.5 text-left text-[13px] hover:bg-hover ${
              picked ? "bg-accent-soft font-semibold text-accent" : "text-soft hover:text-ink"
            } ${acting === one.id ? "bg-active" : ""}`}
          >
            <span className={`flex w-4 shrink-0 justify-center ${painted(one.color)}`}>
              {one.icon ? (
                <Glyph name={one.icon} className="h-[14px] w-[14px]" />
              ) : (
                <span aria-hidden="true" className="size-2 rounded-full bg-current" />
              )}
            </span>
            <span className="truncate">{one.name}</span>
            {counts[one.id] ? (
              <span
                title={exactly(counts[one.id])}
                className="ml-auto text-[11.5px] font-normal text-faint tabular-nums"
              >
                {capped(counts[one.id])}
              </span>
            ) : null}
          </button>
        );
      })}
      <Head said={t("tags")} many={tags.length} />
      <div className="flex flex-wrap gap-1 px-1.5">
        {most.map((one) => {
          const picked = chosen.tags?.includes(one.tag) ?? false;
          return (
            <button
              key={one.tag}
              type="button"
              onClick={() => onChoose({ named: "tags", tags: [one.tag] })}
              aria-pressed={picked}
              className={`flex items-baseline gap-1.5 rounded-full px-2.5 py-0.5 text-[11.5px] transition-colors duration-150 ${
                picked
                  ? "bg-accent-soft text-ink"
                  : "bg-hover text-soft hover:bg-active hover:text-ink"
              }`}
            >
              #{one.tag}
              {one.tasks ? (
                <span title={exactly(one.tasks)} className="text-faint tabular-nums">
                  {capped(one.tasks)}
                </span>
              ) : null}
            </button>
          );
        })}
        {tags.length > most.length && (
          <button
            type="button"
            onClick={() => onChoose({ named: "tags" })}
            className="rounded-full px-2.5 py-0.5 text-[11.5px] text-faint hover:text-ink"
          >
            {fill("tagsSeeAll", String(tags.length))}
          </button>
        )}
        {!tags.length && <p className="px-1 text-[11.5px] text-faint">{t("noTagsYet")}</p>}
      </div>
    </div>
  );
}

function Head({ said, many }: { said: string; many: number }) {
  return (
    <p className="flex items-center gap-2 px-2.5 pt-3 pb-1 text-[11.5px] font-semibold text-faint">
      {said}
      <span title={exactly(many)} className="font-normal text-faint tabular-nums">
        {many ? capped(many) : ""}
      </span>
    </p>
  );
}

export function Leaning({
  toward,
  label,
  onLean,
}: {
  toward: Lean;
  label: string;
  onLean: (on: Lean) => void;
}) {
  const opens = toward === "tasks";
  return (
    <button
      type="button"
      onClick={() => onLean(toward)}
      aria-label={label}
      title={label}
      className="grid size-6 shrink-0 place-items-center rounded-md text-faint hover:bg-hover hover:text-ink"
    >
      <Glyph
        name="chevron"
        className={`h-[13px] w-[13px] transition-transform duration-200 motion-reduce:transition-none ${
          opens ? "" : "rotate-180"
        }`}
      />
    </button>
  );
}

function Finder({ query, onSearch }: { query: string; onSearch: (query: string) => void }) {
  return (
    <form
      onSubmit={(e) => e.preventDefault()}
      className="mb-2 flex h-[30px] shrink-0 items-center gap-2 rounded-md bg-hover px-2.5 text-faint focus-within:bg-active"
    >
      <Glyph name="search" className="h-[13px] w-[13px]" />
      <input
        id={FINDER}
        value={query}
        placeholder={t("search")}
        aria-label={t("sideSearch")}
        onChange={(e) => onSearch(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Escape" && query) onSearch("");
        }}
        className="min-w-0 flex-1 bg-transparent text-[12.5px] text-ink outline-none placeholder:text-soft"
      />
      {query ? (
        <button
          type="button"
          onClick={() => onSearch("")}
          aria-label={t("sideSearchClear")}
          className="grid size-5 place-items-center rounded-md hover:bg-active hover:text-ink"
        >
          <Glyph name="close" className="h-3 w-3" />
        </button>
      ) : (
        <span aria-hidden="true" className="text-[11.5px] text-faint">
          {FIND_KEY}
        </span>
      )}
    </form>
  );
}
