import { useEffect, useState } from "react";
import { syncNow } from "../api/sync";
import { stamped } from "../format";
import { fill, t } from "../locales";
import {
  type RecordRow,
  type Relaying,
  relayKept,
  relayLeaveOut,
  relayLetIn,
  relaySend,
  relayTurn,
  relayWipeAll,
} from "../relaying";
import { useMinute } from "../today";
import type { Run, Word } from "./Card";
import { useCareful } from "./Careful";
import type { Danger } from "./dangers";
import { Note, NoteButton } from "./RowNotes";
import { Knob, Line, mild } from "./Rows";
import { held as isHeld, type Working } from "./working";

interface Props {
  busy: Working;
  quietly: Run;
  tell: (word?: Word) => void;
  open: boolean;
}

// Kept here, not in `DANGERS`, so a build without relay leaves them out with the rest of it.
const TURNING_ON = (): Danger => ({
  title: t("relayRecordOnTitle"),
  lead: t("relayRecordOnLead"),
  points: [t("relayRecordOnOne"), t("relayRecordOnTwo")],
  go: t("relayRecordOnGo"),
});

const WIPING = (): Danger => ({
  title: t("relayRecordWipe"),
  lead: t("relayRecordWipeLead"),
  points: [t("relayRecordWipeOne"), t("relayRecordWipeTwo")],
  go: t("relayRecordWipeGo"),
  undone: true,
});

const carried = () => void syncNow("tisty", "push").catch(() => undefined);

export default function AgentsRelay({ busy, quietly, tell, open }: Props) {
  const [relaying, setRelaying] = useState<Relaying | null>(null);
  const [shown, setShown] = useState(false);
  const [rule, setRule] = useState("");
  const careful = useCareful();
  const held = isHeld(busy, "relay");
  const on = relaying?.kept.on === true;

  useEffect(() => {
    let alive = true;
    void relayKept().then((fresh) => {
      if (alive) setRelaying(fresh);
    });
    return () => {
      alive = false;
    };
  }, []);

  const work = (job: () => Promise<Relaying>, said?: string, moved = false) =>
    quietly("relay", job, (fresh) => {
      setRelaying(fresh);
      if (moved) carried();
      if (said) tell({ card: "relay", text: said });
    });

  const turn = async () => {
    if (!on && !(await careful.ask(TURNING_ON()))) return;
    work(() => relayTurn(!on), t("settingsKept"), on);
  };
  const wipe = async () => {
    if (!(await careful.ask(WIPING()))) return;
    quietly("relay", relayWipeAll, (fresh) => {
      setRelaying(fresh);
      carried();
      tell({
        card: "relay",
        text: fresh.wipeSent === false ? t("relayRecordWipedHereOnly") : t("relayRecordWiped"),
      });
    });
  };
  const leaveOut = (one: string) => work(() => relayLeaveOut(one), undefined, true);

  const kept = relaying?.kept;
  const pending = kept?.pending ?? [];
  return (
    <Line
      row="relay"
      why={t("relayRecordWhy")}
      which="relay"
      note={
        <>
          {careful.shown}
          {!on && relaying?.wipedBy != null && (
            <Note kind="sys">
              {relaying.wipedBy
                ? fill("relayRecordWipedBy", relaying.wipedBy)
                : t("relayRecordWipedElsewhere")}
            </Note>
          )}
          {on && kept && (
            <div className="mt-2 space-y-2 text-[12.5px] leading-snug text-soft">
              <p>{kept.sends.length > 0 ? t("relayRecordTravels") : t("relayRecordHereOnly")}</p>
              {pending.length > 0 && (
                <Note
                  kind="dep"
                  title={
                    pending.length === 1
                      ? t("relayRecordPendingOne")
                      : fill("relayRecordPendingMany", String(pending.length))
                  }
                >
                  <span className="block">{t("relayRecordPendingWhat")}</span>
                  <ul className="mt-1.5 space-y-1.5">
                    {pending.map((one) => (
                      <li key={one} className="flex flex-wrap items-center gap-2">
                        <span className="min-w-0 flex-1 truncate font-mono text-ink">{one}</span>
                        <NoteButton
                          label={t("relayRecordSend")}
                          disabled={held}
                          onPress={() => work(() => relaySend([one]), undefined, true)}
                        />
                        <NoteButton
                          label={t("relayRecordKeepOut")}
                          disabled={held}
                          onPress={() => leaveOut(one)}
                        />
                      </li>
                    ))}
                  </ul>
                </Note>
              )}
              <div className="flex flex-wrap gap-2">
                <button type="button" className={mild} onClick={() => setShown((was) => !was)}>
                  {shown ? t("relayRecordHide") : t("relayRecordSee")}
                </button>
                <button
                  type="button"
                  disabled={held}
                  className={`${mild} hover:border-urgent hover:text-urgent`}
                  onClick={() => void wipe()}
                >
                  {t("relayRecordWipe")}
                </button>
              </div>
              {shown && (
                <Kept
                  relaying={relaying}
                  held={held}
                  leaveOut={leaveOut}
                  letIn={(one) => work(() => relayLetIn(one), undefined, true)}
                  rule={rule}
                  setRule={setRule}
                />
              )}
            </div>
          )}
          {!on && relaying && (
            <div className="mt-2">
              <button
                type="button"
                disabled={held}
                className={`${mild} hover:border-urgent hover:text-urgent`}
                onClick={() => void wipe()}
              >
                {t("relayRecordWipe")}
              </button>
            </div>
          )}
        </>
      }
    >
      <Knob
        on={on}
        label={t("relayRecordTitle")}
        disabled={held || (!open && !on)}
        onPress={() => void turn()}
      />
    </Line>
  );
}

