import { useCallback, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { AGENTS_CHANGED } from "../agentsSync";
import { stamped } from "../format";
import { EVENT_WORD } from "../hookWords";
import { fill, t, type Word } from "../locales";
import { saidPlainly } from "../refusal";
import { useMinute } from "../today";
import {
  type AgentHook,
  type DistroState,
  type HookEvent,
  type HookLook,
  type HookState,
  hookAgentNamed,
  hookLook,
  hookLookWsl,
  hookOriginals,
  hookRegister,
  hookTry,
  hookUnregister,
  type Original,
  SHORT_ON_EVERY_TOOL,
  shortOnEveryTool,
  type Tried,
} from "../userHooks";
import { shadowSaid } from "../wiredHooks";
import { Link, LinkedFact } from "./AgentCardParts";
import HookMeterFacts from "./HookMeterFacts";
import Modal from "./Modal";

/// Each new look of a hook, so its card and its dot in the sidebar tell the same state without asking twice.
export const HOOK_LOOKED = "tisty:hook-looked";
const REGISTER_ASKED = "tisty:hook-register-asked";

/** Opens Register for this computer on the hook's card, once an approval wrote its new words. */
export const askHookRegister = (file: string) =>
  window.dispatchEvent(new CustomEvent(REGISTER_ASKED, { detail: file }));

const cameSaid = (came: NonNullable<HookLook["came"]>, now: Date): string =>
  came.via
    ? fill("agentHookCame", came.via, stamped(came.at, now))
    : fill("agentHookCameSomeone", "", stamped(came.at, now));

const STATE_WORD: Record<HookState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookWaiting",
  changed: "agentHookChanged",
  notAgreed: "agentHookNotAgreed",
  placedByAgent: "agentHookNotAgreed",
  elsewhere: "agentHookElsewhere",
  away: "agentHookAway",
};

const DISTRO_WORD: Record<DistroState, Word> = {
  registered: "agentHookRegistered",
  waiting: "agentHookDistroWaiting",
  changed: "agentHookChanged",
};

const button =
  "shrink-0 rounded-md border border-line px-2 py-0.5 text-[11.5px] text-soft hover:border-accent hover:text-accent disabled:text-faint";
const primary =
  "shrink-0 rounded-md bg-accent px-2.5 py-1 text-[12.5px] text-bg disabled:bg-hair disabled:text-soft";

interface Seat {
  readonly distro: string | null;
  readonly state: HookState | DistroState;
  readonly rows: readonly AgentHook[];
  readonly kept: boolean;
}

type Which = "register" | "verify" | "unregister" | "putBack";

/** What went wrong, told on the row of the seat it went wrong in: `distro` null is this computer. */
interface Trouble {
  readonly said: string;
  readonly distro: string | null;
}

const hereSeat = (look: HookLook): Seat => ({
  distro: null,
  state: look.state,
  rows: look.here,
  kept: look.kept,
});

export const registrable = (state: HookState | DistroState) =>
  state === "waiting" || state === "changed" || state === "registered";

const held = (state: HookState | DistroState) => state === "registered" || state === "changed";

// Only what registering again mends: an unread or hand-written file is told in Verify instead.
const strayed = (one: AgentHook): boolean =>
  one.takes && one.installed && !one.unread && !one.apart && !(one.present && one.here);

/// The agents a register would write to: none means no agent on this side can take the hook.
export const takers = (rows: readonly AgentHook[]): AgentHook[] =>
  rows.filter((one) => one.takes && one.installed);

export const brokenHere = (look: HookLook): boolean =>
  look.state === "registered" && (!look.kept || look.here.some(strayed));

const stateSaid = (seat: Seat): string =>
  seat.distro === null
    ? t(STATE_WORD[seat.state as HookState])
    : t(DISTRO_WORD[seat.state as DistroState]);

const agentSaid = (one: AgentHook): Word => {
  if (!one.takes) return "agentHookAgentNoMoment";
  if (one.unread) return "agentHookAgentUnread";
  if (one.apart) return "agentHookAgentApart";
  if (one.stuck === "puzzling") return "agentHookAgentPuzzling";
  if (one.stuck === "linked") return "agentHookAgentLinked";
  if (one.present && !one.here) return "agentHookAgentAstray";
  if (one.present) return "agentHookAgentOk";
  return one.installed ? "agentHookAgentMissing" : "agentHookAgentNotInstalled";
};

