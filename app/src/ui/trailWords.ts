import type { Page } from "../core";
import { cadence, whenLabel } from "../format";
import type { RecordKind, RecordStage } from "../layered";
import { fill, t, told } from "../locales";
import { said } from "../quadrants";
import { recordStageWord } from "./layerWords";

export function glyph(page: Page): string {
  switch (page.chapter) {
    case "born":
      return "◦";
    case "dated":
    case "bounded":
      return "⚑";
    case "placed":
      return "⊞";
    case "filed":
      return "▤";
    case "tagged":
      return "◈";
    case "cadenced":
      return "↻";
    case "described":
    case "wrote":
    case "rewrote":
    case "sectionwritten":
    case "stepwritten":
      return "✎";
    case "sectionadded":
    case "sectionrenamed":
    case "sectionremoved":
      return "§";
    case "joined":
    case "loosened":
    case "partjoined":
    case "partloosened":
      return "⊟";
    case "planned":
    case "unplanned":
    case "reworded":
      return "▫";
    case "ticked":
      return "✓";
    case "stepdropped":
      return "⊘";
    case "stepundropped":
      return "↺";
    case "recorded":
      return page.kind === "pr" ? "⇡" : "◇";
    case "unrecorded":
      return "⨯";
    case "restaged":
      return RESTAGED[page.stage];
    case "marked":
      return page.on ? "!" : "·";
    case "said":
      return "◆";
    case "unticked":
    case "unsaid":
      return "▫";
    case "closed":
      return "▣";
    case "dropped":
      return "⨯";
    case "reopened":
    case "reopenasked":
      return "⊕";
    case "leftclosed":
      return "▣";
    case "opened":
    case "shut":
    case "saiddone":
    case "saidnotdoing":
      return "◆";
    case "withdrew":
      return "▫";
    default:
      return "·";
  }
}

export function phrase(page: Page, named: (id?: string | null) => string | undefined): string {
  switch (page.chapter) {
    case "born":
      return fill("trailBorn", page.title);
    case "retitled":
      return fill("trailRetitled", page.to);
    case "dated":
      return page.to ? fill("trailDated", whenLabel(page.to)) : t("trailUndated");
    case "bounded":
      if (!page.to) return t("trailUnbounded");
      return page.from
        ? fill("trailRebounded", whenLabel(page.to))
        : fill("trailBounded", whenLabel(page.to));
    case "placed":
      return fill("trailPlaced", said(page.to));
    case "filed":
      return page.to ? fill("trailFiled", named(page.to) ?? "") : t("trailUnfiled");
    case "tagged":
      return page.added.length
        ? fill("trailTagged", page.added.map((one) => `#${one}`).join(" "))
        : fill("trailUntagged", page.gone.map((one) => `#${one}`).join(" "));
    case "cadenced":
      return page.to ? fill("trailCadenced", cadence(page.to)) : t("trailUncadenced");
    case "described":
      return page.emptied ? t("trailUndescribed") : t("trailDescribed");
    case "wrote":
      return t("trailWrote");
    case "rewrote":
      return page.body.trim() ? t("trailRewrote") : t("trailErased");
    case "planned":
      return fill("trailPlanned", page.text);
    case "ticked":
      return fill("trailTicked", page.text);
    case "unticked":
      return fill("trailUnticked", page.text);
    case "said":
      return fill("trailSaid", page.text);
    case "unsaid":
      return fill("trailUnsaid", page.text);
    case "reworded":
      return fill("trailReworded", page.to);
    case "unplanned":
      return fill("trailUnplanned", page.text);
    case "stepdropped":
      return fill("trailStepDropped", page.text, page.why);
    case "stepundropped":
      return fill("trailStepUndropped", page.text);
    case "recorded":
      return told(RECORDED[page.kind], { name: page.title, other: recordStageWord(page.stage) });
    case "unrecorded":
      return fill("trailUnrecorded", page.title);
    case "restaged":
      return fill("trailRestaged", page.title, recordStageWord(page.stage));
    case "marked":
      return fill(page.on ? "trailMarked" : "trailUnmarked", page.text);
    case "sectionadded":
      return fill("trailSectionAdded", page.section);
    case "sectionrenamed":
      return fill("trailSectionRenamed", page.from, page.to);
    case "sectionremoved":
      return fill("trailSectionRemoved", page.section);
    case "sectionwritten":
      return fill("trailSectionWritten", page.section);
    case "stepwritten":
      return fill("trailStepWritten", page.text);
    case "joined":
      return fill("trailJoined", page.title);
    case "loosened":
      return fill("trailLoosened", page.title);
    case "partjoined":
      return fill("trailPartJoined", page.title);
    case "partloosened":
      return fill("trailPartLoosened", page.title);
    case "closed":
      return t("trailClosed");
    case "dropped":
      return t("trailDropped");
    case "reopened":
      return t("trailReopened");
    case "reopenasked":
      return t("trailReopenAsked");
    case "leftclosed":
      return t("trailLeftClosed");
    case "handedtoperson":
      return t("trailHandedToPerson");
    case "handedtoagent":
      return t("trailHandedToAgent");
    case "ownerasked":
      return t("trailOwnerAsked");
    case "keptmine":
      return t("trailKeptMine");
    case "converted":
      return page.to === "story"
        ? t("trailKeptStory")
        : page.to === "trace"
          ? t("trailReadTrace")
          : t("trailReadByItself");
    case "opened":
      return t("trailOpened");
    case "shut":
      return t("trailShut");
    case "saiddone":
      return t("trailSaidDone");
    case "saidnotdoing":
      return t("trailSaidNotDoing");
    case "withdrew":
      return t("trailWithdrew");
    default:
      return unreadable(page);
  }
}

function unreadable(page: never): string {
  void page;
  return "";
}

// A note rewritten or taken back since lives only in the log, so the trail is where its words still read.
export function plainly(body: string): string {
  return untagged(
    body
      // The log is never rewritten, so what was written before Tisty had its own words still says it the old way.
      .replace(/<span[^>]*data-ico="([a-z0-9-]+)"[^>]*>[\s\S]*?<\/span>/g, ":$1:")
      .replace(/::([a-z0-9-]+)(?: [a-z]+)?::/g, ":$1:")
      .replace(/!?\[((?:\\.|[^\]\\])*)\]\((?:<[^>]*>|[^)]*)\)/g, (_, label: string) =>
        label.replace(/\\([[\]\\])/g, "$1"),
      )
      .replace(/<(https?:\/\/[^>\s]+)>/g, "$1"),
  ).trim();
}

// Tags are taken out until none is left, so one hidden inside another never comes back whole.
function untagged(text: string): string {
  let before: string;
  let after = text;
  do {
    before = after;
    after = before.replace(/<[^>]+>/g, "");
  } while (after !== before);
  return after;
}

const RECORDED = {
  pr: "trailRecordedPr",
  issue: "trailRecordedIssue",
  pending: "trailRecordedPending",
} as const satisfies Record<RecordKind, string>;

const RESTAGED: Record<RecordStage, string> = {
  open: "⇡",
  failed: "⊗",
  fixed: "↺",
  merged: "⇡",
  solved: "✓",
  discarded: "⊘",
};
