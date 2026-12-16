import type { RefObject } from "react";
import { pressed } from "tisty-editor/edit";
import { platform } from "tisty-platform";
import { learnedWord, menuPasted, spelledWord } from "../core";
import { fill, t } from "../locales";
import { copiedWords } from "./copying";
import { embedGone } from "./embeds";
import type { Choice } from "./Menu";
import { PASTE_PLAIN } from "./macKeys";
import type { MenuShown } from "./menuShown";
import { calloutIn } from "./pageCallouts";
import { pageChoices, pasteHeard, walkedBy } from "./pageMenu";
import type { PageWriting } from "./pageWriting";
import type { Menued } from "./quickly";
import { spelledAgain } from "./spelledAgain";

interface Needs {
  pageWriter: RefObject<{ hands: PageWriting } | null>;
  shown: RefObject<Window | null>;
  menuAsked: RefObject<number>;
  showing: RefObject<string>;
  latest: RefObject<string>;
  limited: boolean;
  offered: (page: Document | undefined, picture: number | null) => Choice[];
  rewritten: (next: string) => void;
  lost: (notice: string) => void;
  blockMenu: (at: { x: number; y: number }, slash: boolean) => void;
  shownOn: (asked: MenuShown) => void;
}

export const pageMenuOf = (needs: Needs) => async (at: { x: number; y: number }, asked: Menued) => {
  const { pageWriter, shown, menuAsked, showing, latest, rewritten, lost, blockMenu } = needs;
  const liveWriter = (opened: PageWriting) => pageWriter.current?.hands ?? opened;
  const writer = pageWriter.current?.hands;
  // The menu takes the focus, and with it the selection, so what it carries is held as it opens.
  const held = writer?.choiceHeld() ?? null;
  const resume = held ? null : writer?.held();
  const page = shown.current?.document;
  const back = () => shown.current?.focus();
  const { word, block } = asked;
  const tongue = page?.documentElement.lang || document.documentElement.lang;
  const asking = ++menuAsked.current;
  const spelled = writer && word ? await spelledWord(word.said, tongue) : null;
  // A later right-click, or a page put away, while the speller answered leaves this menu unasked.
  if (asking !== menuAsked.current || pageWriter.current?.hands !== writer) return;
  const choices: Choice[] = [...needs.offered(page, asked.picture)];
  const embed = asked.embed;
  const gone =
    embed && showing.current === latest.current ? embedGone(latest.current, embed) : null;
  if (writer && gone)
    choices.push({
      key: "pictureDrop",
      label: t(embed?.matches("img") ? "pictureDrop" : "cardRemove"),
      danger: true,
      apart: true,
      onPick: () => {
        const now = latest.current;
        if (now === showing.current) rewritten(now.slice(0, gone.from) + now.slice(gone.to));
        back();
      },
    });
  const carried = (then: () => void) => () =>
    held && void copiedWords(held.words, held.shown).then(then);
  const offered = writer
    ? pageChoices(
        {
          words: held?.words ?? null,
          cuttable: Boolean(held?.cut),
          said: word?.said ?? null,
          spelled,
          formattable: writer.formattable(),
          limited: needs.limited,
          block: block !== null,
          callout: block ? calloutIn(block.element) : null,
          pasting: true,
          pasteByKeys: platform.abilities.pasteByKeys,
        },
        {
          guessed: (guess) => {
            back();
            const now = latest.current;
            if (!word || now.slice(...word.at) !== word.said) return;
            rewritten(now.slice(0, word.at[0]) + guess + now.slice(word.at[1]));
            liveWriter(writer).placeAt(word.at[0] + guess.length);
          },
          learned: () => {
            back();
            if (!word) return;
            const sheet = page?.querySelector<HTMLElement>(".page");
            void learnedWord(word.said, tongue).then((kept) => kept && spelledAgain(sheet));
          },
          ...walkedBy(back, () => pageWriter.current?.hands),
          cut: carried(() => {
            if (liveWriter(writer) === writer) held?.cut?.();
            back();
          }),
          copy: carried(back),
          paste: (plain) => {
            back();
            const sheet = shown.current?.document.querySelector<HTMLElement>(".page");
            sheet?.focus({ preventScroll: true });
            resume?.();
            const byKeys = () => lost(fill("pasteByKeys", pressed(plain ? PASTE_PLAIN : "V")));
            if (!sheet || sheet.ownerDocument.activeElement !== sheet) return byKeys();
            if (plain) liveWriter(writer).plainNext();
            void pasteHeard(sheet, menuPasted(plain)).then((heard) => heard || byKeys());
          },
          format: (mark, close) => {
            back();
            liveWriter(writer).format(mark, close);
          },
          insert: () => blockMenu(at, false),
          blockActed: (act) => {
            back();
            if (block) liveWriter(writer).unitActed(block.element, act);
          },
        },
      )
    : [];
  const [first, ...rest] = offered;
  if (first) choices.push({ ...first, apart: choices.length > 0 }, ...rest);
  if (choices.length > 0) needs.shownOn({ ...at, choices });
};
