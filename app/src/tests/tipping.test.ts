import en from "@locales/en/app/tips.json";
import es from "@locales/es/app/tips.json";
import { beforeEach, describe, expect, it } from "vitest";
import { adopt, fill, t } from "../locales";
import { BRAINSTY_PLUGIN } from "../officialPlugins";
import type { Calling, Tip } from "../tipCalls";
import { commandOf, keysOf, parted, shown, skillOf, stepOf } from "../tipping";
import { shortcut } from "../ui/macKeys";

const tipsEn: Record<string, string> = en;
const tipsEs: Record<string, string> = es;

const IDS = [
  "skill-task",
  "skill-define",
  "skill-idea",
  "skill-daily",
  "skill-bug",
  "skill-report",
  "earlier",
  "quick-capture",
  "natural",
  "palette",
  "brainsty",
];

const tip = (
  id: string,
  calling: Calling = "slash",
  agent: string | null = "Claude Code",
): Tip => ({
  id,
  agent,
  calling,
});

beforeEach(() => adopt("en"));

describe("the pieces a tip is built from", () => {
  it("names the skill behind a skill tip and nothing else", () => {
    expect(skillOf("skill-task")).toBe("tisty-task");
    expect(skillOf("skill-define")).toBe("tisty-define");
    expect(skillOf("skill-idea")).toBe("tisty-idea");
    expect(skillOf("skill-daily")).toBe("tisty-daily");
    expect(skillOf("skill-bug")).toBe("tisty-bug");
    expect(skillOf("skill-report")).toBe("tisty-report");
    expect(skillOf("earlier")).toBeUndefined();
    expect(skillOf("palette")).toBeUndefined();
  });

  it("calls a skill the way each agent does and says it in words to the rest", () => {
    expect(commandOf("tisty-task", "slash")).toBe("/tisty-task");
    expect(commandOf("tisty-task", "dollar")).toBe("$tisty-task");
    expect(commandOf("tisty-task", "at")).toBe("@tisty-task");
    expect(commandOf("tisty-task", "said")).toBe("Use the tisty-task skill.");
    adopt("es");
    expect(commandOf("tisty-task", "said")).toBe("Usa la skill tisty-task.");
  });

  it("writes a step like the command, except in words, where it has no full stop", () => {
    expect(stepOf("tisty-task", "slash")).toBe("/tisty-task");
    expect(stepOf("tisty-task", "dollar")).toBe("$tisty-task");
    expect(stepOf("tisty-task", "at")).toBe("@tisty-task");
    expect(stepOf("tisty-task", "said")).toBe("«Use the tisty-task skill»");
    adopt("es");
    expect(stepOf("tisty-task", "said")).toBe("«Usa la skill tisty-task»");
    expect(commandOf("tisty-task", "said")).toBe("Usa la skill tisty-task.");
  });

  it("splits a sentence around its name and keeps the pieces in order", () => {
    expect(parted("Start with {{name}} now.", { code: "/x" })).toEqual([
      { text: "Start with " },
      { code: "/x" },
      { text: " now." },
    ]);
  });

  it("drops empty pieces and handles a missing, leading, trailing or repeated name", () => {
    expect(parted("plain", { code: "/x" })).toEqual([{ text: "plain" }]);
    expect(parted("{{name}} first", { code: "/x" })).toEqual([{ code: "/x" }, { text: " first" }]);
    expect(parted("last {{name}}", { code: "/x" })).toEqual([{ text: "last " }, { code: "/x" }]);
    expect(parted("{{name}}", { code: "/x" })).toEqual([{ code: "/x" }]);
    expect(parted("{{name}}{{name}}", { code: "/x" })).toEqual([{ code: "/x" }, { code: "/x" }]);
    expect(parted("", { code: "/x" })).toEqual([]);
  });

  it("breaks a combination into its keys", () => {
    expect(keysOf("Ctrl+Shift+T")).toEqual(["Ctrl", "Shift", "T"]);
    expect(keysOf(" Ctrl + Alt + I ")).toEqual(["Ctrl", "Alt", "I"]);
    expect(keysOf("F5")).toEqual(["F5"]);
    expect(keysOf("")).toEqual([]);
    expect(keysOf("+")).toEqual([]);
  });
});