// Not installed is told with what Tisty looked for, since an agent connected by its folder alone still lacks it.
const agentLine = (one: AgentHook): string => {
  const word = agentSaid(one);
  return word === "agentHookAgentNotInstalled" && one.sought
    ? fill("agentHookAgentNotFound", one.sought)
    : t(word);
};

const endedSaid = (code: number | null, event: HookEvent): string => {
  const said = String(code ?? "?");
  if (event === "stop") {
    return code === 2 ? t("agentHookTriedHandBack") : fill("agentHookTriedEnds", said);
  }
  if (event === "before-tool" && code === 2) return t("agentHookTriedBlock");
  return fill("agentHookTriedPass", said);
};

const triedSaid = (tried: Tried, event: HookEvent, distro: string | null): string => {
  if (tried.missing && distro) return fill("agentHookTriedMissingWsl", tried.missing, distro);
  if (tried.missing) return fill("agentHookTriedMissing", tried.missing);
  if (tried.timedOut) return t("agentHookTriedLate");
  return endedSaid(tried.code, event);
};

function Script({ text }: Readonly<{ text: string }>) {
  return (
    <pre className="scroller mt-2 max-h-64 overflow-auto rounded-md border border-hair bg-hover px-3 py-2 font-mono text-[12.5px] whitespace-pre-wrap">
      {text}
    </pre>
  );
}

/** What Tisty knows without reading the script: told before the yes, never in its way. */
export function RegisterWarnings({ look, here }: Readonly<{ look: HookLook; here: boolean }>) {
  const missing = here ? look.missing : null;
  if (!missing && !shortOnEveryTool(look)) return null;
  return (
    <ul className="mt-3 flex flex-col gap-1 text-[12.5px] text-hue-amber">
      {shortOnEveryTool(look) && (
        <li>{fill("agentHookShortOnEveryTool", String(SHORT_ON_EVERY_TOOL))}</li>
      )}
      {missing && <li>{fill("agentHookNoInterpreter", missing)}</li>}
    </ul>
  );
}

function RegisterAsk({
  look,
  seat,
  onYes,
  onClose,
}: Readonly<{ look: HookLook; seat: Seat; onYes: () => void; onClose: () => void }>) {
  const minute = useMinute();
  const touched = takers(seat.rows);
  const title = seat.distro
    ? fill("agentHookAskTitleWsl", look.name, seat.distro)
    : fill("agentHookAskTitle", look.name);
  return (
    <Modal title={title} wide onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">
        {fill("agentHookAskSaid", t(EVENT_WORD[look.event]).toLowerCase())}
      </p>
      {look.came && (
        <p className="mt-2 text-[12.5px] text-hue-amber">{cameSaid(look.came, minute)}</p>
      )}
      <Script text={look.script} />
      <RegisterWarnings look={look} here={seat.distro === null} />
      {touched.length === 0 ? (
        <div role="alert" className="mt-3 text-[12.5px] text-soft">
          <p>{t("agentHookAskNobody")}</p>
          {seat.rows.length > 0 && (
            <ul className="mt-1">
              {seat.rows.map((one) => (
                <li key={one.agent} className="[overflow-wrap:anywhere]">
                  {one.name} · {agentLine(one)}
                </li>
              ))}
            </ul>
          )}
        </div>
      ) : (
        <>
          <p className="mt-3 text-[12.5px] font-medium">{t("agentHookAskFiles")}</p>
          <ul className="mt-1 text-[12.5px] text-soft">
            {touched.map((one) => (
              <li key={one.agent} className="[overflow-wrap:anywhere]">
                {one.name} · {one.at}
              </li>
            ))}
          </ul>
        </>
      )}
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={button}>
          {t("agentHookNotNow")}
        </button>
        <button type="button" onClick={onYes} disabled={touched.length === 0} className={primary}>
          {t("agentHookAskYes")}
        </button>
      </div>
    </Modal>
  );
}