function Kept({
  relaying,
  held,
  leaveOut,
  letIn,
  rule,
  setRule,
}: {
  relaying: Relaying;
  held: boolean;
  leaveOut: (one: string) => void;
  letIn: (one: string) => void;
  rule: string;
  setRule: (one: string) => void;
}) {
  const { here, elsewhere, leftOut } = relaying.kept;
  return (
    <div className="space-y-2.5 rounded-[10px] border border-hair px-3 py-2.5">
      {here.length === 0 && elsewhere.length === 0 && <p>{t("relayRecordNothing")}</p>}
      {here.length > 0 && (
        <Rows title={t("relayRecordHereTitle")}>
          {here.map((one) => (
            <Row key={`${one.folder}-${one.branch}`} row={one}>
              {one.travels && one.repoName && (
                <NoteButton
                  label={t("relayRecordKeepOut")}
                  disabled={held}
                  onPress={() => leaveOut(one.repoName ?? "")}
                />
              )}
            </Row>
          ))}
        </Rows>
      )}
      {elsewhere.length > 0 && (
        <Rows title={t("relayRecordElsewhereTitle")}>
          {elsewhere.map((one) => (
            <Row key={`${one.repo}-${one.branch}-${one.last}`} row={one} />
          ))}
        </Rows>
      )}
      <Rows title={t("relayRecordLeftOutTitle")}>
        {leftOut.map((one) => (
          <li key={one} className="flex items-center gap-2">
            <span className="min-w-0 flex-1 truncate font-mono">{one}</span>
            <NoteButton label={t("relayRecordLetIn")} disabled={held} onPress={() => letIn(one)} />
          </li>
        ))}
        <li>
          <form
            className="flex items-center gap-2"
            onSubmit={(e) => {
              e.preventDefault();
              if (!rule.trim()) return;
              leaveOut(rule);
              setRule("");
            }}
          >
            <input
              value={rule}
              onChange={(e) => setRule(e.target.value)}
              placeholder={t("relayRecordLeaveOutRule")}
              aria-label={t("relayRecordLeaveOutRule")}
              className="min-w-0 flex-1 rounded-md border border-line bg-bg px-2 py-1 font-mono text-[12.5px]"
            />
            <button type="submit" className={mild} disabled={held || !rule.trim()}>
              {t("relayRecordLeaveOutAdd")}
            </button>
          </form>
        </li>
      </Rows>
    </div>
  );
}

function Rows({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <div>
      <span className="block text-[11.5px] font-semibold tracking-[0.03em] text-faint uppercase">
        {title}
      </span>
      <ul className="mt-1 space-y-1">{children}</ul>
    </div>
  );
}

function Row({ row, children }: { row: RecordRow; children?: React.ReactNode }) {
  const minute = useMinute();
  const where =
    row.computer.kind === "named"
      ? row.computer.name
      : row.computer.kind === "unknown"
        ? t("relayRecordUnknownComputer")
        : null;
  const project = row.repoName ?? t("relayRecordUnknownProject");
  const figures = fill("relayRecordFigures", String(row.uncommitted), String(row.ahead));
  const state = [
    row.branch ?? t("relayRecordDetached"),
    row.commit,
    figures,
    stamped(row.last, minute),
    row.openTurn ? t("relayRecordOpenTurn") : null,
    row.computer.kind === "here"
      ? row.travels
        ? t("relayRecordSent")
        : t("relayRecordOnlyHere")
      : null,
  ]
    .filter(Boolean)
    .join(" · ");
  return (
    <li className="flex items-start gap-2">
      <span className="min-w-0 flex-1">
        <span className="block truncate text-ink">
          {where ? `${where} · ` : ""}
          <span className="font-mono">{project}</span>
        </span>
        <span className="block text-faint">{state}</span>
      </span>
      {children}
    </li>
  );
}
