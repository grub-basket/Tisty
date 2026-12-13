import { edited as editing, type Hosted } from "tisty-editor/edit";
import { docFromHtml, docFromText } from "../core";
import { t } from "../locales";
import { refused, tableEditNear } from "../tables";
import { pastedAs } from "./pagePasting";

// The window holds the editor: its words are Tisty's, and its tables and pasted text go to the core.
export const HOST: Hosted = {
  say: t,
  tableEditNear: (body, at, ...edits) =>
    tableEditNear(body, at, ...edits).catch((why) => {
      throw refused(why);
    }),
  fromHtml: docFromHtml,
  fromText: docFromText,
  pasted: (data, how) => pastedAs(data, { fromHtml: docFromHtml, fromText: docFromText }, how),
};

type Rest<T> = T extends (host: Hosted, ...rest: infer R) => unknown ? R : never;

export const edited = (...rest: Rest<typeof editing>) => editing(HOST, ...rest);