function UnregisterAsk({
  look,
  seat,
  onYes,
  onClose,
}: Readonly<{ look: HookLook; seat: Seat; onYes: () => void; onClose: () => void }>) {
  const where = seat.distro ? ` · ${fill("agentHookInDistro", seat.distro)}` : "";
  const touched = seat.rows.filter((one) => one.present);
  return (
    <Modal title={`${t("agentHookUnregister")} · ${look.name}${where}`} onClose={onClose}>
      <p className="text-[13px] leading-relaxed text-soft">
        {seat.distro
          ? fill("agentHookUnregisterSaidWsl", seat.distro)
          : t("agentHookUnregisterSaid")}
      </p>
      {touched.length > 0 && (
        <ul className="mt-2 text-[12.5px] text-soft">
          {touched.map((one) => (
            <li key={one.agent} className="[overflow-wrap:anywhere]">
              {one.name} · {one.at}
            </li>
          ))}
        </ul>
      )}
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={onClose} className={button}>
          {t("agentHookNotNow")}
        </button>
        <button type="button" onClick={onYes} className={primary}>
          {t("agentHookUnregisterYes")}
        </button>
      </div>
    </Modal>
  );
}

/// Asked before Tisty's copy leaves the agents, so an entry it took out is never left out with nothing running.
function PutBackAsk({
  look,
  out,
  onAnswer,
  onClose,
}: Readonly<{
  look: HookLook;
  out: readonly Original[];
  onAnswer: (back: boolean) => void;
  onClose: () => void;
}>) {
  return (
    <Modal title={`${t("agentHookUnregister")} · ${look.name}`} wide closable onClose={onClose}>
      {out.map((one) => (
        <div key={`${one.agent}:${one.at}`} className="mb-3 text-[13px] leading-relaxed">
          <p className="[overflow-wrap:anywhere]">{fill("agentHookOriginalPutBack", one.at)}</p>
          <Script text={one.raw} />
          <p className="mt-2">{fill("agentHookOriginalPutBackAsk", hookAgentNamed(one.agent))}</p>
        </div>
      ))}
      <div className="mt-4 flex justify-end gap-2">
        <button type="button" onClick={() => onAnswer(false)} className={button}>
          {t("agentHookOriginalPutBackNo")}
        </button>
        <button type="button" onClick={() => onAnswer(true)} className={primary}>
          {t("agentHookOriginalPutBackYes")}
        </button>
      </div>
    </Modal>
  );
}

function VerifyPanel({
  look,
  seat,
  onTry,
  onUnregister,
  onClose,
}: Readonly<{
  look: HookLook;
  seat: Seat;
  onTry: () => Promise<Tried>;
  onUnregister: () => void;
  onClose: () => void;
}>) {
  const [asking, setAsking] = useState(false);
  const [tried, setTried] = useState<Tried | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const run = () => {
    setAsking(false);
    onTry()
      .then(setTried)
      .catch((problem) => setTrouble(saidPlainly(problem)));
  };
  const registered = seat.state === "registered";
  const [dropping, setDropping] = useState(false);
  const where = seat.distro ? ` · ${fill("agentHookInDistro", seat.distro)}` : "";
  return (
    <Modal title={`${t("agentHookVerify")} · ${look.name}${where}`} wide closable onClose={onClose}>
      <p className="text-[13px] font-medium">{stateSaid(seat)}</p>
      {!look.door && <p className="mt-1 text-[12.5px] text-hue-amber">{t("agentHookDoorShut")}</p>}
      {registered && !seat.kept && (
        <p className="mt-1 text-[12.5px] text-hue-amber">{t("agentHookScriptGone")}</p>
      )}
      <ul className="mt-2 flex flex-col gap-1 text-[12.5px]">
        {seat.rows.map((one) => (
          <li key={one.agent} className="[overflow-wrap:anywhere]">
            <span className="font-medium">{one.name}</span>
            <span className="text-soft">
              {" · "}
              {one.shadow ? shadowSaid(one.shadow) : agentLine(one)}
            </span>
            {one.present && one.trustedByHand && (
              <span className="block text-soft">{t("agentGroupHooksCodex")}</span>
            )}
          </li>
        ))}
      </ul>
      {asking && (
        <div className="mt-3 rounded-md border border-hue-amber/40 px-3 py-2">
          <p className="text-[12.5px] text-hue-amber">
            {seat.distro ? fill("agentHookTrySaidWsl", seat.distro) : t("agentHookTrySaid")}
          </p>
          {!registered && <Script text={look.script} />}
          <div className="mt-2 flex justify-end gap-2">
            <button type="button" onClick={() => setAsking(false)} className={button}>
              {t("agentHookNotNow")}
            </button>
            <button type="button" onClick={run} className={primary}>
              {t("agentHookTryYes")}
            </button>
          </div>
        </div>
      )}
      {tried && (
        <div className="mt-3 text-[12.5px]">
          <p className="font-medium">
            {triedSaid(tried, look.event, seat.distro)} ·{" "}
            {fill("agentHookTriedTook", String(tried.tookMs))}
          </p>
          {tried.said && <Script text={tried.said} />}
          <p className="mt-1 text-soft">{t("agentHookTriedPath")}</p>
        </div>
      )}
      {trouble && <p className="mt-2 text-[12.5px] text-urgent">{trouble}</p>}
      <div className="mt-4 flex flex-wrap justify-end gap-2">
        {held(seat.state) && !dropping && (
          <button type="button" onClick={() => setDropping(true)} className={button}>
            {t("agentHookUnregister")}
          </button>
        )}
        {dropping && (
          <>
            <button type="button" onClick={() => setDropping(false)} className={button}>
              {t("agentHookNotNow")}
            </button>
            <button type="button" onClick={onUnregister} className={primary}>
              {t("agentHookUnregisterYes")}
            </button>
          </>
        )}
        {registrable(seat.state) && !asking && (
          <button type="button" onClick={() => setAsking(true)} className={button}>
            {t("agentHookTry")}
          </button>
        )}
      </div>
    </Modal>
  );
}

