import { useCallback, useEffect, useRef, useState } from "react";
import {
  type Admitted,
  admittingAsk,
  admittingCancel,
  admittingGrant,
  admittingInvite,
  admittingInvited,
  admittingLook,
  admittingOffer,
  admittingRefuse,
  admittingShown,
  admittingTrust,
  admittingUninvite,
  type Invitation,
  type Invited,
  type Newcomer,
} from "../admitting";
import { PHONE_JOINING } from "../featureFlags";
import { fill, t } from "../locales";
import { doorShut, saidPlainly } from "../refusal";
import Modal from "./Modal";
import { mild, strong } from "./Rows";

// Brisk while the person stands by both computers, then sparing, since every look is charged to the cloud's day.
const LOOKED_FIRST = 3000;
const LOOKED_LATER = 15000;
const BRISK_FOR = 60000;
const DIGITS = 20;

const grouped = (said: string): string =>
  said
    .replace(/\D/g, "")
    .slice(0, DIGITS)
    .replace(/(\d{5})(?=\d)/g, "$1 ");
const GONE = ["admitGone", "admitTaken"];

function Code({ code }: { code: string }) {
  return (
    <p className="mt-3 rounded-[10px] border border-hair bg-panel px-3.5 py-3 text-center font-mono text-[21px] tracking-[0.06em] tabular-nums">
      {code}
    </p>
  );
}

function Trouble({ text }: { text: string | null }) {
  if (!text) return null;
  return (
    <p role="alert" className="mt-2 text-[12.5px] text-urgent">
      {text}
    </p>
  );
}

export function LetMeIn({
  onClose,
  onIn,
  onReconnect,
}: {
  onClose: () => void;
  onIn: () => void;
  onReconnect: () => void;
}) {
  const [now, setNow] = useState<Admitted | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [mismatch, setMismatch] = useState(false);
  const [shut, setShut] = useState(false);

  useEffect(() => {
    let live = true;
    // Asking on at a door shut for good would only promise a wait that never ends.
    let closed = false;
    const failed = (e: unknown) => {
      if (!live) return;
      setTrouble(saidPlainly(e));
      closed = doorShut(e);
      setShut(closed);
    };
    let next: ReturnType<typeof setTimeout> | undefined;
    const began = Date.now();
    const look = () =>
      admittingShown()
        .then((said) => live && setNow(said))
        .catch(failed)
        .finally(() => {
          if (!live || closed) return;
          next = setTimeout(look, Date.now() - began < BRISK_FOR ? LOOKED_FIRST : LOOKED_LATER);
        });
    admittingAsk()
      .catch(failed)
      .finally(() => live && !closed && look());
    return () => {
      live = false;
      clearTimeout(next);
    };
  }, []);

  // Told once: the card around it looks again on being told, and would tell it again.
  const told = useRef(false);
  useEffect(() => {
    if (now?.step !== "done" || told.current) return;
    told.current = true;
    onIn();
  }, [now?.step, onIn]);

  const close = () => {
    if (now?.step !== "done") void admittingCancel().catch(() => undefined);
    onClose();
  };

  const body = () => {
    if (shut) return null;
    if (mismatch) return <p className="text-[12.5px] leading-relaxed">{t("admitMismatch")}</p>;
    switch (now?.step) {
      case "compare":
        return (
          <>
            <p className="text-[12.5px] leading-relaxed text-soft">
              {fill("admitCompare", now.by ?? "")}
            </p>
            {now.code && <Code code={now.code} />}
            <div className="mt-4 flex flex-wrap justify-end gap-2">
              <button type="button" className={mild} onClick={() => setMismatch(true)}>
                {t("admitRejected")}
              </button>
              <button
                type="button"
                className={strong}
                disabled={!now.code}
                onClick={() =>
                  now.code && admittingTrust(now.code).catch((e) => setTrouble(saidPlainly(e)))
                }
              >
                {t("admitAccepted")}
              </button>
            </div>
          </>
        );
      case "trusted":
        return (
          <p role="status" className="text-[12.5px] text-soft motion-safe:animate-pulse">
            {fill("admitTrusted", now.by ?? "")}
          </p>
        );
      case "done":
        return <p className="text-[12.5px] text-soft">{t("admitIn")}</p>;
      default:
        return <p className="text-[12.5px] leading-relaxed text-soft">{t("admitWaiting")}</p>;
    }
  };

  return (
    <Modal title={t("admitAsk")} wide onClose={close}>
      {body()}
      <Trouble text={trouble} />
      <div className="mt-4 flex flex-wrap justify-end gap-2">
        {shut && (
          <button type="button" className={strong} onClick={onReconnect}>
            {t("stateReconnectDo")}
          </button>
        )}
        <button type="button" className={mild} onClick={close}>
          {t(now?.step === "done" ? "close" : "cancel")}
        </button>
      </div>
    </Modal>
  );
}

