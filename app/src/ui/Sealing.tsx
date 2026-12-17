import { listen } from "@tauri-apps/api/event";
import { type ReactNode, useCallback, useEffect, useState } from "react";
import { accessGone, notOffered } from "../cloudState";
import { carding, unstuck } from "../coming";
import {
  type ReadSoFar,
  type SealRoom,
  type SealShown,
  type SealTold,
  sealingBegin,
  sealingCancel,
  sealingResume,
  sealingRoom,
  sealingShown,
  sealingWipe,
} from "../core";
import { numbered, weigh } from "../format";
import { identityBegin, identityPhrase, identityShown } from "../identity";
import { cloudNamed, fill, t } from "../locales";
import { plainly, saidPlainly } from "../refusal";
import { sure } from "../sure";
import { causeSaid, waitSaid } from "../syncSaid";
import { lookAgain, useSyncSeen } from "../syncSeen";
import { useMinute } from "../today";
import { LetMeIn, LetThemIn } from "./Admitting";
import BackSteps from "./BackSteps";
import Card, { type Run, type Word } from "./Card";
import { useCareful } from "./Careful";
import { DANGERS, type Danger } from "./dangers";
import Entering from "./Entering";
import Modal from "./Modal";
import Phrasing from "./Phrasing";
import { Note, NoteButton } from "./RowNotes";
import { mild, risky, strong } from "./Rows";
import { useReconnect } from "./useReconnect";
import { held as isHeld, type Working } from "./working";
import { ZoneButtons } from "./Zone";

interface Props {
  round?: string | null;
  phrased?: number;
  onPhrased?: () => void;
  busy: Working;
  run: Run;
  tell: (word?: Word) => void;
  fail: (word?: Word) => void;
  onChanged: () => void;
  onSync?: () => void;
  onLocked?: (locked: boolean) => void;
  carry?: () => void;
  clear?: (card: "sealing") => void;
}

type Phrase = { words: string[]; fingerprint: string };

const card = "sealing" as const;