/** A hook's look, asked once on mount and kept in step with every other look of the same file. */
export function useHookLook(file: string, again?: string) {
  const [look, setLook] = useState<HookLook | null>(null);
  const [trouble, setTrouble] = useState<Trouble | null>(null);
  useEffect(() => {
    const heard = (e: Event) => {
      const now = (e as CustomEvent<HookLook>).detail;
      if (now?.file === file) setLook(now);
    };
    window.addEventListener(HOOK_LOOKED, heard);
    return () => window.removeEventListener(HOOK_LOOKED, heard);
  }, [file]);
  const told = useCallback((now: HookLook) => {
    setLook(now);
    window.dispatchEvent(new CustomEvent(HOOK_LOOKED, { detail: now }));
  }, []);
  const looked = useCallback(() => {
    setTrouble(null);
    return hookLook(file)
      .then((now) => {
        if (now) told(now);
        return now;
      })
      .catch((problem) => {
        setTrouble({ said: saidPlainly(problem), distro: null });
        return null;
      });
  }, [file, told]);
  // A new state on the page looks again, while the last look stays shown.
  useEffect(() => {
    looked();
  }, [looked, again]);
  return { look, trouble, setTrouble, looked, told };
}

function useHookSeats(file: string, writable: boolean, again?: string) {
  const { look, trouble, setTrouble, looked, told } = useHookLook(file, again);
  const [open, setOpen] = useState<{
    which: Which;
    seat: Seat;
    out?: readonly Original[];
  } | null>(null);
  const failed = (distro: string | null) => (problem: unknown) =>
    setTrouble({ said: saidPlainly(problem), distro });
  const opened = (which: Which, distro?: string) => {
    if (!distro) {
      looked().then((now) => now && setOpen({ which, seat: hereSeat(now) }));
      return;
    }
    Promise.all([looked(), hookLookWsl(file, distro)])
      .then(([now, rows]) => {
        if (!now) return;
        const state = now.distros.find((one) => one.name === distro)?.state ?? "waiting";
        setOpen({ which, seat: { distro, state, rows, kept: true } });
      })
      .catch(failed(distro));
  };
  const settled = (now: HookLook) => {
    told(now);
    window.dispatchEvent(new Event(AGENTS_CHANGED));
  };
  const register = (shown: HookLook, seat: Seat) => {
    setOpen(null);
    hookRegister(shown.file, shown.print, seat.distro ?? undefined)
      .then(settled)
      .catch(failed(seat.distro));
  };
  const dropped = (shown: HookLook, seat: Seat, back: boolean) => {
    setOpen(null);
    hookUnregister(shown.file, seat.distro ?? undefined, back)
      .then(settled)
      .catch(failed(seat.distro));
  };
  // An entry Tisty took out of an agent here is asked about first: put back, it runs once Tisty's copy leaves.
  const unregister = (shown: HookLook, seat: Seat) => {
    if (seat.distro) return dropped(shown, seat, true);
    void hookOriginals(shown.file)
      .then((all) => (all ?? []).filter((one) => one.state === "taken" || one.state === "putBack"))
      .catch((): Original[] => [])
      .then((out) =>
        out.length > 0 ? setOpen({ which: "putBack", seat, out }) : dropped(shown, seat, true),
      );
  };
  const close = () => setOpen(null);
  const opening = useRef(opened);
  opening.current = opened;
  useEffect(() => {
    if (!writable) return;
    const asked = (e: Event) => {
      if ((e as CustomEvent<string>).detail === file) opening.current("register");
    };
    window.addEventListener(REGISTER_ASKED, asked);
    return () => window.removeEventListener(REGISTER_ASKED, asked);
  }, [file, writable]);
  const windows =
    look && open
      ? createPortal(
          open.which === "register" ? (
            <RegisterAsk
              look={look}
              seat={open.seat}
              onYes={() => register(look, open.seat)}
              onClose={close}
            />
          ) : open.which === "unregister" ? (
            <UnregisterAsk
              look={look}
              seat={open.seat}
              onYes={() => unregister(look, open.seat)}
              onClose={close}
            />
          ) : open.which === "putBack" ? (
            <PutBackAsk
              look={look}
              out={open.out ?? []}
              onAnswer={(back) => dropped(look, open.seat, back)}
              onClose={close}
            />
          ) : (
            <VerifyPanel
              look={look}
              seat={open.seat}
              onTry={() =>
                hookTry(look.file, look.print, open.seat.distro ?? undefined).finally(looked)
              }
              onUnregister={() => unregister(look, open.seat)}
              onClose={close}
            />
          ),
          document.body,
        )
      : null;
  return { look, trouble, opened, windows };
}

