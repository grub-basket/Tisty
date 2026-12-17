import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { chosenPlace } from "../carrying";
import { type Carried, type Carrying, copied, syncState, taskOf, watchedAgents } from "../core";
import { useDeskActs } from "../desk";
import { stamped } from "../format";
import { fill, perCount, t } from "../locales";
import { saidPlainly } from "../refusal";
import {
  cardOf,
  commandsOf,
  fromElsewhere,
  gitSaid,
  type HandLine,
  handOverRecord,
  howFar,
  newest,
  type Plan,
  plan,
  type Reach,
  type RelayRow,
  reach,
  relayCard,
  relayCopy,
  relayHandLines,
  relayPass,
  relayShow,
  whoSaid,
} from "../relaying";
import { landedOn } from "../settingsRows";
import { useMinute } from "../today";
import { RELAY_HEARD } from "./pickingUp";

const COPIED_SHOWN = 1_500;
const BUSY_AGAIN = 2_000;
const BUSY_AT_MOST = 90_000;
const WENT = "tisty.relayWent";
const GIT_STATUS = "git status";
const LINE = "\n";
const COMMANDS =
  "w-fit max-w-full overflow-x-auto rounded-md border border-hair px-2 py-0.5 font-mono text-[11.5px]";

type Handing = "idle" | "running" | "done" | "failed";

const CHIP = "inline-block rounded-md border border-line px-2 text-[11.5px] whitespace-nowrap";

const BUTTON =
  "rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-accent hover:text-accent";

