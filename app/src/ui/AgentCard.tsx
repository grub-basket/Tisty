import { useState } from "react";
import { type AgentDoc, type Place, type Said, tistyMemory, touched } from "../agentDocs";
import { skillLacks, skillOf, withHeaderIn } from "../agentFronts";
import { folderShown } from "../agentsSync";
import type { Folded } from "../api/documents";
import { asLink } from "../copying";
import { fill, t } from "../locales";
import { useMinute } from "../today";
import { Action, AgentFacts, HereNote, Link, LinkedFact, Pill, STATE } from "./AgentCardParts";
import AgentProposal from "./AgentProposal";
import { SharedFact, SharedWindows } from "./AgentShared";
import { assistantPill } from "./AssistantMark";
import { syncsOf } from "./agentFile";
import { fileSide, tistySide } from "./agentSides";
import FileChoice, { bringWord, reachesOthers } from "./FileChoice";
import Glyph from "./Glyph";
import { askHookRegister, HookSeatFacts } from "./HookSeats";
import HookWhenAsk from "./HookWhenAsk";
import OriginalEntries from "./OriginalEntries";
import RuleCopies from "./RuleCopies";
import SkillHeadAsk from "./SkillHeadAsk";
import SkillUse, { SkillChecks } from "./SkillUse";
import SkillWhomChange from "./SkillWhomChange";
import { useSharedRow } from "./sharedRow";
import { type AgentShelf, type CardHands, type CardProps, useAgentCard } from "./useAgentCard";

const SHARED_RULE_NAME = /^[a-z0-9-]{1,64}\.md$/;

const KIND = {
  rule: "agentRule",
  skill: "agentSkill",
  memory: "agentMemory",
  hook: "agentHook",
} as const;

const SAID_OF: Partial<Record<Said["state"], "agentBothSaid" | "agentUnprovenSaid">> = {
  both: "agentBothSaid",
  unproven: "agentUnprovenSaid",
};

const ORDER: readonly Said["state"][] = [
  "both",
  "outside",
  "unproven",
  "held",
  "unled",
  "broken",
  "linked",
  "unreadable",
  "noConsent",
  "off",
  "empty",
  "pending",
  "synced",
];

const worst = (places: readonly Place[]): Said["state"] | null =>
  ORDER.find((state) => places.some((one) => one.said.state === state)) ?? null;

interface Props {
  readonly card: CardProps;
  readonly shelf: AgentShelf;
  readonly body: string;
  readonly onEarlier?: () => void;
  /** Writes the whole document: a hook's moment and a skill's header change apart from the words. */
  readonly onRewrite?: (body: string) => void;
}

function Sides({ wrote, place }: { wrote: AgentDoc["wrote"]; place: Place }) {
  const minute = useMinute();
  const tisty = tistySide(wrote, minute);
  return (
    <ul className="mt-0.5">
      {tisty && <li>{tisty}</li>}
      <li>{fileSide(place, minute)}</li>
    </ul>
  );
}

function Outside({ hands, outside }: { hands: CardHands; outside: Place }) {
  const said = outside.said;
  const differ = (outside.lines ?? []).filter((line) => line.side !== "same").length;
  const word = bringWord(outside, hands.takes);
  const chosen = () => {
    if (reachesOthers(hands.props.doc)) void hands.show(outside);
    else if (word === "agentKeepFile") void hands.keepFile(outside);
    else void hands.bring(outside);
  };
  return (
    <div
      role="alert"
      className="mt-3 flex gap-2 rounded-[10px] bg-hue-amber/10 px-3.5 py-2.5 text-[12.5px] text-hue-amber"
    >
      <Glyph name="alert" className="mt-0.5 h-[15px] w-[15px] shrink-0" />
      <div className="min-w-0">
        <p className="font-medium">{t(SAID_OF[said.state] ?? "agentOutsideSaid")}</p>
        <p className="mt-0.5">{fill("agentOutsideWhere", outside.at)}</p>
        {said.state === "both" && <Sides wrote={hands.props.doc.wrote} place={outside} />}
        {differ > 0 && <p className="mt-0.5">{fill("agentOutsideLines", String(differ))}</p>}
        <div className="mt-2 flex flex-wrap gap-2">
          {word && <Action glyph="download" label={t(word)} onClick={chosen} />}
          {!hands.own && hands.takes && (
            <Action
              glyph="upload"
              label={t("agentOverwrite")}
              onClick={() => hands.overwrite(outside)}
            />
          )}
          {!(said.state === "outside" && said.gone) && (
            <Action glyph="view" label={t("agentSeeFile")} onClick={() => hands.show(outside)} />
          )}
        </div>
      </div>
    </div>
  );
}