export default function Sealing({
  round,
  phrased,
  onPhrased,
  busy,
  run,
  tell,
  fail,
  onChanged,
  onSync,
  onLocked,
  carry,
  clear,
}: Props) {
  const held = isHeld(busy, card);
  const { state, status } = useSyncSeen();
  const [lostSaid, setLostSaid] = useState(false);
  const careful = useCareful();
  const [shown, setShown] = useState<SealShown | null>(null);
  const [asking, setAsking] = useState(false);
  const [starting, setStarting] = useState(false);
  const [wiping, setWiping] = useState(false);
  const [phrase, setPhrase] = useState<Phrase | null>(null);
  const [letting, setLetting] = useState<"me" | "them" | "phrase" | null>(null);
  const failed = useCallback((e: unknown) => fail({ card, text: saidPlainly(e) }), [fail]);

  const [unread, setUnread] = useState(false);
  const look = useCallback(() => {
    setUnread(false);
    sealingShown()
      .then(setShown)
      .catch((e) => {
        setUnread(true);
        fail({
          card,
          text: saidPlainly(e),
          again: () => {
            clear?.(card);
            look();
          },
        });
      });
  }, [fail, clear]);
  // A round that ends, even one refused, may have moved what this card waits on.
  useEffect(look, [look, round, phrased, held]);
  useEffect(() => {
    if (!held) void lookAgain();
  }, [held]);
  const locked = shown?.state === "locked";
  useEffect(() => onLocked?.(locked), [locked, onLocked]);
  const carded = locked ? (status?.last?.code ?? null) : null;
  useEffect(() => {
    carding(carded);
    return () => carding(null);
  }, [carded]);
  const bringing = Boolean(shown?.reading);
  useEffect(() => {
    if (!locked && !bringing) return;
    const again = setInterval(look, bringing ? 5_000 : 15_000);
    return () => clearInterval(again);
  }, [locked, bringing, look]);
  useEffect(() => {
    if (!shown?.wiping || wiping) return;
    const again = setInterval(look, 5_000);
    return () => clearInterval(again);
  }, [shown?.wiping, wiping, look]);
  useEffect(() => {
    const off = listen<SealTold | null>("sealing", (told) => {
      setShown((was) => (was ? { ...was, turning: told.payload } : was));
      if (!told.payload || told.payload.step === "done") {
        look();
        onChanged();
      }
    });
    return () => {
      void off.then((stop) => stop());
    };
  }, [look, onChanged]);

  const phraseFor = (made: Promise<string>) => {
    void made
      .then((said) =>
        identityShown().then((who) =>
          setPhrase({ words: said.split(" "), fingerprint: who.fingerprint ?? "" }),
        ),
      )
      .catch(failed);
  };

  const phrasedHere = () => {
    setPhrase(null);
    look();
    onPhrased?.();
  };

  const begin = (on: boolean) => {
    setAsking(false);
    run(
      card,
      () => {
        setStarting(true);
        return sealingBegin(on)
          .then(() => sealingShown())
          .catch((e) => {
            look();
            throw e;
          })
          .finally(() => setStarting(false));
      },
      setShown,
    );
  };

  const keyed = () => {
    unstuck();
    look();
    onChanged();
    carry?.();
  };

  const { reconnect, form, waiting } = useReconnect({
    card,
    status,
    provider: status?.provider ?? shown?.cloud ?? "google",
    held,
    run,
    fail,
    carry: () => carry?.(),
    onSigned: () => {
      setLostSaid(false);
      void lookAgain();
    },
  });
  const signInAgain = () => {
    setLetting(null);
    setLostSaid(true);
    reconnect();
  };
  const gone = (lostSaid && status?.last?.code !== "ok") || accessGone(status, state?.clouds);
  const barred = !gone && notOffered(status, state?.clouds);

  if (!shown)
    return (
      <Card row="sealing" which={card}>
        {!unread && (
          <p role="status" className="text-[12.5px] text-faint motion-safe:animate-pulse">
            {t("checkingNow")}
          </p>
        )}
      </Card>
    );
  const provider = cloudNamed(shown.cloud);

  const sealedNow = shown.state === "sealed" && !starting;
  const wipingNow = wiping || Boolean(shown.wiping);
  return (
    <>
      {careful.shown}
      <Card row="sealing" which={card}>
        {asking && (
          <Before
            shown={shown}
            provider={provider}
            onCreate={() => phraseFor(identityBegin())}
            onConfirm={() => phraseFor(identityPhrase())}
            onClose={() => setAsking(false)}
            onGo={() => begin(true)}
          />
        )}
        {phrase && (
          <Phrasing
            words={phrase.words}
            fingerprint={phrase.fingerprint}
            onClose={phrasedHere}
            onConfirmed={phrasedHere}
          />
        )}
        {letting === "me" && (
          <LetMeIn onClose={() => setLetting(null)} onIn={keyed} onReconnect={signInAgain} />
        )}
        {letting === "them" && <LetThemIn onClose={() => setLetting(null)} />}
        {letting === "phrase" && (
          <Entering onClose={() => setLetting(null)} onIn={keyed} onReconnect={signInAgain} />
        )}
        {locked && (
          <Locked
            gone={gone}
            barred={barred}
            joined={shown.joined}
            held={held}
            onReconnect={reconnect}
            onPhrase={() => setLetting("phrase")}
            onAsk={() => setLetting("me")}
          >
            {form}
            {waiting}
          </Locked>
        )}
        {shown.state === "none" && (
          <Note kind="dep" act={onSync && <NoteButton label={t("goToSync")} onPress={onSync} />}>
            {t("sealNoCloud")}
          </Note>
        )}
        {starting && shown.state !== "turning" && (
          <p
            role="status"
            className="text-[12.5px] leading-relaxed text-soft motion-safe:animate-pulse"
          >
            {t("sealStarting")}
          </p>
        )}
        {shown.state === "plain" && !starting && (
          <>
            <p className="text-[12.5px] leading-relaxed text-soft">{fill("sealWhat", provider)}</p>
            <div className="mt-3 flex justify-end">
              <button
                type="button"
                className={strong}
                disabled={held}
                onClick={() => setAsking(true)}
              >
                {t("sealStart")}
              </button>
            </div>
          </>
        )}
        {shown.state === "turning" && shown.turning && (
          <Progress
            told={shown.turning}
            provider={provider}
            onAgain={() => sealingResume().catch(failed)}
            onCancel={() =>
              sure(t("sealCancelSure"))
                .then((yes) => (yes ? sealingCancel().then(look) : undefined))
                .catch(failed)
            }
          />
        )}
        {sealedNow && (
          <Sealed
            provider={provider}
            held={held}
            wiping={wipingNow}
            plainLeft={Boolean(shown.plainLeft)}
            reading={shown.reading ?? null}
            onLetIn={() => setLetting("them")}
          />
        )}
        {shown.state === "elsewhere" && (
          <>
            <p className="text-[12.5px] leading-relaxed text-soft">{t("sealElsewhere")}</p>
            {shown.orphan && (
              <>
                <p className="mt-1 text-[12.5px] text-urgent">{t("sealOrphan")}</p>
                <div className="mt-3 flex justify-end">
                  <button
                    type="button"
                    className={risky}
                    disabled={held}
                    onClick={() =>
                      sure(t("sealCancelSure"))
                        .then((yes) => (yes ? sealingCancel().then(look) : undefined))
                        .catch(failed)
                    }
                  >
                    {t("sealOrphanCancel")}
                  </button>
                </div>
              </>
            )}
          </>
        )}
      </Card>
      {sealedNow && (
        <SealedExits
          provider={provider}
          held={held}
          wiping={wipingNow}
          plainLeft={Boolean(shown.plainLeft)}
          setWiping={setWiping}
          run={run}
          tell={tell}
          look={look}
          begin={begin}
          ask={careful.ask}
        />
      )}
    </>
  );
}