export default function PickUp() {
  const minute = useMinute();
  const { carries, opening, setChosen, setError } = useDeskActs();
  const [rows, setRows] = useState<RelayRow[] | null>(null);
  const [older, setOlder] = useState(0);
  const [olderShown, setOlderShown] = useState(false);
  const [carrying, setCarrying] = useState<Carrying | null>(null);
  const [agents, setAgents] = useState<Reach | null>(null);
  const [went, setWent] = useState(() => {
    try {
      return sessionStorage.getItem(WENT) === "yes";
    } catch {
      return false;
    }
  });
  const [copiedTask, setCopiedTask] = useState<string | null>(null);
  const [handing, setHanding] = useState<Handing>("idle");
  const [lines, setLines] = useState<HandLine[] | null>(null);

  const asked = useRef(0);
  const here = useRef(true);
  useEffect(() => {
    here.current = true;
    return () => {
      here.current = false;
    };
  }, []);

  const look = useCallback(() => {
    const mine = ++asked.current;
    const take = (got: RelayRow[], waiting: number) => {
      if (mine !== asked.current) return;
      setRows(got);
      setOlder(waiting);
    };
    relayCard(olderShown)
      .then((got) => {
        const card = cardOf(got);
        take(card.rows, card.older);
      })
      .catch(() => take([], 0));
    syncState()
      .then(setCarrying)
      .catch(() => {});
  }, [olderShown]);

  useEffect(() => {
    look();
    const heard = RELAY_HEARD.map((name) => listen(name, look));
    return () => {
      for (const one of heard) void one.then((stop) => stop());
    };
  }, [look]);

  const elsewhere = fromElsewhere(rows ?? []);
  useEffect(() => {
    if (!elsewhere) return;
    watchedAgents()
      .then((watched) => setAgents(reach(watched?.agent.on ? watched.seen : null)))
      .catch(() => setAgents(null));
  }, [elsewhere]);

  const told = went && agents?.kind === "connected";
  useEffect(() => {
    if (!told) return;
    try {
      sessionStorage.removeItem(WENT);
    } catch {}
  }, [told]);

  const open = (task: string) =>
    taskOf(task)
      .then(opening)
      .catch((problem) => {
        setError(saidPlainly(problem));
        look();
      });

  const copy = (task: string) =>
    relayCopy(task)
      .then((block) =>
        copied(block).catch(() => {
          throw { code: "relayNotCopied" };
        }),
      )
      .then(() => {
        setCopiedTask(task);
        window.setTimeout(() => setCopiedTask((was) => (was === task ? null : was)), COPIED_SHOWN);
      })
      .catch((problem) => {
        setError(saidPlainly(problem));
        look();
      });

  const pass = (row: RelayRow) =>
    (row.passed ? relayShow(row.task) : relayPass(row.task, row.at)).then(look).catch((problem) => {
      setError(saidPlainly(problem));
      look();
    });

  const handOver = () => {
    setHanding("running");
    const ask = (): Promise<Carried | undefined> =>
      carries.current?.now() ?? Promise.resolve(undefined);
    const until = Date.now() + BUSY_AT_MOST;
    const settle = (carried: Carried | undefined) => {
      if (!here.current) return;
      if (carried === "busy" && Date.now() < until) {
        window.setTimeout(() => {
          if (here.current) void ask().then(settle);
        }, BUSY_AGAIN);
        return;
      }
      setHanding(carried === undefined || carried === "busy" ? "failed" : "done");
      look();
      relayHandLines()
        .then((got) => {
          if (here.current) setLines(got);
        })
        .catch(() => {
          if (here.current) setLines(null);
        });
    };
    void handOverRecord()
      .catch(() => undefined)
      .then(ask)
      .then(settle);
  };

  const syncing = carrying !== null && chosenPlace(carrying) !== undefined;

  const at = rows ? newest(rows) : undefined;

  return (
    <main className="scroller min-w-0 flex-1 px-7 pt-5 pb-8">
      <h1 className="text-[21px] font-semibold">{t("pickup")}</h1>
      <p className="mt-1 text-[12.5px] text-faint">{t("pickupLead")}</p>

      <section className="mt-3 flex flex-col gap-2 rounded-[10px] border border-line bg-sheet px-3.5 py-3 text-[12.5px] text-soft">
        <p className="max-w-[64ch]">
          <b className="text-ink">{t("pickupWhatIs")}</b> {t("pickupWhat")}
        </p>
        <p className="max-w-[64ch]">
          <b className="text-ink">{t("pickupWhenIs")}</b> {t("pickupWhen")}
        </p>
        <dl className="grid grid-cols-[max-content_1fr] gap-x-3 gap-y-1.5">
          <dt>
            <span className={`${CHIP} border-accent bg-accent font-semibold text-bg`}>
              {t("relayHand")}
            </span>
          </dt>
          <dd>{t("pickupHandDoes")}</dd>
          <dt>
            <span className={CHIP}>{t("relayCopy")}</span>
          </dt>
          <dd>{t("pickupCopyDoes")}</dd>
          <dt>
            <span className={CHIP}>{t("relayPass")}</span>
          </dt>
          <dd>{t("pickupPassDoes")}</dd>
          <dt>
            <span className={CHIP}>{t("relayConnect")}</span>
          </dt>
          <dd>{t("pickupConnectDoes")}</dd>
          <dt>
            <span className="text-[11.5px] whitespace-nowrap text-accent">
              {t("relaySetUpSync")}
            </span>
          </dt>
          <dd>{t("pickupSyncDoes")}</dd>
        </dl>
      </section>

      <div className="mt-3.5 flex items-center gap-2">
        <span className="mr-auto text-[12.5px] text-faint">
          {rows && at ? perCount("pickupCount", rows.length, { when: stamped(at, minute) }) : null}
        </span>
        <button
          type="button"
          onClick={handOver}
          disabled={handing === "running"}
          title={t("relayHandTitle")}
          className="rounded-md bg-accent px-3 py-1 text-[12.5px] font-semibold text-bg disabled:opacity-60"
        >
          {handing === "running" ? t("relayHanding") : t("relayHand")}
        </button>
      </div>

      {rows && rows.length === 0 ? (
        <p className="mt-3 border-t border-hair pt-3 text-[12.5px] text-faint">
          {t("pickupEmpty")}
        </p>
      ) : null}

      <ul className="mt-1.5 flex flex-col">
        {(rows ?? []).map((row, at, all) => {
          const far = howFar(row);
          const firstOld = row.old && !row.passed && (at === 0 || !all[at - 1].old);
          const firstPassed = row.passed && (at === 0 || !all[at - 1].passed);
          return (
            <li key={row.task} className="flex flex-col border-t border-hair py-2">
              {firstOld ? (
                <span className="pb-1.5 text-[11.5px] font-semibold text-faint">
                  {t("pickupOlderIs")}
                </span>
              ) : null}
              {firstPassed ? (
                <span className="pb-1.5 text-[11.5px] font-semibold text-faint">
                  {t("pickupPassedIs")}
                </span>
              ) : null}
              <div className="flex items-start gap-2">
                <span className="min-w-0 flex-1">
                  <button
                    type="button"
                    onClick={() => void open(row.task)}
                    className="text-left text-[13px] font-medium text-ink hover:underline"
                  >
                    {row.title}
                  </button>
                  {row.list ? (
                    <span className="ml-1.5 text-[11.5px] text-faint">{row.list}</span>
                  ) : null}
                  <span className="block text-[11.5px] text-soft">{whoSaid(row, minute)}</span>
                  {far ? <span className="block text-[11.5px] text-soft">{far}</span> : null}
                  {row.stale ? (
                    <span className="block text-[11.5px] text-hue-amber">{t("relayStale")}</span>
                  ) : null}
                  {row.git ? (
                    <span className="block font-mono text-[11.5px] text-soft">
                      {gitSaid(row.git)}
                    </span>
                  ) : null}
                  {row.git?.cut ? (
                    <span className="block text-[11.5px] text-hue-amber">
                      {fill("relayCut", stamped(row.git.cut, minute))}
                    </span>
                  ) : null}
                </span>
                <button
                  type="button"
                  onClick={() => void copy(row.task)}
                  title={t("relayCopyTitle")}
                  className={BUTTON}
                >
                  {copiedTask === row.task ? t("relayCopied") : t("relayCopy")}
                </button>
                <button
                  type="button"
                  onClick={() => void pass(row)}
                  title={row.passed ? t("relayShowTitle") : t("relayPassTitle")}
                  className={BUTTON}
                >
                  {row.passed ? t("relayShow") : t("relayPass")}
                </button>
              </div>
            </li>
          );
        })}
      </ul>

      {!olderShown && older > 0 ? (
        <div className="border-t border-hair pt-2">
          <button
            type="button"
            onClick={() => setOlderShown(true)}
            className="text-[12.5px] text-accent hover:underline"
          >
            {perCount("pickupOlder", older)}
          </button>
        </div>
      ) : null}

      {handing === "done" || handing === "failed" ? (
        <div role="status" className="flex flex-col gap-1 border-t border-hair pt-2 text-[12.5px]">
          <span className={handing === "done" ? "text-ink" : "text-urgent"}>
            {handing === "done" ? t("relayHanded") : t("relayHandFailed")}
          </span>
          <Steps plan={plan(lines)} />
        </div>
      ) : null}

      {elsewhere && agents?.kind === "connectable" ? (
        <div className="flex items-center gap-2 border-t border-hair pt-2">
          <span className="min-w-0 flex-1 text-[12.5px] text-soft">{t("relayConnectWhy")}</span>
          <button
            type="button"
            onClick={() => {
              setWent(true);
              try {
                sessionStorage.setItem(WENT, "yes");
              } catch {}
              setChosen(landedOn({ page: "agents", shelf: "wired" }));
            }}
            className={BUTTON}
          >
            {t("relayConnect")}
          </button>
        </div>
      ) : null}
      {told && agents?.kind === "connected" ? (
        <span role="status" className="border-t border-hair pt-2 text-[12.5px] text-soft">
          {fill("relayConnected", agents.name)}
        </span>
      ) : null}

      <footer className="flex items-center gap-2 text-[11.5px] text-faint">
        {syncing ? (
          <span>
            {carrying?.last
              ? fill("relaySynced", stamped(carrying.last, minute))
              : t("relayNeverSynced")}
          </span>
        ) : carrying ? (
          <>
            <span className="min-w-0 flex-1">{t("relayNoSync")}</span>
            <button
              type="button"
              onClick={() => setChosen(landedOn({ page: "sync" }))}
              className="text-accent hover:underline"
            >
              {t("relaySetUpSync")}
            </button>
          </>
        ) : null}
      </footer>
    </main>
  );
}

