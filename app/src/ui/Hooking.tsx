import type { Wired } from "../api/mcp";
import { stamped } from "../format";
import { broughtSaid } from "../hookBringers";
import { fill, t, type Word } from "../locales";
import { useMinute } from "../today";
import { hooksRunning, joinedHere, missesNewest, shadowSaid, waitsApproval } from "../wiredHooks";
import { Knob } from "./Rows";
import WiredPart, { AMBER, PLAIN } from "./WiredPart";

export type OnHook = (one: Wired, on: boolean) => void;

const strayOf = (one: Wired) => one.hooks?.stray ?? [];

const button =
  "shrink-0 self-start rounded-md border px-2.5 py-0.5 text-[12.5px] disabled:text-faint hover:border-accent hover:text-accent";

export function ranSaid(one: Wired, now = new Date()): string | undefined {
  if (one.place || !hooksRunning(one)) return undefined;
  const ran = one.hooks?.ran;
  return ran ? fill("wiredRan", stamped(ran, now)) : t("wiredNeverRan");
}

function Said({ children, asks }: Readonly<{ children: string; asks?: boolean }>) {
  return (
    <p
      className={`mt-1 text-[12.5px] [overflow-wrap:anywhere] ${asks ? "text-hue-amber" : "text-soft"}`}
    >
      {children}
    </p>
  );
}

export function HooksNotes({
  one,
  held,
  onHook,
  onFix,
  onNewest,
}: Readonly<{
  one: Wired;
  held: boolean;
  onHook: OnHook;
  onFix?: (one: Wired) => void;
  onNewest?: () => void;
}>) {
  const hooks = one.hooks;
  if (!hooks) return null;
  const broken = strayOf(one);
  const joined = joinedHere(one);
  const out = (label: Word) => (
    <button
      type="button"
      disabled={held}
      onClick={() => onHook(one, false)}
      className={`${button} mt-1.5 border-line text-soft`}
    >
      {t(label)}
    </button>
  );
  return (
    <>
      {broken.map((it) => (
        <Said key={it.said} asks>
          {fill(it.gone ? "hooksPointGone" : "hooksPoint", it.said)}
        </Said>
      ))}
      {broken.length > 0 && onFix && (
        <button
          type="button"
          disabled={held}
          aria-label={`${t("wiringFix")} · ${t("hooksLabel")}`}
          onClick={() => onFix(one)}
          className={`${button} mt-1.5 border-accent text-accent`}
        >
          {t("wiringFix")}
        </button>
      )}
      {hooks.unread && <Said>{fill("wiringUnread", hooks.at)}</Said>}
      {hooks.plugged && hooks.on && (
        <>
          <p className="mt-1 text-[12.5px] leading-relaxed text-urgent">
            {t(broughtSaid(one.id, "twice") ?? "hooksTwice")}
          </p>
          {out("wiredHooksOut")}
        </>
      )}
      {!one.wired &&
        !one.apart &&
        !one.astray &&
        hooks.on &&
        !hooks.plugged &&
        broken.length === 0 && (
          <>
            <Said asks>{fill("wiredLeftHooks", hooks.at)}</Said>
            {out("wiredHooksOut")}
          </>
        )}
      {!joined && hooks.apart && (
        <Said>{hooks.shadow ? shadowSaid(hooks.shadow) : t("hooksOwnWayWhy")}</Said>
      )}
      {waitsApproval(one) && <Said asks>{t("hooksCodexTrust")}</Said>}
      {missesNewest(one) && (
        <>
          <Said asks>{t("hooksMissOne")}</Said>
          {onNewest && (
            <button
              type="button"
              disabled={held}
              onClick={onNewest}
              className={`${button} mt-1.5 border-accent text-accent`}
            >
              {t("wiredUpdate")}
            </button>
          )}
        </>
      )}
    </>
  );
}

interface HooksState {
  said: string;
  pill?: string;
  dress?: string;
  knob?: boolean;
}

function stateOf(one: Wired): HooksState {
  const hooks = one.hooks;
  if (!hooks) return { said: "" };
  const broken = strayOf(one);
  if (hooks.unread) return { said: fill("wiringUnread", hooks.at), pill: t("hooksUnread") };
  if (broken.length > 0) {
    const lost = broken.some((it) => it.gone);
    return {
      said: fill(lost ? "hooksPointGone" : "hooksPoint", broken[0].said),
      pill: t(lost ? "hooksLost" : "hooksAstray"),
      dress: AMBER,
    };
  }
  if (hooks.plugged) {
    const said = broughtSaid(one.id, "detail");
    const pill = broughtSaid(one.id, "pill");
    return { said: said ? t(said) : "", pill: pill ? t(pill) : undefined };
  }
  if (hooks.apart)
    return {
      said: hooks.shadow ? shadowSaid(hooks.shadow) : t("hooksOwnWayWhy"),
      pill: t("hooksOwnWay"),
    };
  return {
    said: fill(hooks.on ? "wiredHooksMine" : "wiredHooksNone", hooks.at),
    knob: true,
  };
}

export function HooksPart({
  one,
  paused,
  held,
  onHook,
}: Readonly<{ one: Wired; paused: boolean; held: boolean; onHook: OnHook }>) {
  const minute = useMinute();
  if (!one.hooks) return null;
  const on = one.hooks.on;
  const state = stateOf(one);
  const ran = ranSaid(one, minute);
  return (
    <WiredPart
      glyph="bolt"
      title={t("wiredHooksTitle")}
      said={state.said}
      pill={state.pill}
      dress={state.dress ?? PLAIN}
      act={
        state.knob && (
          <Knob
            on={on}
            label={fill("wiredHooksKnob", one.name)}
            disabled={held}
            onPress={() => onHook(one, !on)}
          />
        )
      }
    >
      {ran && <span className="mt-px block text-[11.5px] text-soft">{ran}</span>}
      {paused && hooksRunning(one) && (
        <span className="mt-px block text-[11.5px] text-soft">{t("wiredHooksPausedAll")}</span>
      )}
    </WiredPart>
  );
}
