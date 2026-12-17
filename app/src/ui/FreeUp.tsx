import { useState } from "react";
import { freesSpace } from "../clouds";
import {
  type About,
  type Astray,
  type Came,
  type Carrying,
  checked,
  type Freeing,
  type Joined,
  type Pair,
  type Reviewed,
  retireAttachment,
  retireAttachments,
  revealed,
  twinned,
  twinsJoin,
  type Unused,
} from "../core";
import { weigh } from "../format";
import { fill, perCount, t } from "../locales";
import { saidPlainly } from "../refusal";
import { sure } from "../sure";
import { useMinute } from "../today";
import { cameWords } from "./arrived";
import { type Run, type Which, type Word, working } from "./Card";
import { useCareful } from "./Careful";
import { DANGERS } from "./dangers";
import FreeSpace from "./FreeSpace";
import { hushed } from "./Keys";
import { Band, dated, Line, mild, risky } from "./Rows";
import Twins from "./Twins";
import { useSince } from "./useSince";
import { held as isHeld, type Working } from "./working";

// A file whose arrival is known shows that day; its date on this disk only when nothing else says.
function LooseRow({
  one,
  came,
  held,
  onDrop,
}: Readonly<{ one: Astray; came?: Came; held: boolean; onDrop: () => void }>) {
  const minute = useMinute();
  return (
    <li className="flex items-baseline justify-between gap-4">
      <span className="flex min-w-0 flex-col">
        <span className="font-mono text-[11.5px] break-all text-soft">
          {one.at.split("/").pop()}
        </span>
        {came && <span className="text-[11.5px] text-faint">{cameWords(came, minute)}</span>}
      </span>
      <span className="flex shrink-0 items-baseline gap-2.5 tabular-nums">
        <span className="text-faint">
          {`${weigh(one.bytes)}${came ? "" : ` · ${dated(one.when, minute)}`}${
            one.shared ? ` · ${t("looseShared")}` : ""
          }`}
        </span>
        <button type="button" disabled={held} onClick={onDrop} className={risky}>
          {t("looseDrop")}
        </button>
      </span>
    </li>
  );
}

interface Props {
  audit: Reviewed | null;
  setAudit: (audit: Reviewed) => void;
  build: About | null;
  state: Carrying;
  freeing: Freeing | null;
  setFreeing: (freeing: Freeing | null) => void;
  days: number;
  setDays: (days: number) => void;
  busy: Working;
  run: Run;
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
  clear: (card: Which) => void;
  onDoc?: (paper: string) => void;
}

