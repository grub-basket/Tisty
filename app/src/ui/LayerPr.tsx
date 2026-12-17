import { open as pick } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { useAsked } from "../asked";
import type { Task } from "../core";
import { shortStamp, wroteAt } from "../format";
import { type CommitLine, type Fit, openFilesSettings, prCommits, repoChoose } from "../gitReading";
import { isBranch, repoOf, stepNumber, type TaskRecord } from "../layered";
import { fill, perCount, t } from "../locales";
import { useMinute } from "../today";
import { agentNamed } from "../who";
import { prNumber, StagePill } from "./LayerBits";
import type { Layer } from "./LayerPages";
import { Crumb } from "./LayerStep";
import Section from "./Section";

interface Props {
  task: Task;
  record: string;
  onGo: (layer: Layer) => void;
  onError?: (problem: unknown) => void;
}

const SHORT = 7;

function Field({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <li className="flex flex-wrap items-baseline gap-x-2 border-t border-hair py-[7px] first:border-t-0">
      <span className="min-w-[88px] text-soft">{label}</span>
      <span className="min-w-0 flex-1 break-words">{children}</span>
    </li>
  );
}

const Code = ({ children }: { children: React.ReactNode }) => (
  <code className="rounded-md bg-hover px-1 font-mono text-[0.88em]">{children}</code>
);

function Told({ children, quiet }: { children: React.ReactNode; quiet?: boolean }) {
  return (
    <div
      className={`my-2.5 rounded-[10px] border px-3 py-2 text-[12.5px] ${quiet ? "border-hair bg-hover text-soft" : "border-hue-amber/40 bg-hue-amber/10 text-soft"}`}
    >
      {children}
    </div>
  );
}

const FIT = {
  clean: ["layerFitClean", "text-hue-green bg-hue-green/10"],
  conflicts: ["layerFitConflicts", "text-hue-red bg-hue-red/10"],
  alreadyIn: ["layerFitAlreadyIn", "text-hue-purple bg-hue-purple/10"],
  unknown: ["layerFitUnknown", "text-hue-gray bg-hue-gray/10"],
} as const satisfies Record<Fit, readonly [string, string]>;

