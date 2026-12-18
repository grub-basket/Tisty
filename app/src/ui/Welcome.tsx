import { useCallback, useEffect, useRef, useState } from "react";
import { stillApart, walkThrough } from "../apart";
import { toldAside } from "../coming";
import {
  ALIAS_AT_MOST,
  chooseSync,
  guide,
  joining,
  type Kin,
  keepClosing,
  keepLocale,
  placePeek,
  type Settled,
  sign,
  sowLists,
  syncKin,
  syncNow,
  syncState,
  wakeFor,
} from "../core";
import { adopt, spokenTongues, t, tongueNow } from "../locales";
import { folderAhead, saidPlainly } from "../refusal";
import { causeSaid, lasts } from "../syncSaid";
import Apart, { type Door } from "./Apart";
import Bringing from "./Bringing";
import Choosing from "./Choosing";
import Modal from "./Modal";
import Older from "./Older";
import WelcomeAgents, { Dots } from "./WelcomeAgents";

interface Props {
  onDone: (paper?: string) => void;
}

type Step = "tongue" | "copies" | "signing" | "agents";

const STEPS: Step[] = ["tongue", "copies", "signing", "agents"];

const TRIES = 3;

const BREATH = 500;

function Choice({
  said,
  why,
  onPick,
  busy,
  on,
  testid,
}: {
  said: string;
  why?: string;
  onPick: () => void;
  busy: boolean;
  on?: boolean;
  testid?: string;
}) {
  return (
    <button
      type="button"
      data-testid={testid}
      disabled={busy}
      aria-pressed={on}
      onClick={onPick}
      className={`rounded-[10px] border px-3.5 py-2.5 text-left hover:bg-hover disabled:opacity-60 ${
        on ? "border-accent bg-accent-soft" : "border-line"
      }`}
    >
      <span className="block text-[13px] font-medium">{said}</span>
      {why && <span className="block text-[11.5px] text-faint">{why}</span>}
    </button>
  );
}

const NAME_COMING_TRIES = 10;
const NAME_COMING_EVERY = 3000;

// A round that never reached the place leaves its mirror short, so it settles nothing about what the place holds.
const reached = (how?: Settled): boolean =>
  !!how &&
  how.carried !== "busy" &&
  how.deferred?.reason !== "offline" &&
  how.deferred?.reason !== "troubled";

const failedSaid = (how?: Settled): string | null => {
  const waiting = how?.deferred;
  if (waiting?.reason === "offline")
    return (lasts(waiting) && causeSaid(waiting.cause)) || t("deferredOffline");
  if (waiting?.reason === "troubled") return t("deferredTroubled");
  return null;
};

// A language taken draws the whole window anew, so the next step is found here and not in the step lost with it.
let spokenTo: string | undefined;