function Locked({
  gone,
  barred,
  joined,
  held,
  onReconnect,
  onPhrase,
  onAsk,
  children,
}: Readonly<{
  gone: boolean;
  barred: boolean;
  joined: boolean;
  held: boolean;
  onReconnect: () => void;
  onPhrase: () => void;
  onAsk: () => void;
  children: ReactNode;
}>) {
  if (barred)
    return (
      <p className="text-[12.5px] leading-relaxed text-soft">
        {plainly({ code: "cloudNotOffered" })}
      </p>
    );
  return (
    <>
      <p className="text-[13px] font-semibold">{t(gone ? "stateReconnect" : "sealLocked")}</p>
      {gone && (
        <p className="mt-0.5 text-[12.5px] leading-relaxed text-soft">{t("stateReconnectWhy")}</p>
      )}
      <BackSteps
        gone={gone}
        locked
        joined={joined}
        held={held}
        onReconnect={onReconnect}
        onPhrase={onPhrase}
      />
      {children}
      {!gone && joined && (
        <p role="status" className="mt-2 text-[12.5px] text-faint motion-safe:animate-pulse">
          {t("sealAskingKey")}
        </p>
      )}
      {!gone && !joined && (
        <div className="mt-3 flex justify-end">
          <button type="button" className={mild} disabled={held} onClick={onAsk}>
            {t("admitAskButton")}
          </button>
        </div>
      )}
    </>
  );
}

function SealedExits({
  provider,
  held,
  wiping,
  plainLeft,
  setWiping,
  run,
  tell,
  look,
  begin,
  ask,
}: {
  provider: string;
  held: boolean;
  wiping: boolean;
  plainLeft: boolean;
  setWiping: (wiping: boolean) => void;
  run: Run;
  tell: (word?: Word) => void;
  look: () => void;
  begin: (on: boolean) => void;
  ask: (danger: Danger) => Promise<boolean>;
}) {
  const wipe = async () => {
    if (!(await ask(DANGERS.wipe(provider)))) return;
    run(
      "sealWipe",
      () => {
        setWiping(true);
        return sealingWipe().finally(() => {
          setWiping(false);
          look();
        });
      },
      (gone) => tell({ card, text: fill("sealWiped", String(gone)) }),
    );
  };
  const unseal = async () => {
    if (await ask(DANGERS.unseal(provider))) begin(false);
  };

  return (
    <ZoneButtons
      exits={[
        (plainLeft || wiping) && {
          row: "sealWipe",
          which: "sealWipe",
          why: t("sealWipeWhy"),
          label: t("sealWipe"),
          onPress: () => void wipe(),
          disabled: held || wiping,
        },
        {
          row: "sealOff",
          which: "sealOff",
          why: t("sealOffWhy"),
          label: t("sealOff"),
          onPress: () => void unseal(),
          disabled: held || wiping,
        },
      ]}
    />
  );
}

