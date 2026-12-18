import type { Refusal } from "./refusal";

export type { TableEdit } from "tisty-editor/edit";
export {
  type TableWritten,
  tableCanon,
  tableEdit,
  tableEditNear,
  tableOrder,
  tableWritten,
} from "./api/documents";

export type TableRefused = "moved" | "beyond" | "unknownType" | "lastColumn";

/** A refusal from the core, in the words the window shows. */
export const refused = (why: unknown): Refusal => ({
  code:
    why === "moved"
      ? "tableRefusedMoved"
      : why === "lastColumn"
        ? "tableRefusedLastColumn"
        : "tableRefused",
});
