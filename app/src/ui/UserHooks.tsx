import type { ReactNode } from "react";
import type { Filed } from "../api/documents";
import { meterOf, useMeters } from "../hookMeter";
import { t, type Word } from "../locales";
import type { HookLook } from "../userHooks";
import { brokenHere, registrable, useHookLook } from "./HookSeats";

type Dot = "on" | "warns" | "waits" | "failed" | "off";

const DOT: Record<Dot, { tone: string; word: Word }> = {
  on: { tone: "border-hue-green bg-hue-green", word: "agentHookDotOn" },
  warns: { tone: "border-hue-amber bg-transparent", word: "agentHookDotWarns" },
  waits: { tone: "border-hue-amber bg-hue-amber", word: "agentHookDotWaits" },
  failed: { tone: "border-hue-red bg-hue-red", word: "agentHookDotFailed" },
  off: { tone: "border-faint bg-transparent", word: "agentHookDotOff" },
};

// Grey when it cannot run here, red when something went wrong, amber while a seat waits or the meter warns, green when all run it.
// Changed words wait for a yes while the version registered before keeps running; red only once its copy is gone.
const dotOf = (look: HookLook): Dot => {
  if (!look.door || !registrable(look.state)) return "off";
  const states = [look.state, ...look.distros.map((one) => one.state)];
  const lost = [look, ...look.distros].some((one) => one.state === "changed" && !one.kept);
  if (lost || brokenHere(look)) return "failed";
  return states.some((one) => one === "waiting" || one === "changed") ? "waits" : "on";
};

function HookDot({ file }: Readonly<{ file: string }>) {
  const { look, trouble } = useHookLook(file);
  const meters = useMeters();
  if (!look && !trouble) return null;
  const seen = look ? dotOf(look) : "failed";
  const dot = seen === "on" && look && meterOf(meters, look.name)?.warning ? "warns" : seen;
  const said = t(DOT[dot].word);
  return (
    <span
      role="img"
      aria-label={said}
      title={said}
      data-dot={dot}
      className={`mr-2 ml-1 inline-block h-2 w-2 shrink-0 rounded-full border-[1.5px] ${DOT[dot].tone}`}
    />
  );
}

/// The person's own hooks under Global › Hooks: each opens as a page, with a dot for whether it runs.
export default function UserHookRows({
  hooks,
  depth,
  paper,
}: Readonly<{
  hooks: readonly Filed[];
  depth: number;
  paper: (doc: Filed, depth: number, trail?: ReactNode) => ReactNode;
}>) {
  return (
    <>
      {hooks.map((doc) =>
        paper(doc, depth, <HookDot key={`${doc.file}:${doc.wrote ?? ""}`} file={doc.file} />),
      )}
    </>
  );
}