describe("a tip shown to the person", () => {
  it("says nothing for an id it does not know", () => {
    expect(shown(tip("nothing"), null)).toBeNull();
    expect(shown(tip(""), "Ctrl+Shift+T")).toBeNull();
  });

  it("is made for every id of the catalog, with words in both languages", () => {
    for (const language of ["en", "es"]) {
      adopt(language);
      for (const id of IDS.filter((one) => BRAINSTY_PLUGIN || one !== "brainsty")) {
        const made = shown(tip(id), "Ctrl+Shift+T");
        expect(made, `${language} ${id}`).not.toBeNull();
        expect(made?.id).toBe(id);
        expect(made?.body.length, id).toBeGreaterThan(0);
        expect(made?.why.length, id).toBeGreaterThan(0);
        expect(made?.title.length, id).toBeGreaterThan(0);
      }
    }
  });

  it("gives each skill tip its command, example, hint and steps", () => {
    const made = shown(tip("skill-task", "slash", "Claude Code"), null);

    expect(made?.title).toEqual([{ text: t("tipSkillTaskTitle") }]);
    expect(made?.example).toEqual({
      label: fill("tipsWriteIn", "Claude Code"),
      command: "/tisty-task",
      say: t("tipSkillTaskSay"),
      line: `/tisty-task ${t("tipSkillTaskSay")}`,
      hint: parted(t("tipsHint"), { code: "/tisty-task" }),
    });
    expect(made?.how).toEqual([
      parted(t("tipSkillTaskHow1"), { code: "/tisty-task" }),
      parted(t("tipSkillTaskHow2"), { code: "/tisty-task" }),
      parted(t("tipSkillTaskHow3"), { code: "/tisty-task" }),
    ]);
    expect(made?.go).toBeUndefined();
  });

  it("follows the way the agent calls a skill", () => {
    expect(shown(tip("skill-define", "dollar"), null)?.example?.line).toBe(
      `$tisty-define ${t("tipSkillDefineSay")}`,
    );
    expect(shown(tip("skill-daily", "at"), null)?.example?.command).toBe("@tisty-daily");
  });

  it("says the skill in words when the agent has no shortcut, and asks for it differently", () => {
    const made = shown(tip("skill-daily", "said", "Cursor"), null);

    expect(made?.example?.label).toBe(fill("tipsSayTo", "Cursor"));
    expect(made?.example?.command).toBe("Use the tisty-daily skill.");
    expect(made?.example?.line).toBe(`Use the tisty-daily skill. ${t("tipSkillDailySay")}`);
    expect(made?.example?.hint).toEqual([{ text: t("tipsHintSaid") }]);
  });

  it("calls the agent by a generic name when none is known", () => {
    const made = shown(tip("skill-task", "said", null), null);

    expect(made?.example?.label).toBe(fill("tipsSayTo", t("tipsYourAgent")));
  });

  it("sends the third step of the idea tip to the plan skill", () => {
    const made = shown(tip("skill-idea", "slash"), null);

    expect(made?.how).toHaveLength(3);
    expect(made?.how[0]).toEqual(parted(t("tipSkillIdeaHow1"), { code: "/tisty-idea" }));
    expect(made?.how[1]).toEqual(parted(t("tipSkillIdeaHow2"), { code: "/tisty-idea" }));
    expect(made?.how[2]).toEqual(parted(t("tipSkillIdeaHow3"), { code: "/tisty-define" }));
  });

  it("sends the third step of the idea tip to the plan skill in the way of the agent", () => {
    expect(shown(tip("skill-idea", "dollar"), null)?.how[2]).toContainEqual({
      code: "$tisty-define",
    });
    expect(shown(tip("skill-idea", "said"), null)?.how[2]).toContainEqual({
      code: "«Use the tisty-define skill»",
    });
  });

  it("says the steps of every skill tip in words, with no full stop, when the agent has no shortcut", () => {
    for (const [id, skill] of [
      ["skill-task", "tisty-task"],
      ["skill-define", "tisty-define"],
      ["skill-idea", "tisty-idea"],
      ["skill-daily", "tisty-daily"],
      ["skill-bug", "tisty-bug"],
      ["skill-report", "tisty-report"],
    ]) {
      const made = shown(tip(id, "said", null), null);
      expect(made?.how[0], id).toContainEqual({ code: `«Use the ${skill} skill»` });
      expect(made?.example?.command, id).toBe(`Use the ${skill} skill.`);
    }
  });

  it("says the steps in words in Spanish too, keeping the full stop in the example box", () => {
    adopt("es");

    const made = shown(tip("skill-idea", "said", null), null);

    expect(made?.how[0]).toContainEqual({ code: "«Usa la skill tisty-idea»" });
    expect(made?.how[2]).toContainEqual({ code: "«Usa la skill tisty-define»" });
    expect(made?.example?.command).toBe("Usa la skill tisty-idea.");
  });

  it("keeps every other skill tip on its own skill in the first step", () => {
    for (const [id, skill] of [
      ["skill-task", "tisty-task"],
      ["skill-define", "tisty-define"],
      ["skill-daily", "tisty-daily"],
    ]) {
      const last = shown(tip(id), null)?.how[0];
      expect(last, id).toContainEqual({ code: `/${skill}` });
    }
  });

  it("shows the quick capture with the keys the person has", () => {
    const made = shown(tip("quick-capture"), "Ctrl+Shift+T");

    expect(made?.title).toEqual(parted(t("tipQuickTitle"), { keys: ["Ctrl", "Shift", "T"] }));
    expect(made?.example).toEqual({
      label: t("tipsTypeLead"),
      say: t("tipQuickSay"),
      line: t("tipQuickSay"),
    });
    expect(made?.how).toEqual([]);
    expect(made?.go).toEqual({ label: t("tipQuickGo"), to: "notices" });
  });

  it("shows no quick capture when there is no shortcut to tell", () => {
    expect(shown(tip("quick-capture"), null)).toBeNull();
    expect(shown(tip("quick-capture"), "")).toBeNull();
  });

  it("shows the palette with its own shortcut and steps", () => {
    const made = shown(tip("palette"), null);
    const keys = { keys: keysOf(shortcut("P")) };

    expect(made?.title).toEqual(parted(t("tipPaletteTitle"), keys));
    expect(made?.how).toEqual([
      parted(t("tipPaletteHow1"), keys),
      parted(t("tipPaletteHow2"), keys),
      parted(t("tipPaletteHow3"), keys),
    ]);
    expect(made?.example).toBeUndefined();
    expect(made?.go).toBeUndefined();
  });

  it("shows a natural writing tip with an example to type and no steps", () => {
    const made = shown(tip("natural"), null);

    expect(made?.example).toEqual({
      label: t("tipsTypeLead"),
      say: t("tipNaturalSay"),
      line: t("tipNaturalSay"),
    });
    expect(made?.how).toEqual([]);
    expect(made?.go).toBeUndefined();
  });

  it("shows the earlier tip with its three steps", () => {
    const made = shown(tip("earlier"), null);

    expect(made?.how).toHaveLength(3);
    expect(made?.example).toBeUndefined();
  });

  it.skipIf(!BRAINSTY_PLUGIN)("sends the brainsty tip to Brainsty", () => {
    const made = shown(tip("brainsty"), null);

    expect(made?.go).toEqual({ label: t("tipBrainstyGo"), to: "brainsty" });
    expect(made?.example).toBeUndefined();
  });

  it("says its words in the language adopted", () => {
    adopt("es");

    const made = shown(tip("skill-task"), null);

    expect(made?.body).toBe(tipsEs.tipSkillTaskBody);
    expect(made?.body).not.toBe(tipsEn.tipSkillTaskBody);
  });
});

describe("the words of the tips", () => {
  it("have the same keys in English and Spanish, none empty", () => {
    expect(Object.keys(tipsEs)).toEqual(Object.keys(tipsEn));
    for (const side of [tipsEn, tipsEs]) {
      for (const [key, said] of Object.entries(side)) {
        expect(said.trim().length, key).toBeGreaterThan(0);
      }
    }
  });

  it("keep a {{name}} in both languages wherever one has it", () => {
    for (const key of Object.keys(tipsEn) as (keyof typeof tipsEn)[]) {
      expect(tipsEs[key].includes("{{name}}"), key).toBe(tipsEn[key].includes("{{name}}"));
    }
  });
});
