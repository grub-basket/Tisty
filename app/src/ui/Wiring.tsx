import { useEffect, useState } from "react";
import { allParts, skillsBehind } from "../agentsAmiss";
import { addExtras, bringing, mendOne, mendSkills, type Outcome } from "../agentsMending";
import { hooksToken, markOffered, takesHooks } from "../agentsOffered";
import { AGENTS_CHANGED, type TistySkills, tistySkills, tistySkillsTake } from "../agentsSync";
import {
  type Assistant,
  hooked,
  leaveToPlugin,
  recordsForget,
  seenAgents,
  unwireAgent,
  type Wired,
  wireAgent,
  wiringKnown,
  wslDistros,
  wslSeen,
} from "../core";
import { connectedByPlugin } from "../hookBringers";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import { useMinute } from "../today";
import { trustedByHand } from "../wiredHooks";
import { looked, remember } from "../wslLooked";
import type { Run, Word } from "./Card";
import DistroAgents from "./DistroAgents";
import type { OnHook } from "./Hooking";
import { JoinAsk, type JoinWith } from "./MendAsk";
import { foldersBehind, teaches } from "./TistySkills";
import Rows from "./WiredRow";

const ready = (one: Wired) =>
  !one.wired &&
  !one.byPlugin &&
  !one.astray &&
  !one.apart &&
  !one.unread &&
  !one.byHand &&
  !one.maybe;

const small =
  "self-start rounded-md border border-line px-2.5 py-0.5 text-[12.5px] text-soft hover:border-accent hover:text-accent";

interface Props {
  agents: Wired[] | null;
  setAgents: (all: Wired[]) => void;
  hands: Assistant[] | null;
  skills?: TistySkills | null;
  setSkills?: (now: TistySkills) => void;
  learnPlugged?: (ids: string[], gone: string[]) => void;
  inDistros?: Wired[];
  lookDistros?: () => void;
  wakes?: boolean;
  paused?: boolean;
  held: boolean;
  quietly: Run;
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
  wroteSaid: (hand: Assistant | undefined, now: Date) => string;
}