function SeatLinks({
  asks,
  drops,
  onOpen,
}: Readonly<{ asks: boolean; drops: boolean; onOpen: (which: Which) => void }>) {
  return (
    <>
      {asks && <Link label={t("agentHookRegister")} onClick={() => onOpen("register")} />}
      <Link label={t("agentHookVerify")} onClick={() => onOpen("verify")} />
      {drops && <Link label={t("agentHookUnregister")} onClick={() => onOpen("unregister")} />}
    </>
  );
}

/// On a hook's card, whether it runs on this computer and in each WSL distro, each with its quiet Register and Verify.
export function HookSeatFacts({
  file,
  writable,
  fallback,
  again,
}: Readonly<{ file: string; writable: boolean; fallback: string; again?: string }>) {
  const minute = useMinute();
  const { look, trouble, opened, windows } = useHookSeats(file, writable, again);
  const troubleIn = (distro: string | null) =>
    trouble?.distro === distro ? trouble.said : undefined;
  return (
    <>
      <LinkedFact
        label={t("agentHookSeatHere")}
        value={look && registrable(look.state) ? t(STATE_WORD[look.state]) : fallback}
        note={troubleIn(null)}
      >
        {writable && look && (
          <SeatLinks
            asks={look.state === "waiting" || look.state === "changed" || brokenHere(look)}
            drops={held(look.state)}
            onOpen={(which) => opened(which)}
          />
        )}
      </LinkedFact>
      {look?.distros.map((one) => (
        <LinkedFact
          key={one.name}
          label={fill("agentHookInDistro", one.name)}
          value={t(DISTRO_WORD[one.state])}
          note={troubleIn(one.name)}
        >
          {writable && (
            <SeatLinks
              asks={one.state !== "registered"}
              drops={held(one.state)}
              onOpen={(which) => opened(which, one.name)}
            />
          )}
        </LinkedFact>
      ))}
      {look?.came && (
        <LinkedFact label={t("agentHookCameLabel")} value={cameSaid(look.came, minute)} />
      )}
      {look && registrable(look.state) && (
        <HookMeterFacts
          name={look.name}
          print={look.print}
          waits={look.state === "changed"}
          event={look.event}
        />
      )}
      {writable && windows}
    </>
  );
}