function Mark({ ok }: { ok: boolean }) {
  return (
    <span aria-hidden="true" className={`w-4 shrink-0 ${ok ? "text-hue-teal" : "text-urgent"}`}>
      {ok ? "✓" : "✕"}
    </span>
  );
}

function Before({
  shown,
  provider,
  onCreate,
  onConfirm,
  onClose,
  onGo,
}: {
  shown: SealShown;
  provider: string;
  onCreate: () => void;
  onConfirm: () => void;
  onClose: () => void;
  onGo: () => void;
}) {
  const [room, setRoom] = useState<SealRoom | "unread" | null>(null);
  useEffect(() => {
    sealingRoom()
      .then(setRoom)
      .catch(() => setRoom("unread"));
  }, []);
  const roomy =
    room !== null && room !== "unread" && (room.free === null || room.free >= room.needed);
  const phraseOk = shown.held && shown.confirmed;
  const ready = phraseOk && shown.behind.length === 0 && roomy;

  return (
    <Modal title={t("sealTitle")} wide onClose={onClose}>
      <p className="text-[12.5px] leading-relaxed text-soft">{fill("sealWhat", provider)}</p>
      <p className="mt-4 text-[11.5px] font-semibold text-faint uppercase">{t("sealBefore")}</p>
      <ul className="mt-2 flex flex-col gap-2 text-[12.5px]">
        <li className="flex gap-2">
          <Mark ok={phraseOk} />
          <span className="min-w-0 flex-1">
            {phraseOk
              ? t("sealPhraseOk")
              : shown.phraseElsewhere
                ? t("sealPhraseAway")
                : t(shown.held ? "sealPhraseUnconfirmed" : "sealPhraseMissing")}
          </span>
          {!phraseOk && !shown.phraseElsewhere && (
            <button type="button" className={mild} onClick={shown.held ? onConfirm : onCreate}>
              {t(shown.held ? "sealPhraseConfirm" : "sealPhraseCreate")}
            </button>
          )}
        </li>
        <li className="flex gap-2">
          {room === null ? (
            <span role="status" className="text-faint motion-safe:animate-pulse">
              {fill("sealRoomLooking", provider)}
            </span>
          ) : room === "unread" ? (
            <>
              <Mark ok={false} />
              <span className="min-w-0 flex-1">{fill("sealRoomUnread", provider)}</span>
            </>
          ) : (
            <>
              <Mark ok={roomy} />
              <span className="min-w-0 flex-1">
                <span className="block">
                  {fill(roomy ? "sealRoomOk" : "sealRoomShort", provider)}
                </span>
                <span className="block text-soft">
                  {room.free === null
                    ? fill("sealRoomUnknown", provider, weigh(room.needed))
                    : fill("sealRoomWhy", weigh(room.needed), weigh(room.free))}
                </span>
              </span>
            </>
          )}
        </li>
        {shown.behind.length === 0 ? (
          <li className="flex gap-2">
            <Mark ok />
            <span>{t("sealUpToDate")}</span>
          </li>
        ) : (
          shown.behind.map((name) => (
            <li key={name} className="flex gap-2">
              <Mark ok={false} />
              <span className="min-w-0 flex-1">
                <span className="block">{fill("sealBehindOne", name)}</span>
                <span className="block text-soft">{t("sealBehindWhy")}</span>
              </span>
            </li>
          ))
        )}
      </ul>
      <p className="mt-4 text-[11.5px] font-semibold text-faint uppercase">{t("sealKnow")}</p>
      <p className="mt-1 text-[12.5px] leading-relaxed text-soft">
        {fill("sealKnowWhat", provider)}
      </p>
      <div className="mt-4 flex flex-wrap justify-end gap-2">
        <button type="button" className={mild} onClick={onClose}>
          {t("sealNotNow")}
        </button>
        <button type="button" className={strong} disabled={!ready} onClick={onGo}>
          {t("sealGo")}
        </button>
      </div>
    </Modal>
  );
}

const STEPS = ["copying", "settling", "done"] as const;

const waitingSaid = (on: NonNullable<SealTold["waiting"]>, provider: string, now: Date): string => {
  if (on === "local") return t("sealWaitLocal");
  if (on === "busy") return t("deferredBusy");
  if (on === "budget") return waitSaid("deferredBudget", now);
  if (on === "paused") return t("deferredPaused");
  if (on === "cloud") return fill("sealWaitCloud", provider);
  if (on === "offline") return fill("sealWaitOffline", provider);
  return causeSaid(on, provider) ?? fill("sealWaitOffline", provider);
};

