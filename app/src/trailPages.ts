import type { DateSpec, Priority, Reading, Repeat } from "./core";
import type { RecordKind, RecordStage, StepStage } from "./layered";

export type RecordChange =
  | { field: "stage"; from: RecordStage; to: RecordStage }
  | { field: "title"; from: string; to: string }
  | { field: "step"; from?: string | null; to?: string | null }
  | {
      field: "url" | "why" | "repo" | "branch" | "commit";
      from?: string | null;
      to?: string | null;
    };

export type Chapter =
  | { chapter: "born"; title: string }
  | { chapter: "retitled"; from: string; to: string }
  | { chapter: "dated"; from?: DateSpec | null; to?: DateSpec | null }
  | { chapter: "bounded"; from?: DateSpec | null; to?: DateSpec | null }
  | { chapter: "placed"; from: Priority; to: Priority }
  | { chapter: "filed"; from?: string | null; to?: string | null }
  | { chapter: "tagged"; added: string[]; gone: string[] }
  | { chapter: "cadenced"; from?: Repeat | null; to?: Repeat | null }
  | { chapter: "described"; emptied: boolean }
  | { chapter: "wrote"; body: string }
  | { chapter: "rewrote"; body: string }
  | {
      chapter: "planned" | "ticked" | "unticked" | "said" | "unsaid" | "stepwritten";
      text: string;
    }
  | { chapter: "reworded"; from: string; to: string }
  | { chapter: "unplanned"; text: string }
  | { chapter: "stepdropped"; text: string; why: string }
  | { chapter: "stepundropped"; text: string }
  | {
      chapter: "recorded";
      kind: RecordKind;
      title: string;
      stage: RecordStage;
      url?: string;
      why?: string;
      branch?: string;
      commit?: string;
    }
  | { chapter: "unrecorded"; kind: RecordKind; title: string }
  | {
      chapter: "restaged";
      kind: RecordKind;
      title: string;
      stage: RecordStage;
      changes: RecordChange[];
    }
  | { chapter: "marked"; text: string; on: boolean }
  | { chapter: "sectionadded"; section: string }
  | { chapter: "sectionrenamed"; from: string; to: string }
  | { chapter: "sectionremoved"; section: string }
  | { chapter: "sectionwritten"; section: string }
  | { chapter: "joined"; whole: string; title: string }
  | { chapter: "loosened"; whole: string; title: string }
  | { chapter: "partjoined"; part: string; title: string }
  | { chapter: "partloosened"; part: string; title: string }
  | { chapter: "closed" }
  | { chapter: "dropped" }
  | { chapter: "reopened" }
  | { chapter: "reopenasked" }
  | { chapter: "leftclosed" }
  | { chapter: "handedtoperson" }
  | { chapter: "handedtoagent" }
  | { chapter: "ownerasked" }
  | { chapter: "keptmine" }
  | { chapter: "converted"; from?: Reading | null; to?: Reading | null }
  | { chapter: "opened" }
  | { chapter: "shut" }
  | { chapter: "saiddone" }
  | { chapter: "saidnotdoing" }
  | { chapter: "withdrew"; drop?: boolean };

export type Page = {
  n: number;
  at: string;
  by: string;
  undoing?: boolean;
  via?: string;
  step?: string;
  // A record's chapter says its own stage under the same key, and that one is what arrives.
  stage?: StepStage | RecordStage;
  record?: string;
  // When the last writing folded into this chapter landed.
  until?: string;
} & Chapter;

export interface Story {
  id: string;
  pages: Page[];
}