export default function FreeUp({
  audit,
  setAudit,
  build,
  state,
  freeing,
  setFreeing,
  days,
  setDays,
  busy,
  run,
  tell,
  fail,
  clear,
  onDoc,
}: Props) {
  const held = isHeld(busy, "loose");
  const careful = useCareful();
  const twinsHeld = isHeld(busy, "twins");
  const secs = useSince(busy.has("twins"), busy.get("twins"));
  const [alike, setAlike] = useState<Pair[] | null>(null);

  const [unused, setUnused] = useState<Unused | null>(null);
  const loose = audit?.loose ?? 0;
  const [aside, setAside] = useState<string[]>([]);
  const [looks, setLooks] = useState(0);
  const [joining, setJoining] = useState(false);
  const join = (keep: string, go: string[]) => {
    setJoining(true);
    const asked = twinsJoin(keep, go).then((done) => {
      // A copy left on disk keeps the pair listed with only what is still there, to be joined again.
      setAlike(
        (was) =>
          was
            ?.map((one) =>
              one.copies.some((copy) => copy.at === keep)
                ? {
                    ...one,
                    copies: one.copies.filter(
                      (copy) => copy.at === keep || done.left.includes(copy.at),
                    ),
                  }
                : one,
            )
            .filter((one) => one.copies.length > 1) ?? null,
      );
      return done;
    });
    void asked.finally(() => setJoining(false)).catch(() => undefined);
    run("twins", asked, (done: Joined) => {
      const joined = perCount("twinsJoined", done.relinked, { name: weigh(done.freed) });
      const many = done.left.length;
      const left = perCount("twinsLeft", many);
      tell({ card: "twins", text: many > 0 ? `${joined} ${left}` : joined });
      void checked().then(setAudit, () => undefined);
    });
  };
  const keyOf = (one: Pair) => one.copies.map((copy) => copy.at).join("|");
  const shownTwins = (alike ?? []).filter((one) => !aside.includes(keyOf(one)));
  // A copy nothing links to is already counted as loose, so only what loose leaves out adds here.
  const doubled = shownTwins.reduce((sum, one) => {
    const each = one.bytes / Math.max(one.copies.length - 1, 1);
    const counted = audit ? one.copies.filter((copy) => copy.links.length === 0).length : 0;
    return sum + Math.max(one.bytes - each * counted, 0);
  }, 0);
  const frees = state.freesSpace && freesSpace(state.cloudProvider);
  const total = (audit?.looseBytes ?? 0) + (frees ? (unused?.bytes ?? 0) : 0) + doubled;

  const letGo = (one: Astray) => {
    if (held) return;
    const named = one.at.split("/").pop() ?? one.at;
    sure(fill(one.shared ? "looseDropSharedSure" : "looseDropSure", named))
      .then(
        (sure) =>
          sure &&
          run("loose", retireAttachment(one.at).then(checked), (now) => {
            setAudit(now);
            tell({ card: "loose", text: t("looseDropped") });
          }),
      )
      .catch((e) => fail({ card: "loose", text: saidPlainly(e) }));
  };

  const letGoOfAll = (astray: Astray[]) => {
    if (held || astray.length === 0) return;
    careful
      .ask(DANGERS.loose(astray.length))
      .then((yes) => {
        if (!yes) return;
        run("loose", retireAttachments(astray.map((one) => one.at)).then(checked), (now) => {
          setAudit(now);
          tell({ card: "loose", text: t("looseDropped") });
        });
      })
      .catch((e) => fail({ card: "loose", text: saidPlainly(e) }));
  };

  return (
    <>
      {careful.shown}
      <Band label={t("freeTitle")} />
      {audit && (
        <p className="mb-1.5 text-[12.5px] tabular-nums text-soft">
          {total > 0 ? fill("freeTotal", weigh(total)) : t("freeNothing")}
        </p>
      )}
      <div className="border-t border-hair">
        <Line
          row="loose"
          why={
            <>
              <span className="block">{t("looseWhat")}</span>
              {audit && loose === 0 && <span className="mt-1 block">{t("looseNone")}</span>}
            </>
          }
          which="loose"
          more={
            audit &&
            loose > 0 && (
              <>
                {audit.machines.some(hushed) && (
                  <p className="mt-1.5 text-[12.5px] leading-relaxed text-soft">{t("looseWait")}</p>
                )}
                <ul className="scroller mt-2 flex max-h-[22rem] flex-col gap-1 overflow-y-auto text-[12.5px]">
                  {audit.astray.map((one) => (
                    <LooseRow
                      key={one.at}
                      one={one}
                      came={audit.came?.[one.at]}
                      held={held}
                      onDrop={() => letGo(one)}
                    />
                  ))}
                </ul>
                <div className="mt-2.5 flex flex-wrap items-center gap-2.5">
                  <button
                    type="button"
                    disabled={held}
                    onClick={() => letGoOfAll(audit.astray)}
                    className={risky}
                  >
                    {fill("upkeepSafeAll", String(loose), weigh(audit.looseBytes))}
                  </button>
                  <button
                    type="button"
                    disabled={!build}
                    onClick={() =>
                      build &&
                      revealed(build.store).catch((e) =>
                        fail({ card: "loose", text: saidPlainly(e) }),
                      )
                    }
                    className={mild}
                  >
                    {t("aboutReveal")}
                  </button>
                </div>
              </>
            )
          }
        />
        <Line
          row="twins"
          why={t("twinsWhat")}
          which="twins"
          more={
            alike && (
              <>
                {shownTwins.length === 0 && (
                  <p className="mt-2 text-[12.5px] text-faint">
                    {t(alike.length === 0 ? "twinsNone" : "twinsAside")}
                  </p>
                )}
                {shownTwins.length > 0 && (
                  <ul className="scroller mt-2 flex max-h-[32rem] flex-col gap-4 overflow-y-auto">
                    {shownTwins.map((one) => (
                      <Twins
                        key={`${looks}:${keyOf(one)}`}
                        pair={one}
                        busy={twinsHeld}
                        onJoin={join}
                        onLater={() => setAside((was) => [...was, keyOf(one)])}
                        onDoc={onDoc}
                      />
                    ))}
                  </ul>
                )}
              </>
            )
          }
        >
          <button
            type="button"
            disabled={twinsHeld}
            onClick={() =>
              run("twins", twinned, (found: Pair[]) => {
                setAside([]);
                setLooks((was) => was + 1);
                setAlike(found);
              })
            }
            className={mild}
          >
            {busy.has("twins") && !joining
              ? working("twinsLooking", secs)
              : t(alike ? "twinsAgain" : "twinsRun")}
          </button>
        </Line>
        {frees && (
          <FreeSpace
            busy={busy}
            freeing={freeing}
            setFreeing={setFreeing}
            days={days}
            setDays={setDays}
            clear={clear}
            fail={fail}
            onFound={setUnused}
          />
        )}
      </div>
    </>
  );
}
