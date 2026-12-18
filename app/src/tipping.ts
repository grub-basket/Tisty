import { fill, hole, t, type Word } from "./locales";
import { BRAINSTY_PLUGIN } from "./officialPlugins";
import type { Calling, Tip } from "./tipCalls";
import { shortcut } from "./ui/macKeys";

export type Part = { text: string } | { code: string } | { keys: string[] };

export type Going = "notices" | "brainsty";

export interface Example {
  label: string;
  command?: string;
  say: string;
  line: string;
  hint?: Part[];
}

export interface Shown {
  id: string;
  title: Part[];
  body: string;
  example?: Example;
  how: Part[][];
  why: string;
  go?: { label: string; to: Going };
}

const STEMS: Record<string, string> = {
  "skill-task": "SkillTask",
  "skill-define": "SkillDefine",
  "skill-idea": "SkillIdea",
  "skill-daily": "SkillDaily",
  "skill-bug": "SkillBug",
  "skill-report": "SkillReport",
  earlier: "Earlier",
  "quick-capture": "Quick",
  natural: "Natural",
  palette: "Palette",
  ...(BRAINSTY_PLUGIN ? { brainsty: "Brainsty" } : {}),
};

const GOING: Record<string, { label: Word; to: Going }> = {
  "quick-capture": { label: "tipQuickGo", to: "notices" },
  brainsty: { label: "tipBrainstyGo", to: "brainsty" },
};

const PREFIX: Record<Exclude<Calling, "said">, string> = { slash: "/", dollar: "$", at: "@" };

const word = (stem: string, part: string): string => t(`tip${stem}${part}` as Word);

const has = (stem: string, part: string): boolean => {
  const key = `tip${stem}${part}`;
  return t(key as Word) !== key;
};

export const skillOf = (id: string): string | undefined =>
  id.startsWith("skill-") ? `tisty-${id.slice("skill-".length)}` : undefined;

export const commandOf = (skill: string, calling: Calling): string =>
  calling === "said" ? fill("tipsSaidLead", skill) : `${PREFIX[calling]}${skill}`;

export const stepOf = (skill: string, calling: Calling): string =>
  calling === "said" ? fill("tipsSaidStep", skill) : commandOf(skill, calling);

export const parted = (text: string, token: Part): Part[] =>
  text
    .split(hole("name"))
    .flatMap((piece, at): Part[] => (at === 0 ? [{ text: piece }] : [token, { text: piece }]))
    .filter((part) => !("text" in part) || part.text !== "");

export const keysOf = (combo: string): string[] =>
  combo
    .split("+")
    .map((one) => one.trim())
    .filter(Boolean);

const stepsOf = (stem: string, token: (n: number) => Part): Part[][] =>
  [1, 2, 3].filter((n) => has(stem, `How${n}`)).map((n) => parted(word(stem, `How${n}`), token(n)));

export function shown(tip: Tip, quickKeys: string | null): Shown | null {
  const stem = STEMS[tip.id];
  if (!stem) return null;
  const skill = skillOf(tip.id);
  const going = GOING[tip.id];
  const base = {
    id: tip.id,
    body: word(stem, "Body"),
    why: word(stem, "Why"),
    go: going && { label: t(going.label), to: going.to },
  };
  if (skill) {
    const command = commandOf(skill, tip.calling);
    const said = tip.calling === "said";
    const agent = tip.agent ?? t("tipsYourAgent");
    const say = word(stem, "Say");
    const step = stepOf(skill, tip.calling);
    const next = stepOf("tisty-define", tip.calling);
    return {
      ...base,
      title: [{ text: word(stem, "Title") }],
      example: {
        label: fill(said ? "tipsSayTo" : "tipsWriteIn", agent),
        command,
        say,
        line: `${command} ${say}`,
        hint: said ? [{ text: t("tipsHintSaid") }] : parted(t("tipsHint"), { code: command }),
      },
      how: stepsOf(stem, (n) => ({ code: n === 3 && tip.id === "skill-idea" ? next : step })),
    };
  }
  if (tip.id === "quick-capture") {
    if (!quickKeys) return null;
    const say = word(stem, "Say");
    return {
      ...base,
      title: parted(word(stem, "Title"), { keys: keysOf(quickKeys) }),
      example: { label: t("tipsTypeLead"), say, line: say },
      how: [],
    };
  }
  const palette = { keys: keysOf(shortcut("P")) };
  const say = has(stem, "Say") ? word(stem, "Say") : undefined;
  return {
    ...base,
    title: parted(word(stem, "Title"), palette),
    example: say ? { label: t("tipsTypeLead"), say, line: say } : undefined,
    how: stepsOf(stem, () => palette),
  };
}