function Steps({ plan }: Readonly<{ plan: Plan }>) {
  const [took, setTook] = useState(false);
  if (plan.kind === "clean") return <span className="text-soft">{t("relayClean")}</span>;
  if (plan.kind === "unknown") {
    return (
      <>
        <span className="text-soft">{t("relayGit")}</span>
        <pre className={COMMANDS}>{GIT_STATUS}</pre>
        <span className="text-soft">{t("relayGitThen")}</span>
      </>
    );
  }
  return (
    <>
      <span className="text-soft">{t("relayRun")}</span>
      {plan.lines.map((one) => (
        <div key={one.folder} className="flex flex-col gap-1">
          {one.main ? <span className="text-soft">{t("relayMain")}</span> : null}
          <pre className={COMMANDS}>{one.commands.join(LINE)}</pre>
        </div>
      ))}
      <button
        type="button"
        onClick={() =>
          void copied(commandsOf(plan.lines))
            .then(() => {
              setTook(true);
              window.setTimeout(() => setTook(false), COPIED_SHOWN);
            })
            .catch(() => {})
        }
        className={`w-fit ${BUTTON}`}
      >
        {took ? t("relayCopied") : t("relayCopyCommands")}
      </button>
      <span className="text-soft">{t("relayNeverRuns")}</span>
    </>
  );
}
