import { type ReactNode, useState } from "react";
import type { AgentDoc, Agreeing, Here, NamedDoc, Place, Said } from "../agentDocs";
import { copied } from "../api/app";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { agentRows, backupsSaid, copySize, type FactRow } from "./agentFile";
import ComparedLines from "./ComparedLines";
import Glyph from "./Glyph";
import Menu from "./Menu";
import type { Anchor } from "./menuKeys";

export type Shown = { place: Place; text: string };

export const STATE: Record<
  Said["state"],
  { word: Parameters<typeof t>[0]; tone: string; glyph: string }
> = {
  synced: { word: "agentSynced", tone: "text-hue-green bg-hue-green/10", glyph: "done" },
  pending: { word: "agentPending", tone: "text-soft bg-hover", glyph: "refresh" },
  held: { word: "agentHeldPill", tone: "text-hue-amber bg-hue-amber/10", glyph: "pause" },
  unled: { word: "agentPaused", tone: "text-hue-amber bg-hue-amber/10", glyph: "pause" },
  unproven: { word: "agentUnproven", tone: "text-hue-amber bg-hue-amber/10", glyph: "alert" },
  outside: { word: "agentOutside", tone: "text-hue-amber bg-hue-amber/10", glyph: "alert" },
  both: { word: "agentBoth", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  off: { word: "agentPaused", tone: "text-soft bg-hover", glyph: "pause" },
  noConsent: { word: "agentNotAllowed", tone: "text-soft bg-hover", glyph: "lock" },
  empty: { word: "agentNothing", tone: "text-soft bg-hover", glyph: "alert" },
  linked: { word: "agentLinkedFile", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  broken: { word: "agentBroken", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
  fronted: { word: "agentFronted", tone: "text-soft bg-hover", glyph: "alert" },
  unreadable: { word: "agentUnreadable", tone: "text-hue-red bg-hue-red/10", glyph: "alert" },
};

export function Pill({
  tone,
  glyph,
  children,
}: {
  tone: string;
  glyph?: string;
  children: string;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-[11.5px] ${tone}`}
    >
      {glyph && <Glyph name={glyph} className="h-[12px] w-[12px]" />}
      {children}
    </span>
  );
}

export function Action({
  glyph,
  label,
  onClick,
}: {
  glyph: string;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="flex items-center gap-1.5 rounded-md border border-line px-2.5 py-1 text-[12.5px] text-ink hover:bg-hover"
    >
      <Glyph name={glyph} className="h-[13px] w-[13px]" />
      {label}
    </button>
  );
}

const HERE_SAID = {
  waiting: "agentHereWaiting",
  approvedWaiting: "agentHereApprovedWaiting",
  declined: "agentHereDeclined",
  notAgreed: "agentHereNotAgreed",
  placedByAgent: "agentHerePlacedByAgent",
  otherMemory: "agentHereOtherMemory",
  otherComputer: "agentHereOtherComputer",
  apart: "agentHereApart",
  contested: "agentHereContested",
  aside: "agentHereAside",
  newer: "agentHereNewer",
} as const;

// What keeps this computer from writing the document, and what the person can do about it here.
const HAND_SAID = {
  here: "agentHandHere",
  elsewhere: "agentHandElsewhere",
  agent: "agentHandAgent",
  earlier: "agentHandEarlier",
  outside: "agentHandOutside",
} as const;

// Approving takes in the words as they are now, so the person sees first what changed since the last approval and whose hand wrote it.
function Unagreed({ agreeing }: { agreeing: Agreeing }) {
  return (
    <div className="mt-1.5 text-ink">
      <p>{t(HAND_SAID[agreeing.hand])}</p>
      {agreeing.approved === "kept" ? (
        <ComparedLines
          lines={agreeing.lines}
          gone={t("agentProposalApproved")}
          came={t("agentAgreeNow")}
        />
      ) : (
        <p className="mt-1">
          {t(agreeing.approved === "never" ? "agentAgreeNever" : "agentAgreeElsewhere")}
        </p>
      )}
    </div>
  );
}

// Two documents often share a title, so each is named with whose it is.
export const docNamed = ({ title, of }: NamedDoc): string => {
  if (of.is === "mine") return fill("agentDocMine", title);
  if (of.is === "everyone") return fill("agentDocEveryone", title);
  return fill("agentDocOther", title, of.name);
};

const hereSaid = (
  here: Exclude<Here, "applied" | "away" | "hookWaiting" | "hookRegistered">,
  rivals: readonly NamedDoc[],
): string => {
  if (rivals.length === 0) return t(HERE_SAID[here]);
  const named = rivals.map(docNamed).join(", ");
  if (here === "aside") return fill("agentHereOtherRules", named);
  if (here === "waiting" || here === "approvedWaiting" || here === "contested")
    return fill("agentHereChoose", named);
  return t(HERE_SAID[here]);
};

const otherSaid = (choice: boolean, rivals: readonly NamedDoc[]): string => {
  const [only] = rivals;
  if (!choice || rivals.length > 1 || !only) return t("agentNotHere");
  return fill("agentRulesHere", docNamed(only));
};

export function HereNote({
  here,
  called,
  rivals,
  agreeing,
  onTake,
  onAgree,
  onSettle,
}: {
  here: Here;
  called: NamedDoc;
  rivals: readonly NamedDoc[];
  agreeing?: Agreeing | null;
  onTake: (here: boolean) => void;
  onAgree: () => void;
  onSettle: () => void;
}) {
  if (here === "applied" || here === "away" || here === "hookWaiting" || here === "hookRegistered")
    return null;
  const waits = here === "waiting" || here === "approvedWaiting" || here === "contested";
  const choice = rivals.length > 0;
  const thisSaid =
    choice && here !== "declined" ? fill("agentRulesHere", docNamed(called)) : t("agentApplyHere");
  return (
    <div
      role="status"
      className="mt-3 flex gap-2 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5 text-[12.5px] text-hue-amber"
    >
      <Glyph name="alert" className="mt-0.5 h-[15px] w-[15px] shrink-0" />
      <div className="min-w-0">
        <p className="font-medium">{hereSaid(here, rivals)}</p>
        {here === "notAgreed" && agreeing && <Unagreed agreeing={agreeing} />}
        <div className="mt-2 flex flex-wrap gap-2">
          {(waits || here === "declined" || here === "aside") && (
            <Action glyph="done" label={thisSaid} onClick={() => onTake(true)} />
          )}
          {waits && (here !== "contested" || choice) && (
            <Action glyph="close" label={otherSaid(choice, rivals)} onClick={() => onTake(false)} />
          )}
          {here === "apart" && <Action glyph="done" label={t("agentSettle")} onClick={onSettle} />}
          {here === "notAgreed" && (
            <Action glyph="done" label={t("agentAgree")} onClick={onAgree} />
          )}
        </div>
      </div>
    </div>
  );
}

export function Link({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <button type="button" className="text-accent hover:underline" onClick={onClick}>
      {label}
    </button>
  );
}

function Copy({ at, onError }: { at: string; onError: (e: unknown) => void }) {
  return (
    <button
      type="button"
      title={t("agentCopyPath")}
      aria-label={t("agentCopyPath")}
      onClick={() => void copied(at).catch(onError)}
      className="shrink-0 rounded-md p-0.5 text-faint hover:bg-hover hover:text-ink"
    >
      <Glyph name="copy" className="h-[13px] w-[13px]" />
    </button>
  );
}

const TONE = { amber: "text-hue-amber", red: "text-hue-red" } as const;

interface Turning {
  readonly onTurn?: (place: Place) => boolean;
  readonly turn?: (place: Place) => void;
  readonly onWhom?: (toAll: boolean) => void;
  readonly onWhen?: () => void;
}

/** A fact with its quiet links beside the value, and what went wrong with them under it. */
export function LinkedFact({
  label,
  value,
  note,
  children,
}: {
  label: string;
  value: string;
  note?: string;
  children?: ReactNode;
}) {
  return (
    <div className="flex items-baseline justify-between gap-4 border-b border-hair py-1.5 last:border-b-0">
      <dt className="shrink-0 text-soft">{label}</dt>
      <dd className="m-0 flex min-w-0 flex-wrap items-baseline justify-end gap-x-2 text-right text-ink">
        <span>{value}</span>
        {children}
        {note && <span className="basis-full text-urgent">{note}</span>}
      </dd>
    </div>
  );
}

// When a hook runs, with a quiet way to change it beside: its script is edited apart.
function WhenFact({ row, onWhen }: { row: { label: string; value: string }; onWhen?: () => void }) {
  return (
    <LinkedFact label={row.label} value={row.value}>
      {onWhen && <Link label={t("agentHookRunsChange")} onClick={onWhen} />}
    </LinkedFact>
  );
}

function WhomFact({
  row,
  onWhom,
}: {
  row: { label: string; value: string; level: string };
  onWhom?: (toAll: boolean) => void;
}) {
  return (
    <LinkedFact label={row.label} value={row.value}>
      {onWhom && (
        <>
          <Link label={t("skillChangeWhom")} onClick={() => onWhom(false)} />
          {row.level !== "global" && (
            <Link label={t("skillGiveAll")} onClick={() => onWhom(true)} />
          )}
        </>
      )}
    </LinkedFact>
  );
}

function CopyMore({ place, turn }: { place: Place; turn: (place: Place) => void }) {
  const [at, setAt] = useState<Anchor | null>(null);
  const paused = place.said.state === "off";
  return (
    <>
      <button
        type="button"
        aria-label={t("agentCopyMore")}
        title={t("agentCopyMore")}
        onClick={(e) => {
          const box = e.currentTarget.getBoundingClientRect();
          setAt((was) => (was ? null : { x: box.left, y: box.bottom + 4, top: box.top }));
        }}
        className="shrink-0 rounded-md p-0.5 text-faint hover:bg-hover hover:text-ink"
      >
        <Glyph name="more" className="h-[13px] w-[13px]" />
      </button>
      {at && (
        <Menu
          at={at}
          label={t("agentCopyMore")}
          choices={[
            {
              key: "turn",
              label: fill(paused ? "agentResume" : "agentPause", place.named),
              glyph: paused ? "refresh" : "pause",
              onPick: () => turn(place),
            },
          ]}
          onClose={() => setAt(null)}
        />
      )}
    </>
  );
}

function CopyFact({
  doc,
  place,
  onEarlier,
  onError,
  onTurn,
  turn,
}: Turning & {
  doc: AgentDoc;
  place: Place;
  onEarlier?: () => void;
  onError: (e: unknown) => void;
}) {
  const state = STATE[place.said.state];
  const size = place.bytes === null ? null : copySize(doc, place, place.bytes);
  const folder = place.folder || place.at;
  return (
    <div className="border-b border-hair py-2 last:border-b-0">
      <div className="flex items-center gap-1.5">
        <code className="min-w-0 flex-1 truncate font-mono text-[11.5px]" title={place.at}>
          {folder}
        </code>
        <Pill tone={state.tone} glyph={state.glyph}>
          {t(state.word)}
        </Pill>
        <Copy at={place.at} onError={onError} />
        {turn && onTurn?.(place) && <CopyMore place={place} turn={turn} />}
      </div>
      <div className="mt-1 flex flex-wrap items-center gap-1">
        {(place.readers.length > 0 ? place.readers : [place.named]).map((one) => (
          <span key={one} className="rounded-md bg-hover px-1.5 py-0.5 text-[11.5px] text-ink">
            {one}
          </span>
        ))}
      </div>
      <p className="mt-1 text-[11.5px] text-faint">
        {[
          place.readers.length > 1 ? t("agentTogether") : null,
          size ? size.value : null,
          backupsSaid(place),
        ]
          .filter(Boolean)
          .join(" · ")}
        {place.kept.length > 0 && onEarlier && (
          <>
            {" · "}
            <Link label={t("agentSee")} onClick={onEarlier} />
          </>
        )}
      </p>
    </div>
  );
}

function Fact({
  row,
  onEarlier,
  onError,
}: {
  row: FactRow;
  onEarlier?: () => void;
  onError: (e: unknown) => void;
}) {
  if (row.kind === "copy" || row.kind === "whom" || row.kind === "when") return null;
  if (row.kind === "raw")
    return (
      <pre className="m-0 whitespace-pre-wrap break-words border-b border-hair py-1.5 font-mono text-[11.5px] text-soft last:border-b-0">
        {row.value}
      </pre>
    );
  const small = row.kind === "own";
  return (
    <div className="flex items-baseline justify-between gap-4 border-b border-hair py-1.5 last:border-b-0">
      <dt className={`shrink-0 ${small ? "text-[11.5px] text-faint" : "text-soft"}`}>
        {row.label}
      </dt>
      <dd className={`m-0 min-w-0 text-right ${small ? "text-[11.5px] text-soft" : "text-ink"}`}>
        {row.kind === "path" && (
          <span className="flex items-center justify-end gap-1.5">
            <code className="min-w-0 truncate font-mono text-[11.5px]" title={row.at}>
              {row.at}
            </code>
            <Copy at={row.at} onError={onError} />
          </span>
        )}
        {row.kind === "path" && row.note && (
          <span className="block text-[11.5px] text-faint">{row.note}</span>
        )}
        {row.kind === "backups" && (
          <span>
            {backupsSaid(row.place)}
            {row.place.kept.length > 0 && onEarlier && (
              <>
                {" · "}
                <Link label={t("agentSee")} onClick={onEarlier} />
              </>
            )}
          </span>
        )}
        {(row.kind === "said" || row.kind === "own") && (
          <span className={row.kind === "said" && row.tone ? TONE[row.tone] : undefined}>
            {row.value}
          </span>
        )}
      </dd>
    </div>
  );
}

const keyOf = (row: FactRow): string => {
  if (row.kind === "raw") return "raw";
  if (row.kind === "copy") return `copy:${row.place.at}`;
  if (row.kind === "whom") return "whom";
  if (row.kind === "when") return "when";
  if (row.kind === "path") return `path:${row.at}`;
  if (row.kind === "backups") return `backups:${row.place.at}`;
  return `${row.kind}:${row.label}`;
};

interface Facts extends Turning {
  readonly doc: AgentDoc;
  readonly body: string;
  readonly children?: ReactNode;
  readonly onEarlier?: () => void;
  readonly onError: (e: unknown) => void;
}

// The only place the file's facts are told: the page under it keeps only the words.
export function AgentFacts({
  doc,
  body,
  onEarlier,
  onError,
  onTurn,
  turn,
  onWhom,
  onWhen,
  children,
}: Facts) {
  const minute = useMinute();
  return (
    <dl
      aria-label={t("agentFileTitle")}
      className="mt-3 rounded-[10px] bg-desk px-3.5 py-1 text-[12.5px]"
    >
      {agentRows(doc, body, minute).map((row) =>
        row.kind === "whom" ? (
          <WhomFact key={keyOf(row)} row={row} onWhom={onWhom} />
        ) : row.kind === "when" ? (
          <WhenFact key={keyOf(row)} row={row} onWhen={onWhen} />
        ) : row.kind === "copy" ? (
          <CopyFact
            key={keyOf(row)}
            doc={doc}
            place={row.place}
            onEarlier={onEarlier}
            onError={onError}
            onTurn={onTurn}
            turn={turn}
          />
        ) : (
          <Fact key={keyOf(row)} row={row} onEarlier={onEarlier} onError={onError} />
        ),
      )}
      {children}
    </dl>
  );
}