function Progress({
  told,
  provider,
  onCancel,
  onAgain,
}: {
  told: SealTold;
  provider: string;
  onCancel: () => void;
  onAgain: () => void;
}) {
  const minute = useMinute();
  const at = told.step === "claimed" ? 0 : told.step === "closed" ? 1 : STEPS.indexOf(told.step);
  const step = (index: number, label: string, detail?: string) => (
    <li className="flex gap-2">
      <span
        aria-hidden="true"
        className={`w-4 shrink-0 ${index < at ? "text-hue-teal" : "text-faint"} ${index === at && !told.stopped ? "motion-safe:animate-pulse" : ""}`}
      >
        {index < at ? "✓" : index === at ? "…" : "·"}
      </span>
      <span className="min-w-0 flex-1">
        <span className="block">{label}</span>
        {detail && <span className="block text-soft">{detail}</span>}
      </span>
    </li>
  );
  const going = !told.stopped && !told.waiting;
  return (
    <>
      <p className="text-[13px] font-semibold">{t(told.on ? "sealTurningOn" : "sealTurningOff")}</p>
      <p className="mt-0.5 text-[12.5px] leading-relaxed text-soft">{t("sealKeepWorking")}</p>
      <ul className="mt-3 flex flex-col gap-2 text-[12.5px]">
        {step(
          0,
          t("sealStepCopy"),
          told.step === "copying" && told.done + told.left > 0
            ? fill("sealStepCopied", String(told.done), String(told.left))
            : at === 0 && going
              ? t("sealStepCounting")
              : undefined,
        )}
        {step(
          1,
          t("sealStepClose"),
          told.step === "settling" && told.left > 0
            ? fill("sealStepSettlingLeft", String(told.left))
            : t(at === 1 && going ? "sealStepSettling" : "sealStepCloseWhy"),
        )}
        {step(2, t(told.on ? "sealStepSwitchOn" : "sealStepSwitchOff"))}
      </ul>
      {told.refused > 0 && (
        <p className="mt-2 text-[12.5px] text-soft">{fill("sealRefused", String(told.refused))}</p>
      )}
      {told.waiting && !told.stopped && (
        <p role="status" className="mt-2 text-[12.5px] text-soft">
          {waitingSaid(told.waiting, provider, minute)}
        </p>
      )}
      {told.stopped && (
        <p role="alert" className="mt-2 text-[12.5px] text-urgent">
          {told.why ? plainly({ code: told.why }) : t("sealStopped")}
        </p>
      )}
      <p className="mt-3 text-[11.5px] text-faint">{t("sealIntact")}</p>
      <div className="mt-3 flex flex-wrap justify-end gap-2">
        <button type="button" className={mild} onClick={onCancel}>
          {t("cancel")}
        </button>
        {told.stopped && (
          <button type="button" className={strong} onClick={onAgain}>
            {t("tryAgain")}
          </button>
        )}
      </div>
    </>
  );
}

function Sealed({
  provider,
  held,
  wiping,
  plainLeft,
  reading,
  onLetIn,
}: {
  provider: string;
  held: boolean;
  wiping: boolean;
  plainLeft: boolean;
  reading: ReadSoFar | null;
  onLetIn: () => void;
}) {
  return (
    <>
      <p className="text-[13px] font-semibold">{t("sealSealed")}</p>
      {plainLeft && (
        <p className="mt-0.5 text-[12.5px] leading-relaxed text-soft">
          {fill("sealOldCopy", provider)}
        </p>
      )}
      {reading && (
        <p role="status" className="mt-2 text-[12.5px] text-soft motion-safe:animate-pulse">
          {fill("sealBringing", numbered(reading.done), numbered(reading.whole))}
        </p>
      )}
      {wiping && (
        <p role="status" className="mt-2 text-[12.5px] text-soft motion-safe:animate-pulse">
          {fill("sealWiping", provider)}
        </p>
      )}
      <div className="mt-3 flex flex-wrap justify-end gap-2">
        <button type="button" className={mild} disabled={held || wiping} onClick={onLetIn}>
          {t("admitLetInButton")}
        </button>
      </div>
    </>
  );
}