function TheirsNotes({ hands }: { hands: CardHands }) {
  const units = new Map<string, Place>();
  for (const one of hands.props.doc.places)
    if (one.theirs && !units.has(one.theirs.unit)) units.set(one.theirs.unit, one);
  return (
    <>
      {[...units.entries()].map(([unit, one]) => {
        const choose = (keep: boolean) => void hands.theirs(one, keep);
        return (
          <div key={unit} className="mt-3 text-[12.5px] text-hue-amber">
            <p>{fill(one.theirs?.kept ? "agentTheirsKept" : "agentTheirsAsks", one.named)}</p>
            <p className="text-soft">{unit}</p>
            <div className="mt-2 flex flex-wrap gap-2">
              {!one.theirs?.kept && (
                <Action
                  glyph="done"
                  label={fill("agentTheirsKeep", one.named)}
                  onClick={() => choose(true)}
                />
              )}
              <Action glyph="pencil" label={t("agentTheirsWrite")} onClick={() => choose(false)} />
            </div>
          </div>
        );
      })}
    </>
  );
}

const HEAD_SAID = { unread: "skillHeadUnread", unclosed: "skillHeadUnclosed" } as const;

function HeadNote({
  body,
  hands,
  onRepair,
}: {
  body: string;
  hands: CardHands;
  onRepair?: () => void;
}) {
  const split = skillOf(hands.props.doc, body);
  const trouble = split?.trouble;
  if (!trouble) return null;
  const lacks = skillLacks(hands.props.doc, body);
  return (
    <div className="mt-3 text-[12.5px] text-hue-amber">
      {trouble === "unread" || trouble === "unclosed" ? (
        <p>{t(HEAD_SAID[trouble])}</p>
      ) : (
        <p>{fill("agentSkillLacks", lacks.join(", "))}</p>
      )}
      {onRepair && (
        <div className="mt-2 flex">
          <Action glyph="pencil" label={t("skillHeadRepair")} onClick={onRepair} />
        </div>
      )}
    </div>
  );
}

function Notices({
  hands,
  body,
  onRepair,
}: {
  hands: CardHands;
  body: string;
  onRepair?: () => void;
}) {
  const { doc } = hands.props;
  const proposal = doc.proposal;
  return (
    <>
      {doc.places.length === 0 && (doc.here === "applied" || doc.here === "away") && (
        <p className="mt-3 text-[12.5px] text-soft">{t("agentNowhere")}</p>
      )}
      {doc.folderOff && <p className="mt-3 text-[12.5px] text-soft">{t("agentFolderOff")}</p>}
      <HereNote
        here={doc.here}
        called={doc.called}
        rivals={doc.rivals}
        agreeing={doc.agreeing}
        onTake={hands.take}
        onAgree={hands.agree}
        onSettle={hands.settle}
      />
      {proposal && (
        <AgentProposal
          proposal={proposal}
          onApprove={hands.takes ? () => hands.approve(proposal) : undefined}
          onApproveRegister={
            hands.takes && doc.kind === "hook" && doc.here !== "otherComputer"
              ? () => hands.approve(proposal, () => askHookRegister(hands.props.file))
              : undefined
          }
          onDiscard={() => hands.discard(proposal)}
        />
      )}
      {!hands.takes && (proposal || doc.places.some(touched)) && (
        <p className="mt-3 text-[12.5px] text-hue-amber">{t("agentLockedActs")}</p>
      )}
      <HeadNote body={body} hands={hands} onRepair={onRepair} />
      <TheirsNotes hands={hands} />
      {doc.kind === "rule" && doc.level === "global" && !SHARED_RULE_NAME.test(doc.name) && (
        <p className="mt-3 text-[12.5px] text-hue-amber">{t("agentRuleNameUnfit")}</p>
      )}
      {doc.places.some((one) => one.said.state === "fronted") && (
        <p className="mt-3 text-[12.5px] text-soft">{t("agentFrontedSaid")}</p>
      )}
      {doc.places
        .filter((one) => one.said.state === "held" && !one.theirs)
        .map((one) => (
          <div key={one.at} className="mt-3 text-[12.5px] text-hue-amber">
            {(one.clash || one.heldBy.length === 0) && <p>{t("agentHeldClash")}</p>}
            {one.heldBy.length > 0 && <p>{fill("agentHeldSaid", one.heldBy.join(", "))}</p>}
          </div>
        ))}
      {doc.places
        .filter((one) => one.said.state === "unled")
        .map((one) => (
          <div key={one.at} className="mt-3 text-[12.5px] text-hue-amber">
            <p>{fill("agentUnledSaid", one.named)}</p>
            <div className="mt-2 flex">
              <Action glyph="refresh" label={t("agentsLeadAgain")} onClick={hands.lead} />
            </div>
          </div>
        ))}
      {doc.places.filter(touched).map((outside) => (
        <Outside key={outside.at} hands={hands} outside={outside} />
      ))}
    </>
  );
}