export default function Wiring({
  agents,
  setAgents,
  hands,
  skills,
  setSkills,
  learnPlugged,
  inDistros,
  lookDistros,
  wakes = true,
  paused = false,
  held,
  quietly,
  tell,
  fail,
  wroteSaid,
}: Props) {
  const minute = useMinute();
  const [distros, setDistros] = useState<string[]>([]);
  const [inside, setInside] = useState<Record<string, { shut: boolean; seen: Wired[] }>>({});
  const [known, setKnown] = useState<Wired[] | null>(null);
  const [asked, setAsked] = useState("");
  const [joiningAll, setJoiningAll] = useState(false);
  const lookHere = () => {
    seenAgents()
      .then(setAgents)
      .catch((e) => fail({ card: "wiring", text: saidPlainly(e) }));
  };

  const look = (name: string) =>
    quietly("wiring", wslSeen(name), (found) => {
      setInside((was) => ({ ...was, [name]: { shut: found.distro.shut, seen: found.seen } }));
      remember([...new Set([...looked(), name])]);
      lookDistros?.();
    });

  // The startup look and this list read the same distros, so a fix made from either shows in both.
  useEffect(() => {
    const names = new Set((inDistros ?? []).flatMap((one) => (one.place ? [one.place] : [])));
    if (names.size === 0) return;
    setInside((was) => {
      const now = { ...was };
      for (const name of names) {
        const seen = (inDistros ?? []).filter((one) => one.place === name);
        now[name] = { shut: was[name]?.shut ?? false, seen };
      }
      return now;
    });
  }, [inDistros]);

  useEffect(() => {
    wslDistros()
      .then((found) => {
        const all = Array.isArray(found) ? found : [];
        setDistros(all);
        for (const name of wakes ? all.filter((one) => looked().includes(one)) : []) {
          wslSeen(name)
            .then((found) =>
              setInside((was) => ({
                ...was,
                [name]: { shut: found.distro.shut, seen: found.seen },
              })),
            )
            .catch(() => undefined);
        }
      })
      .catch(() => undefined);
  }, [wakes]);

  const place = (one: Wired, now: Wired[]) => {
    if (one.place) {
      const at = one.place;
      setInside((was) => ({ ...was, [at]: { shut: was[at]?.shut ?? false, seen: now } }));
      lookDistros?.();
    } else setAgents(now);
  };

  // The connection stays even when its hooks could not be added, and what stopped them is said.
  const joined = async (one: Wired, withHooks: boolean) => {
    const seen = await wireAgent(one.id).catch((e) => {
      if (connectedByPlugin(e)) return null;
      throw e;
    });
    if (seen === null) {
      const now = one.place ? (await wslSeen(one.place)).seen : await seenAgents();
      return { seen: now, why: [`${one.name}: ${t("wiredByPlugin")}`] };
    }
    if (!withHooks || !takesHooks(one)) return { seen, why: [] };
    return hooked(one.id, true)
      .then((now) => ({ seen: now, why: [] as string[] }))
      .catch((e) => ({ seen, why: [`${one.name}: ${saidPlainly(e)}`] }));
  };

  // The yes to connect is the yes to Tisty's skills too, and what stops them never undoes the connection.
  const taught = (wanted: boolean): Promise<string[]> =>
    wanted
      ? tistySkillsTake(true)
          .then((now) => {
            setSkills?.(now);
            window.dispatchEvent(new Event(AGENTS_CHANGED));
            return [];
          })
          .catch((e) => [`${t("tistySkills")}: ${saidPlainly(e)}`])
      : Promise.resolve([]);

  const freshly = (why: string[]) =>
    tell({ card: "wiring", text: [t("wiringFresh"), ...why].join(" ") });

  const join = (one: Wired, withThem: JoinWith = { hooks: false, skills: false }) => {
    const out = one.wired || !!one.apart;
    const work = async () => {
      try {
        return await (out
          ? unwireAgent(one.id).then((seen) => ({ seen, why: [] as string[] }))
          : joined(one, withThem.hooks).then(async ({ seen, why }) => ({
              seen,
              why: [...why, ...(await taught(withThem.skills))],
            })));
      } catch (e) {
        if (one.place) look(one.place);
        else lookHere();
        throw e;
      }
    };
    quietly("wiring", work(), ({ seen, why }) => {
      place(one, seen);
      if (out) {
        tell({ card: "wiring", text: t("wiringGone") });
        return;
      }
      markOffered([one.id]);
      freshly(why);
    });
  };

  const said = (all: Outcome[]) => {
    const failed = all.flatMap((one) =>
      (one.failed ?? []).map(({ what, why }) =>
        fill("mendRowFailed", one.name, what ? `${what}: ${why}` : why),
      ),
    );
    const done = all
      .filter((one) => one.done)
      .map((one) => fill(one.wrote ? "mendRowDone" : "mendRowSkills", one.name, one.done));
    const card = "wiring" as const;
    if (failed.length > 0) fail({ card, text: [...done, ...failed].join(" ") });
    else tell({ card, text: done.join(" ") });
  };

  const fix = (one: Wired) =>
    quietly(
      "wiring",
      async () => {
        const mended = await mendOne({ one, parts: allParts(one) });
        const taught = one.place ? [] : await mendSkills(skills ?? null);
        return { seen: mended.seen, told: [mended.said, ...taught] };
      },
      ({ seen, told }) => {
        if (seen) place(one, seen);
        else if (one.place) look(one.place);
        else lookHere();
        learnPlugged?.(bringing(told, true), bringing(told, false));
        said(told);
      },
    );

  const hook: OnHook = (one, on) => {
    quietly("wiring", hooked(one.id, on), (now) => {
      place(one, now);
      if (on) {
        const fresh = t("hooksFresh");
        tell({
          card: "wiring",
          text: trustedByHand(one) ? `${fresh} ${t("hooksCodexTrust")}` : fresh,
        });
        return;
      }
      markOffered([hooksToken(one.id)]);
      const left = now.find((it) => it.id === one.id)?.hooks;
      if (left?.on) fail({ card: "wiring", text: fill("hooksPuzzling", left.at) });
      else tell({ card: "wiring", text: t(left?.apart ? "hooksGoneApart" : "hooksGone") });
    });
  };

  const leave = (one: Wired) =>
    quietly("wiring", leaveToPlugin(one.id), (now) => {
      place(one, now);
      tell({ card: "wiring", text: t("wiredLeft") });
    });

  const forget = (one: Wired) =>
    quietly("wiring", recordsForget(one.id), (now) => {
      place(one, now);
      tell({ card: "wiring", text: t("wiredForgot") });
    });

  const complete = (one: Wired, withThem: JoinWith) =>
    quietly("wiring", addExtras(withThem.hooks ? [one] : [], withThem.skills), (told) => {
      if (one.place) look(one.place);
      else lookHere();
      if (withThem.skills)
        tistySkills()
          .then((now) => setSkills?.(now))
          .catch(() => undefined);
      learnPlugged?.(bringing(told, true), bringing(told, false));
      said(told);
      if (withThem.hooks && trustedByHand(one))
        tell({ card: "wiring", text: t("hooksCodexTrust") });
    });

  const waiting = [
    ...(agents ?? []).filter(ready),
    ...Object.values(inside).flatMap((one) => (one.shut ? [] : one.seen.filter(ready))),
  ];
  const all = (withThem: JoinWith = { hooks: false, skills: false }) =>
    quietly(
      "wiring",
      waiting
        .reduce<Promise<string[]>>(async (before, one) => {
          const said = await before;
          const { why } = await joined(one, withThem.hooks);
          return [...said, ...why];
        }, Promise.resolve([]))
        .then(async (said) => [...said, ...(await taught(withThem.skills))]),
      (why) => {
        markOffered(waiting.filter((one) => !one.place).map((one) => one.id));
        freshly(why);
        for (const one of waiting) {
          if (one.place) look(one.place);
        }
        if (waiting.some((one) => !one.place)) lookHere();
      },
    );

  const asksAll = waiting.some(takesHooks) || teaches(waiting, skills);

  // Assistants installed or moved while the window was open show up without closing it.
  const lookAgain = () => {
    lookHere();
    for (const name of Object.keys(inside)) look(name);
  };
  const hand = (one: Wired) =>
    wroteSaid(
      hands?.find((it) => it.via === one.id),
      minute,
    );
  const others = hands?.filter((it) => !agents?.some((one) => one.id === it.via)) ?? [];
  const found = (known ?? []).filter(
    (one) => asked.trim().length > 0 && one.name.toLowerCase().includes(asked.trim().toLowerCase()),
  );

  return (
    <>
      <p className="text-[12.5px] leading-relaxed text-soft">{t("wiringWhat")}</p>
      <p className="mt-1.5 text-[12.5px] leading-relaxed text-soft">{t("wiredPartsWhat")}</p>
      <div className="mt-2 flex flex-wrap items-center gap-2">
        <button
          type="button"
          disabled={held}
          onClick={lookAgain}
          className="shrink-0 rounded-md border border-line px-2.5 py-1 text-[12.5px] hover:bg-hover disabled:text-faint"
        >
          {t("wiringLookAgain")}
        </button>
        {waiting.length > 0 && (
          <button
            type="button"
            disabled={held}
            aria-expanded={asksAll ? joiningAll : undefined}
            onClick={() => (asksAll ? setJoiningAll(!joiningAll) : all())}
            className="shrink-0 rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft"
          >
            {fill("wiringAll", String(waiting.length))}
          </button>
        )}
      </div>

      {joiningAll && waiting.length > 0 && (
        <JoinAsk
          all={waiting}
          skills={skills}
          held={held}
          onYes={(withThem) => {
            setJoiningAll(false);
            all(withThem);
          }}
          onNo={() => setJoiningAll(false)}
        />
      )}

      {agents?.length === 0 && (
        <p className="mt-3 text-[12.5px] leading-relaxed text-faint">{t("wiringNone")}</p>
      )}
      {agents && agents.length > 0 && (
        <div className="mt-3">
          <Rows
            all={agents}
            hands={hand}
            held={held}
            onJoin={join}
            paused={paused}
            onHook={hook}
            onFix={fix}
            onComplete={complete}
            onLeave={leave}
            onForget={forget}
            skills={skills}
            onSkills={setSkills}
            behind={skills && skillsBehind(skills) ? foldersBehind(skills) : undefined}
          />
        </div>
      )}

      {distros.map((name) => (
        <section key={name} className="mt-4">
          <span className="block text-[11.5px] font-semibold tracking-[0.06em] text-faint uppercase">
            {fill("wslTitle", name)}
          </span>
          {!inside[name] && (
            <div className="mt-1.5 flex items-center gap-3 rounded-[10px] border border-hair px-3 py-2.5">
              <span className="min-w-0 flex-1 text-[12.5px] text-soft">{t("wslLookWhy")}</span>
              <button type="button" disabled={held} onClick={() => look(name)} className={small}>
                {fill("wslLook", name)}
              </button>
            </div>
          )}
          {inside[name]?.shut && (
            <p className="mt-1.5 text-[12.5px] leading-relaxed text-high">
              {fill("wslShutSaid", name)}
            </p>
          )}
          {inside[name] && inside[name].seen.length === 0 && (
            <p className="mt-1.5 text-[12.5px] text-faint">{fill("wslNone", name)}</p>
          )}
          {inside[name] && inside[name].seen.length > 0 && (
            <div className="mt-1.5">
              <Rows
                all={inside[name].seen}
                held={held || inside[name].shut}
                paused={paused}
                onJoin={join}
                onHook={hook}
                onFix={fix}
                onComplete={complete}
                onLeave={leave}
                onForget={forget}
              />
            </div>
          )}
          {inside[name] && <DistroAgents name={name} held={held} fail={fail} />}
        </section>
      ))}

      <section className="mt-4">
        <label
          htmlFor="wiring-search"
          className="block text-[11.5px] font-semibold tracking-[0.06em] text-faint uppercase"
        >
          {t("wiringSearch")}
        </label>
        <input
          id="wiring-search"
          type="search"
          value={asked}
          placeholder={t("wiringSearchHint")}
          onFocus={() => {
            if (known === null)
              wiringKnown()
                .then(setKnown)
                .catch(() => setKnown([]));
          }}
          onChange={(e) => setAsked(e.target.value)}
          className="mt-1.5 w-full rounded-md border border-line bg-bg px-2.5 py-1.5 text-[12.5px]"
        />
        {found.length > 0 && (
          <div className="mt-2">
            <Rows
              all={found}
              held={held}
              paused={paused}
              onJoin={join}
              onHook={hook}
              onFix={fix}
              onComplete={complete}
              onLeave={leave}
              onForget={forget}
              skills={skills}
              onSkills={setSkills}
            />
          </div>
        )}
      </section>

      {others.length > 0 && (
        <section className="mt-4">
          <span className="block text-[11.5px] font-semibold tracking-[0.06em] text-faint uppercase">
            {t("wiringOthers")}
          </span>
          {others.map((it) => (
            <div
              key={it.via ?? "unnamed"}
              className="mt-1.5 flex items-center gap-3 rounded-[10px] border border-hair px-3 py-2.5"
              title={it.via ? undefined : t("assistantUnnamedWhy")}
            >
              <span className="min-w-0 flex-1">
                <span className="block text-[13px] font-semibold">
                  {it.named || t("assistantUnnamed")}
                </span>
                <span className="block text-[12.5px] text-soft">{wroteSaid(it, minute)}</span>
              </span>
            </div>
          ))}
        </section>
      )}
    </>
  );
}