const INVITE_LOOKED_LATER = 10_000;
const TICK = 1000;

const left = (until: number, now: number): string => {
  const seconds = Math.max(0, Math.round(until - now / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;
};

function Phone() {
  const [invitation, setInvitation] = useState<Invitation | null>(null);
  const [invited, setInvited] = useState<Invited["step"]>("showing");
  const [joined, setJoined] = useState<string | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [now, setNow] = useState(Date.now());
  const [round, setRound] = useState(0);

  useEffect(() => () => void admittingUninvite().catch(() => undefined), []);

  useEffect(() => {
    let live = true;
    let next: ReturnType<typeof setTimeout> | undefined;
    setInvitation(null);
    setInvited("showing");
    setTrouble(null);
    const began = Date.now();
    const look = () =>
      admittingInvited()
        .then((said) => {
          if (!live) return false;
          setInvited(said.step);
          if (said.step === "joined") setJoined(said.name);
          return said.step === "showing";
        })
        .catch((e) => {
          if (live) setTrouble(saidPlainly(e));
          return true;
        })
        .then((again) => {
          if (!live || !again) return;
          next = setTimeout(
            look,
            Date.now() - began < BRISK_FOR ? LOOKED_FIRST : INVITE_LOOKED_LATER,
          );
        });
    admittingInvite()
      .then((made) => {
        if (!live) {
          void admittingUninvite().catch(() => undefined);
          return;
        }
        setInvitation(made);
        next = setTimeout(look, LOOKED_FIRST);
      })
      .catch((e) => live && setTrouble(saidPlainly(e)));
    return () => {
      live = false;
      clearTimeout(next);
    };
  }, [round]);

  const showing = invitation !== null && invited === "showing" && now / 1000 < invitation.until;
  useEffect(() => {
    if (!showing) return;
    const ticking = setInterval(() => setNow(Date.now()), TICK);
    return () => clearInterval(ticking);
  }, [showing]);

  const body = () => {
    if (invited === "joined")
      return (
        <p role="status" className="mt-1 text-[12.5px] text-soft">
          {fill("admitPhoneJoined", joined ?? "")}
        </p>
      );
    if (invitation && !showing)
      return (
        <>
          <p className="mt-1 text-[12.5px] text-soft">{t("admitPhoneExpired")}</p>
          <div className="mt-2 flex justify-end">
            <button
              type="button"
              className={mild}
              onClick={() => {
                setNow(Date.now());
                setRound((was) => was + 1);
              }}
            >
              {t("admitPhoneAgain")}
            </button>
          </div>
        </>
      );
    if (!invitation) return null;
    return (
      <>
        <p className="mt-1 text-[12.5px] leading-relaxed text-soft">
          {fill("admitPhoneWhat", left(invitation.until, now))}
        </p>
        <img
          src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(invitation.qr)}`}
          alt={t("admitPhoneQr")}
          className="mx-auto mt-3 block size-56 rounded-[10px] bg-white"
        />
        <p className="mt-2 text-[11.5px] leading-relaxed text-faint">{t("admitPhoneSecret")}</p>
      </>
    );
  };

  return (
    <section className="mb-4 border-b border-hair pb-4">
      <p className="text-[12.5px] font-semibold">{t("admitPhone")}</p>
      {body()}
      <Trouble text={trouble} />
    </section>
  );
}

type Letting = { one: Newcomer; step: "typing" | "granted" | "refused" };

const LOOKED_EVERY = 15_000;

export function LetThemIn({ onClose }: { onClose: () => void }) {
  const [newcomers, setNewcomers] = useState<Newcomer[] | null>(null);
  const [letting, setLetting] = useState<Letting | null>(null);
  const [typed, setTyped] = useState("");
  const [granting, setGranting] = useState(false);
  const [trouble, setTrouble] = useState<string | null>(null);

  const look = useCallback(() => {
    setTrouble(null);
    setNewcomers(null);
    admittingLook()
      .then(setNewcomers)
      .catch((e) => setTrouble(saidPlainly(e)));
  }, []);
  useEffect(look, [look]);
  useEffect(() => {
    if (letting) return;
    const again = setInterval(() => {
      admittingLook()
        .then(setNewcomers)
        .catch(() => undefined);
    }, LOOKED_EVERY);
    return () => clearInterval(again);
  }, [letting]);

  // An ask gone or taken by another is shown as it now stands, rather than left on a form that can no longer work.
  const failed = (e: unknown) => {
    setTrouble(saidPlainly(e));
    const code = (e as { code?: string } | undefined)?.code;
    if (code && GONE.includes(code)) {
      setLetting(null);
      admittingLook()
        .then(setNewcomers)
        .catch(() => undefined);
    }
  };

  const take = (one: Newcomer) => {
    setTrouble(null);
    setTyped("");
    admittingOffer(one.device)
      .then(() => setLetting({ one, step: "typing" }))
      .catch(failed);
  };

  const count = typed.replace(/\D/g, "").length;

  const body = () => {
    if (letting?.step === "granted")
      return <p className="text-[12.5px] text-soft">{fill("admitGranted", letting.one.name)}</p>;
    if (letting?.step === "refused")
      return <p className="text-[12.5px] leading-relaxed">{t("admitRefused")}</p>;
    if (letting)
      return (
        <>
          <p className="text-[12.5px] leading-relaxed text-soft">
            {fill("admitTypeWhat", letting.one.name)}
          </p>
          <input
            aria-label={t("admitTypeLabel")}
            value={typed}
            inputMode="numeric"
            autoComplete="off"
            spellCheck={false}
            onChange={(event) => {
              const now = event.target.value;
              const digits = now.replace(/\D/g, "");
              const spaceGone = now.length < typed.length && digits === typed.replace(/\D/g, "");
              setTyped(grouped(spaceGone ? digits.slice(0, -1) : digits));
            }}
            className="mt-3 w-full rounded-[10px] border border-line bg-bg px-3 py-2 text-center font-mono text-[21px] tracking-[0.06em] tabular-nums"
          />
          <p className="mt-1 text-right text-[11.5px] text-faint tabular-nums">
            {fill("admitTypedCount", String(count), String(DIGITS))}
          </p>
          <div className="mt-4 flex flex-wrap justify-end gap-2">
            <button
              type="button"
              className={mild}
              onClick={() =>
                admittingRefuse(letting.one.device)
                  .then(() => setLetting({ ...letting, step: "refused" }))
                  .catch(failed)
              }
            >
              {t("admitNoComputer")}
            </button>
            <button
              type="button"
              className={strong}
              disabled={granting || count !== DIGITS}
              onClick={() => {
                setGranting(true);
                admittingGrant(letting.one.device, typed)
                  .then(() => setLetting({ ...letting, step: "granted" }))
                  .catch(failed)
                  .finally(() => setGranting(false));
              }}
            >
              {t("admitTypeGo")}
            </button>
          </div>
        </>
      );
    if (newcomers === null)
      return (
        <p role="status" className="text-[12.5px] text-faint motion-safe:animate-pulse">
          {t("admitLooking")}
        </p>
      );
    if (newcomers.length === 0)
      return (
        <>
          <p className="text-[12.5px] leading-relaxed text-soft">{t("admitNobody")}</p>
          <p role="status" className="mt-2 text-[11.5px] text-faint motion-safe:animate-pulse">
            {t("admitStillLooking")}
          </p>
          <div className="mt-3 flex justify-end">
            <button type="button" className={mild} onClick={look}>
              {t("admitLookAgain")}
            </button>
          </div>
        </>
      );
    return (
      <ul className="flex flex-col gap-2 text-[12.5px]">
        {newcomers.map((one) => (
          <li key={one.device} className="flex items-center gap-2">
            <span className="min-w-0 flex-1 truncate font-semibold">{one.name}</span>
            {one.taken ? (
              <span className="text-faint">{t("admitTaken")}</span>
            ) : (
              <button type="button" className={strong} onClick={() => take(one)}>
                {t("admitTake")}
              </button>
            )}
          </li>
        ))}
      </ul>
    );
  };

  return (
    <Modal title={t("admitLetIn")} wide onClose={onClose}>
      {!letting && PHONE_JOINING && <Phone />}
      {!letting && PHONE_JOINING && (
        <p className="mb-2 text-[12.5px] font-semibold">{t("admitOtherComputer")}</p>
      )}
      {body()}
      <Trouble text={trouble} />
      <div className="mt-4 flex justify-end">
        <button type="button" className={mild} onClick={onClose}>
          {t("close")}
        </button>
      </div>
    </Modal>
  );
}