function Choice({ hands }: { hands: CardHands }) {
  const shown = hands.shown;
  if (!shown) return null;
  const place = hands.props.doc.places.find((one) => one.at === shown.place.at) ?? shown.place;
  const closing = (then: () => void) => () => {
    hands.closeFile();
    then();
  };
  return (
    <FileChoice
      doc={hands.props.doc}
      place={place}
      text={shown.text}
      bring={bringWord(place, hands.takes)}
      overwrite={!hands.own && hands.takes && touched(place)}
      onBring={closing(() => hands.bring(place))}
      onOverwrite={closing(() => hands.overwrite(place))}
      onClose={hands.closeFile}
    />
  );
}

export default function AgentCard({ card, shelf, body, onEarlier, onRewrite }: Props) {
  const hands = useAgentCard(card, shelf);
  const [whomAsked, setWhomAsked] = useState<{ toAll: boolean } | null>(null);
  const [whenAsked, setWhenAsked] = useState(false);
  const [headAsked, setHeadAsked] = useState(false);
  const seated = !hands.own && card.doc.here !== "otherComputer";
  const writable = seated && !card.locked && onRewrite !== undefined;
  const timed = card.doc.kind === "hook" && writable;
  const skill = skillOf(card.doc, body);
  const headed = skill !== null && writable;
  const shared = useSharedRow(card.id, hands.failed, card.onKeep);
  const { doc } = card;
  const state = worst(doc.places);
  return (
    <section
      className="agent-card mx-auto w-full max-w-[760px] border-x border-line bg-sheet px-4 pt-1 pb-3"
      aria-label={t("agentCard")}
    >
      <div className="flex flex-wrap items-center gap-2">
        <Pill tone="text-hue-purple bg-hue-purple/10">
          {t(tistyMemory(doc) ? "agentMemory" : KIND[doc.kind])}
        </Pill>
        {doc.kind !== "skill" && (
          <Pill tone={assistantPill(doc.level)}>
            {doc.named ?? t(doc.kind === "rule" ? "agentForAll" : "agentGlobal")}
          </Pill>
        )}
        {state && (
          <Pill tone={STATE[state].tone} glyph={STATE[state].glyph}>
            {t(STATE[state].word)}
          </Pill>
        )}
        {doc.proposal && (
          <Pill tone="text-hue-purple bg-hue-purple/10" glyph="pencil">
            {t("agentProposalPill")}
          </Pill>
        )}
      </div>
      <h2 className="mt-2.5 text-[21px] font-medium text-ink">{doc.label}</h2>
      {doc.own.about && <p className="mt-0.5 text-[12.5px] text-soft">{doc.own.about}</p>}
      {hands.own && (
        <p className="mt-1.5 text-[12.5px] text-soft">
          {t("agentMemoryOwn")}
          {/* Only this computer's folder makes a new document a rule its agent reads. */}
          {doc.here !== "otherMemory" &&
            doc.here !== "otherComputer" &&
            ` ${t("agentMemoryRules")}`}
        </p>
      )}
      <AgentFacts
        doc={doc}
        body={body}
        onEarlier={onEarlier}
        onError={hands.failed}
        onTurn={hands.turnable}
        turn={hands.turn}
        onWhom={
          card.doc.kind === "skill" && card.doc.here !== "otherComputer" && !card.locked
            ? (toAll) => setWhomAsked({ toAll })
            : undefined
        }
        onWhen={timed ? () => setWhenAsked(true) : undefined}
      >
        {doc.kind === "hook" && (
          <>
            <HookSeatFacts
              key={card.file}
              file={card.file}
              again={`${doc.here}:${doc.print}`}
              writable={seated}
              fallback={syncsOf(doc)}
            />
            <OriginalEntries
              file={card.file}
              again={`${doc.here}:${doc.print}`}
              writable={seated}
            />
          </>
        )}
        {doc.kind === "skill" && doc.here === "applied" && seated && !card.locked && (
          <LinkedFact label={t("agentHookSeatHere")} value={t("agentSkillApplied")}>
            <Link label={t("agentSkillLeave")} onClick={hands.leave} />
          </LinkedFact>
        )}
        {skill && skill.trouble === null && (
          <LinkedFact label={t("skillHead")} value={skill.header.name}>
            {headed && <Link label={t("skillHeadChange")} onClick={() => setHeadAsked(true)} />}
          </LinkedFact>
        )}
        {skill && doc.here !== "otherComputer" && <SkillUse name={doc.name} />}
        <SharedFact shared={shared} />
      </AgentFacts>
      <Notices hands={hands} body={body} onRepair={headed ? () => setHeadAsked(true) : undefined} />
      {skill && <SkillChecks doc={doc} body={body} />}
      <RuleCopies doc={doc} file={card.file} body={body} failed={hands.failed} />
      <SharedWindows shared={shared} id={card.id} title={doc.label} onError={hands.failed} />
      {hands.shown && <Choice hands={hands} />}
      {whomAsked && (
        <SkillWhomChange
          file={card.file}
          name={doc.name.split("/")[0] ?? doc.name}
          level={doc.level}
          start={whomAsked.toAll ? "global" : undefined}
          onClose={() => setWhomAsked(null)}
        />
      )}
      {headed && headAsked && (
        <SkillHeadAsk
          title={doc.label}
          folder={doc.name.split("/")[0] ?? doc.name}
          header={skill.header}
          onKeep={(header) => {
            setHeadAsked(false);
            onRewrite?.(withHeaderIn(body, header));
          }}
          onClose={() => setHeadAsked(false)}
        />
      )}
      {timed && whenAsked && (
        <HookWhenAsk
          name={doc.label}
          body={body}
          onKeep={(next) => {
            setWhenAsked(false);
            onRewrite?.(next);
          }}
          onClose={() => setWhenAsked(false)}
        />
      )}
    </section>
  );
}