export function Mergeable({ line }: { line: CommitLine }) {
  const merging = line.merging;
  if (!merging) return null;
  const base = (line.base ?? "").replace(/^origin\//, "");
  const [word, hue] = FIT[merging.fit];
  const parts = [
    merging.ahead !== null && merging.fit !== "alreadyIn"
      ? perCount("layerFitAhead", merging.ahead, { other: base })
      : "",
    merging.lines && merging.lines.new > 0
      ? perCount("layerFitLines", merging.lines.new, { name: String(merging.lines.inBase) })
      : "",
  ].filter(Boolean);
  return (
    <p className="my-1.5 flex flex-wrap items-baseline gap-x-2 gap-y-1 text-[12.5px]">
      <span className={`rounded-full px-2 text-[11.5px] leading-[1.7] font-semibold ${hue}`}>
        {fill(word, base)}
      </span>
      {parts.length > 0 && <span className="text-faint">{parts.join(" · ")}</span>}
    </p>
  );
}

function LineSaid({ line, folder }: { line: CommitLine; folder: string }) {
  const parts = [
    line.tip === "branch" && line.branch
      ? fill("layerGitBranchIn", line.branch, folder)
      : line.tip === "remote" && line.branch
        ? fill("layerGitRemoteIn", line.branch, folder)
        : fill("layerGitCommitIn", line.commit.slice(0, SHORT), folder),
    line.count !== null && line.base ? told("layerGitOver", line.count, line.base) : "",
    line.upstream
      ? line.upstream.ahead || line.upstream.behind
        ? fill("layerGitUpstream", String(line.upstream.ahead), String(line.upstream.behind))
        : t("layerGitUpToDate")
      : "",
    line.behindBase ? perCount("layerGitBehindBase", line.behindBase) : "",
    line.mergedBy ? fill("layerGitMergedBy", line.mergedBy.slice(0, SHORT)) : "",
  ];
  return (
    <p className="text-[11.5px] leading-relaxed text-faint">{parts.filter(Boolean).join(" · ")}</p>
  );
}

const told = (key: "layerGitOver", count: number, base: string) =>
  perCount(key, count, { other: base });

function Commits({
  record,
  onError,
}: {
  record: TaskRecord;
  onError?: (problem: unknown) => void;
}) {
  const minute = useMinute();
  const [chosen, setChosen] = useState(0);
  const [said, setSaid] = useState<string | null>(null);
  const repo = repoOf(record) ?? "";
  const read = useAsked(
    () => prCommits(repo, record.branch ?? null, record.commit ?? null),
    [repo, record.branch, record.commit, chosen],
    onError,
    true,
  );
  const choose = () =>
    void pick({ directory: true })
      .then(async (folder) => {
        if (typeof folder !== "string") return;
        const answer = await repoChoose(repo, folder);
        if (answer.chosen === "kept") {
          setSaid(null);
          setChosen((one) => one + 1);
        } else if (answer.chosen === "other") {
          setSaid(fill("layerGitOtherOrigin", answer.origin ?? t("layerGitNoOrigin")));
        } else if (answer.chosen === "denied") {
          setSaid(t("layerGitChosenDenied"));
        } else setSaid(t("layerGitNoRepo"));
      })
      .catch((problem) => onError?.(problem));

  if (!read) return null;
  if (read.found === "noFolder")
    return (
      <Told>
        {fill("layerGitNoFolder", repo)}
        <div className="mt-1 flex items-baseline gap-3">
          <button
            type="button"
            onClick={choose}
            className="font-semibold text-accent hover:underline"
          >
            {t("layerGitChoose")}
          </button>
          {said && <span className="text-faint">{said}</span>}
        </div>
      </Told>
    );
  if (read.found === "missing")
    return (
      <Told quiet>
        {record.branch ? fill("layerGitMissing", record.branch) : t("layerGitCommitMissing")}
      </Told>
    );
  if (read.found === "noGit") return <Told quiet>{fill("layerGitNoGit", repo)}</Told>;
  const again = (
    <button
      type="button"
      onClick={() => setChosen((one) => one + 1)}
      className="text-accent hover:underline"
    >
      {t("layerGitAgain")}
    </button>
  );
  if (read.found === "denied")
    return (
      <Told quiet>
        {fill("layerGitDenied", read.folder)}
        <div className="mt-1 flex items-baseline gap-3">
          <button
            type="button"
            onClick={() => void openFilesSettings().catch((problem) => onError?.(problem))}
            className="font-semibold text-accent hover:underline"
          >
            {t("layerGitOpenSettings")}
          </button>
          {again}
        </div>
      </Told>
    );
  if (read.found === "otherOwner")
    return (
      <Told quiet>
        {fill("layerGitOtherOwner", read.folder)}
        <div className="mt-1 select-text">
          <Code>{read.allow}</Code>
        </div>
        <div className="mt-1">{again}</div>
      </Told>
    );
  if (read.found === "unread")
    return (
      <Told quiet>
        {fill("layerGitUnread", read.folder)}
        <button
          type="button"
          onClick={() => setChosen((one) => one + 1)}
          className="ml-2 text-accent hover:underline"
        >
          {t("layerGitAgain")}
        </button>
      </Told>
    );
  const { line } = read;
  return (
    <>
      <Mergeable line={line} />
      <LineSaid line={line} folder={read.folder} />
      <ul className="mt-1 flex flex-col text-[13px]">
        {line.commits.map((one) => (
          <li key={one.hash} className="grid grid-cols-[76px_minmax(0,1fr)] gap-2.5 py-[5px]">
            <time
              title={one.at ? wroteAt(one.at, undefined, minute) : undefined}
              className="pt-px text-right text-[11.5px] leading-[1.9] whitespace-nowrap tabular-nums text-faint"
            >
              {one.at ? shortStamp(one.at) : ""}
            </time>
            <span className="min-w-0">
              {one.subject}{" "}
              <span className="text-[11.5px] text-faint">
                · <Code>{one.hash.slice(0, SHORT)}</Code> · {one.author}
              </span>
            </span>
          </li>
        ))}
      </ul>
    </>
  );
}

export default function LayerPr({ task, record, onGo, onError }: Props) {
  const found = task.records?.find((one) => one.id === record);
  if (!found) return null;
  const number = prNumber(found);
  const step = found.step;
  const n = stepNumber(task, step);
  const stepText = task.steps?.find((one) => one.id === step)?.text;
  const goStep = step ? () => onGo({ at: "step", step }) : undefined;
  const by = agentNamed(found.by) ?? t("layerYou");
  const readable = Boolean(repoOf(found) && (found.branch || found.commit));

  return (
    <>
      <Crumb task={task} onGo={onGo}>
        {goStep && n !== null && (
          <>
            <button type="button" onClick={goStep} className="text-accent hover:underline">
              {fill("layerStepN", String(n))}
            </button>
            {" › "}
          </>
        )}
        {number ?? t("layerPrs")}
      </Crumb>
      <h1 className="mb-1 text-[21px] leading-snug font-semibold text-balance">
        {number && <span className="tabular-nums">{number} </span>}
        {found.title}
      </h1>
      <p className="mb-2.5 flex flex-wrap items-baseline gap-1.5 text-[11.5px] text-faint">
        <StagePill stage={found.stage} branch={isBranch(found)} />· {fill("layerRecordedBy", by)}
      </p>

      <Section label={t("layerRecord")} note={t("layerRecordNote")} />
      <ul className="flex flex-col text-[13px]">
        {goStep && n !== null && (
          <Field label={t("layerStep")}>
            <button
              type="button"
              onClick={goStep}
              className="text-left text-accent hover:underline"
            >
              {n} · {stepText}
            </button>
          </Field>
        )}
        <Field label={t("layerStage")}>
          <StagePill stage={found.stage} branch={isBranch(found)} />
        </Field>
        {found.why && <Field label={t("layerWhy")}>{found.why}</Field>}
        {found.url && (
          <Field label={t("layerLink")}>
            <span className="select-text">{found.url}</span>
          </Field>
        )}
        {found.repo && (
          <Field label={t("layerRepo")}>
            <Code>{found.repo}</Code>
          </Field>
        )}
        {found.branch && (
          <Field label={t("layerBranch")}>
            <Code>{found.branch}</Code>
          </Field>
        )}
        {found.commit && (
          <Field label={t("layerCommit")}>
            <Code>{found.commit.slice(0, SHORT)}</Code>
          </Field>
        )}
      </ul>

      {readable && (
        <>
          <Section label={t("layerCommits")} note={t("layerCommitsNote")} />
          <Commits key={found.id} record={found} onError={onError} />
        </>
      )}
      <p className="mt-4 border-t border-hair pt-3 text-[11.5px] leading-relaxed text-faint">
        {t("layerNoNetwork")}
      </p>
    </>
  );
}