export default function Welcome({ onDone }: Props) {
  const [step, setStep] = useState<Step>(() => (spokenTo ? "copies" : "tongue"));
  const [busy, setBusy] = useState(false);
  const [trouble, setTrouble] = useState<string>();
  const [tongue, setTongue] = useState<string | undefined>(() => spokenTo);
  const [alias, setAlias] = useState("");
  const [deciding, setDeciding] = useState(false);
  const [carrying, setCarrying] = useState(false);
  const [stuck, setStuck] = useState<{ said: string; by?: unknown }>();
  const [kin, setKin] = useState<Kin>();
  const [named, setNamed] = useState<string>();
  const [offered, setOffered] = useState(false);
  const [another, setAnother] = useState(false);
  const [toCloud, setToCloud] = useState(false);
  const went = useRef(false);
  const hid = useRef(false);
  const [hidden, setHidden] = useState(false);
  const joined = useRef(false);
  const held = useRef<boolean | null>(false);
  const sowOwed = useRef(false);

  useEffect(() => {
    spokenTo = undefined;
  }, []);

  useEffect(() => {
    syncState()
      .then((state) => setOffered(state.cloudOffered))
      .catch(() => undefined);
  }, []);

  const ahead = folderAhead(stuck?.by);
  const path = named ? STEPS.filter((one) => one !== "signing") : STEPS;
  const at = Math.min(path.indexOf(step), path.length - 1);

  const speak = (code: string) => {
    setBusy(true);
    setTrouble(undefined);
    keepLocale(code)
      .then(() => {
        const was = tongueNow();
        spokenTo = code;
        adopt(code);
        if (tongueNow() === was) spokenTo = undefined;
      })
      .then(() => {
        setTongue(code);
        setStep("copies");
      })
      .catch((e) => setTrouble(saidPlainly(e)))
      .finally(() => setBusy(false));
  };

  // Starter lists and the guide are only for a place that held nothing; one not known yet is sown once it is.
  const finish = useCallback(() => {
    if (went.current) return Promise.resolve();
    went.current = true;
    const settling = Promise.allSettled([wakeFor(true), keepClosing("hide")]);
    sowOwed.current = !joined.current && held.current === null;
    if (joined.current || held.current !== false) return settling.then(() => onDone(undefined));
    return settling
      .then(() => sowLists())
      .catch(() => undefined)
      .then(() =>
        guide()
          .then((paper) => paper.id as string | undefined)
          .catch(() => undefined),
      )
      .then(onDone);
  }, [onDone]);

  const next = useCallback(
    (name?: string) => {
      setCarrying(false);
      setStep((name ?? named) ? "agents" : "signing");
      return Promise.resolve();
    },
    [named],
  );

  // A machine that held only what it starts with took the place's history, so nothing is sown on top of it.
  const round = (left = TRIES): Promise<Settled | undefined> =>
    syncNow("person").then((how) => {
      if (how?.adopted) joined.current = true;
      return how?.carried === "busy" && left > 0
        ? new Promise<void>((soon) => setTimeout(soon, BREATH)).then(() => round(left - 1))
        : how;
    });

  // Read once the round brought the place home, so asking for it never pulls the whole place first.
  const signedThere = (tries = 0): Promise<string | undefined> =>
    joining()
      .then((how) =>
        how.coming && tries < NAME_COMING_TRIES
          ? new Promise<void>((done) => window.setTimeout(done, NAME_COMING_EVERY)).then(() =>
              signedThere(tries + 1),
            )
          : (how.alias ?? undefined),
      )
      .catch(() => undefined);

  // A look that failed before the round is taken again from what the round mirrored here.
  const decided = (how?: Settled): Promise<void> => {
    if (held.current !== null || !reached(how)) return Promise.resolve();
    return joining()
      .then((there) => there.holds)
      .catch(() => true)
      .then((holds) => {
        held.current = holds;
        if (holds) joined.current = true;
      });
  };

  // The person already went in: what is left is told on the bottom line, never by pulling them back here.
  const afterHiding = (how?: Settled) => {
    if (how?.carried === "busy") return toldAside(t("syncBusy"));
    const failed = failedSaid(how);
    if (failed) return toldAside(failed);
    if (sowOwed.current && held.current === false && !joined.current) {
      sowOwed.current = false;
      void sowLists().catch(() => undefined);
    }
  };

  const carryOn = (name?: string) => {
    setBusy(true);
    setTrouble(undefined);
    setStuck(undefined);
    setCarrying(true);
    return round()
      .then(async (how) => {
        await decided(how);
        if (went.current || hid.current) return afterHiding(how);
        if (how?.carried === "busy") {
          setCarrying(false);
          setStuck({ said: t("syncBusy") });
          return;
        }
        // A blip lets the person in while later rounds keep trying; only what lasts stops them here.
        const lasting = how?.deferred && lasts(how.deferred) ? failedSaid(how) : null;
        if (lasting) {
          setCarrying(false);
          setStuck({ said: lasting });
          return;
        }
        const signed = name ?? (joined.current ? await signedThere() : undefined);
        if (went.current || hid.current) return;
        if (signed) setNamed(signed);
        return next(signed);
      })
      .catch((e) => {
        if (went.current || hid.current) return;
        setCarrying(false);
        if (!stillApart(e)) return setStuck({ said: saidPlainly(e), by: e });
        void syncKin()
          .catch(() => "unsure" as const)
          .then(setKin);
      })
      .finally(() => setBusy(false));
  };

  // A machine that never wrote anything takes the place's Tisty without asking, and is told so while it comes.
  const settle = (): Promise<void> =>
    placePeek()
      .then((peeked) => {
        held.current = peeked.holds;
        if (peeked.fresh && peeked.holds) joined.current = true;
      })
      .catch(() => {
        held.current = null;
      })
      .then(() => {
        setBusy(false);
        return carryOn();
      });

  const chose = (at?: string) => {
    setToCloud(at === "cloud");
    setTrouble(undefined);
    setStuck(undefined);
    if (!at) {
      setStep("signing");
      return;
    }
    setBusy(true);
    void settle();
  };

  const stayHere = () => {
    setBusy(true);
    chooseSync()
      .then(() => {
        joined.current = false;
        held.current = false;
        setNamed(undefined);
        chose();
      })
      .catch((e) => setTrouble(saidPlainly(e)))
      .finally(() => setBusy(false));
  };

  const closed = (door: Door | "else" | null) => {
    setKin(undefined);
    if (door === null) return setStuck({ said: t("wouldReset") });
    joined.current = door === "merge" || door === "theirs";
    setCarrying(true);
    walkThrough(door)
      .then((gone) => {
        if (!gone) return setStuck({ said: t("wouldReset") });
        if (door === "else") return settle();
        return round().then(() => next());
      })
      .catch((e) => {
        if (went.current || hid.current) return;
        setStuck({ said: saidPlainly(e), by: e });
      })
      .finally(() => {
        if (!went.current && !hid.current) setCarrying(false);
      });
  };

  const hide = () => {
    hid.current = true;
    setHidden(true);
    setCarrying(false);
    setStep("agents");
  };

  const signAs = () => {
    const said = alias.trim();
    setBusy(true);
    setTrouble(undefined);
    (said ? sign(said) : Promise.resolve(null))
      .then(() => setStep("agents"))
      .catch((e) => setTrouble(saidPlainly(e)))
      .finally(() => setBusy(false));
  };

  if (kin) {
    return (
      <Apart
        kin={kin}
        cloud={toCloud ? t("cloudChosen") : undefined}
        onPick={(door) => closed(door)}
        onElse={() => closed("else")}
        onClose={() => closed(null)}
      />
    );
  }

  if (step === "agents") {
    return (
      <WelcomeAgents
        at={at}
        steps={path}
        onBack={named || hidden ? undefined : () => setStep("signing")}
        onDone={() => void finish()}
      />
    );
  }

  return (
    <Modal
      title={
        step === "tongue"
          ? t("welcomeTongue")
          : step === "signing"
            ? t("welcomeSigning")
            : t("welcomeCopies")
      }
      wide={step === "copies"}
    >
      <Dots at={at} steps={path} />

      <p className="mt-3 text-[12.5px] leading-relaxed text-soft">
        {step === "tongue"
          ? t("welcomeTongueWhy")
          : step === "signing"
            ? t("welcomeSigningWhy")
            : t("keepersWhy")}
      </p>

      <div className="mt-5 flex flex-col gap-2">
        {step === "signing" ? (
          <>
            <p className="text-[12.5px] leading-relaxed text-soft">{t("welcomeSigningHow")}</p>
            <div className="flex gap-2">
              <input
                type="text"
                aria-label={t("alias")}
                value={alias}
                disabled={busy}
                maxLength={ALIAS_AT_MOST}
                placeholder={t("aliasLike")}
                onChange={(e) => setAlias(e.target.value)}
                onKeyDown={(e) => e.key === "Enter" && signAs()}
                className="min-w-0 flex-1 rounded-[10px] border border-line bg-bg px-3 py-2 text-[13px] disabled:opacity-60"
              />
              <button
                type="button"
                disabled={busy}
                onClick={signAs}
                className="cursor-pointer rounded-[10px] bg-accent px-3.5 py-2 text-[13px] text-bg disabled:opacity-60"
              >
                {t("welcomeSigned")}
              </button>
            </div>
            <p className="text-[11.5px] leading-relaxed text-faint">{t("welcomeSigningNote")}</p>
          </>
        ) : step === "tongue" ? (
          spokenTongues().map((one) => (
            <Choice
              key={one.code}
              testid={`welcome-tongue-${one.code}`}
              said={one.name}
              busy={busy}
              on={tongue === one.code}
              onPick={() => speak(one.code)}
            />
          ))
        ) : stuck && ahead ? (
          <Older
            name={ahead.name}
            busy={busy}
            onStay={stayHere}
            onOther={() => {
              setAnother(true);
              joined.current = false;
              setNamed(undefined);
              setStuck(undefined);
            }}
            onError={(e) => setTrouble(saidPlainly(e))}
          />
        ) : stuck ? (
          <div className="flex flex-col gap-3">
            <div
              role="alert"
              className="rounded-[10px] border border-hue-amber/40 px-3 py-2 text-[11.5px] leading-relaxed text-soft"
            >
              <span className="block text-[12.5px] font-semibold text-ink">
                {t("welcomeCarryStuck")}
              </span>
              {stuck.said}
            </div>
            <button
              type="button"
              onClick={() => next()}
              className="ml-auto rounded-[10px] bg-accent px-4 py-2 text-[13px] font-medium text-white hover:opacity-90"
            >
              {t("welcomeAnyway")}
            </button>
          </div>
        ) : carrying ? (
          <Bringing from={toCloud ? t("cloudChosen") : t("syncTheFolder")} onHide={hide} />
        ) : (
          <Choosing
            busy={busy}
            offered={offered}
            start={another ? "folder" : "pick"}
            told
            onTrouble={setTrouble}
            onDeciding={setDeciding}
            onDone={chose}
          />
        )}
      </div>

      {trouble && (
        <p role="alert" className="mt-3 text-[11.5px] text-urgent">
          {trouble}
        </p>
      )}

      {step === "copies" && (
        <p className="mt-4 text-[11.5px] leading-relaxed text-faint">{t("welcomeRedundancy")}</p>
      )}

      <div className="mt-4 flex items-center gap-4 text-[11.5px]">
        {step === "copies" && !deciding && !carrying && (
          <button
            type="button"
            disabled={busy}
            onClick={() => setStep("tongue")}
            className="text-faint hover:text-ink disabled:opacity-60"
          >
            {t("welcomeBack")}
          </button>
        )}
        {step === "signing" && (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={() => setStep("copies")}
              className="text-faint hover:text-ink disabled:opacity-60"
            >
              {t("welcomeBack")}
            </button>
            <button
              type="button"
              disabled={busy}
              data-testid="welcome-not-now"
              onClick={() => setStep("agents")}
              className="ml-auto text-faint hover:text-ink disabled:opacity-60"
            >
              {t("welcomeNotNow")}
            </button>
          </>
        )}
        {step === "tongue" && (
          <button
            type="button"
            disabled={busy}
            onClick={() => setStep("copies")}
            className="ml-auto text-faint hover:text-ink disabled:opacity-60"
          >
            {t("welcomeNext")}
          </button>
        )}
      </div>
    </Modal>
  );
}