interface Buttons {
  readonly card: CardProps;
  readonly shelf: AgentShelf;
  readonly onEarlier?: () => void;
}

// Under the words, so they stay at hand however long the file is.
export function AgentButtons({ card, shelf, onEarlier }: Buttons) {
  const hands = useAgentCard(card, shelf);
  const { doc, editing, locked, onEdit } = card;
  const single = hands.single;
  const turnable = doc.kind === "skill" ? [] : doc.places.filter(hands.turnable);
  const pauses = (place: Place) => place.said.state !== "off";
  // Where the edit would be, a quiet word on why there is none.
  const readOnly = hands.own
    ? doc.named
      ? fill("agentReadOnlyMemory", doc.named)
      : t("agentReadOnlyAgent")
    : doc.here === "otherComputer"
      ? t("agentReadOnlyElsewhere")
      : null;
  return (
    <nav
      aria-label={t("agentCardActions")}
      className="sticky bottom-0 z-[2] mx-auto mb-4 flex w-full max-w-[760px] flex-wrap gap-2 rounded-b-[10px] border border-line border-t-hair bg-sheet px-4 py-3"
    >
      {!hands.own && !locked && doc.here !== "otherComputer" && (
        <Action
          glyph={editing ? "done" : "pencil"}
          label={t(editing ? "agentDoneEditing" : "agentEdit")}
          onClick={() => onEdit(!editing)}
        />
      )}
      {readOnly && (
        <span className="flex items-center gap-1.5 px-1 text-[12.5px] text-soft">
          <Glyph name="lock" className="h-[13px] w-[13px]" />
          {readOnly}
        </span>
      )}
      {onEarlier && <Action glyph="history" label={t("agentFileHistory")} onClick={onEarlier} />}
      <Action
        glyph="link"
        label={t("copyLink")}
        onClick={() => void asLink(card.file).catch(hands.failed)}
      />
      {turnable.map((place) => (
        <Action
          key={place.at}
          glyph={pauses(place) ? "pause" : "refresh"}
          label={
            single
              ? fill(pauses(place) ? "agentPauseSync" : "agentResumeSync", place.named)
              : fill(pauses(place) ? "agentPause" : "agentResume", place.named)
          }
          onClick={() => hands.turn(place)}
        />
      ))}
    </nav>
  );
}

interface Trail {
  readonly trail: readonly Folded[];
  readonly onFolder?: (id: string | null) => void;
}

export function AgentTrail({ trail, onFolder }: Trail) {
  return (
    <nav
      aria-label={t("agentTrail")}
      className="flex min-w-0 items-center gap-1 truncate text-soft"
    >
      {trail.map((one, n) => (
        <span key={one.id} className="flex min-w-0 items-center gap-1">
          {n > 0 && <span className="text-faint">/</span>}
          <button
            type="button"
            onClick={() => onFolder?.(one.id)}
            className="truncate hover:text-ink hover:underline"
          >
            {folderShown(one, trail)}
          </button>
        </span>
      ))}
    </nav>
  );
}
