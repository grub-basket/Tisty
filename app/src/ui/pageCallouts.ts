import { CALLOUT_KINDS, type CalloutKind } from "tisty-editor/read";
import { t } from "../locales";
import type { Anchor } from "./dressing";
import { elementOf } from "./pageNodes";

export const calloutIn = (one: Element): CalloutKind | null => {
  const kind = one.matches("blockquote[data-callout]") ? one.getAttribute("data-callout") : null;
  return CALLOUT_KINDS.find((known) => known === kind) ?? null;
};

const CALLOUT = ".page > blockquote[data-callout]";

export const calloutChipped = (page: Document, asked: (top: Element, at: Anchor) => void) => {
  const chip = page.createElement("button");
  chip.type = "button";
  chip.className = "page-callout";
  chip.textContent = "▾";
  chip.title = t("calloutMenu");
  chip.setAttribute("aria-label", t("calloutMenu"));
  chip.setAttribute("aria-haspopup", "menu");
  chip.hidden = true;
  page.body.append(chip);
  const view = page.defaultView;
  const zoom = () => Number.parseFloat(page.documentElement.style.zoom || "1") || 1;
  let pointed: Element | null = null;
  let caretIn: Element | null = null;
  let shown: Element | null = null;

  const topOf = (node: Node | null) => {
    const top = elementOf(node)?.closest(CALLOUT) ?? null;
    return top && calloutIn(top) ? top : null;
  };

  const placed = () => {
    shown = pointed?.isConnected ? pointed : caretIn?.isConnected ? caretIn : null;
    if (!shown) {
      if (!chip.hidden) chip.hidden = true;
      return;
    }
    chip.hidden = false;
    const box = shown.getBoundingClientRect();
    chip.style.top = `${(box.top + (view?.scrollY ?? 0)) / zoom() + 6}px`;
    // The window and the boxes are measured zoomed, the chip's own width is not.
    const widest = (view?.innerWidth ?? box.right) - chip.offsetWidth * zoom() - 4;
    const left = Math.min(box.right + 6, widest);
    chip.style.left = `${(left + (view?.scrollX ?? 0)) / zoom()}px`;
  };

  const moved = (event: MouseEvent) => {
    if (event.target === chip) return;
    const top = topOf(event.target as Node);
    if (top === pointed) return;
    pointed = top;
    placed();
  };
  const chose = () => {
    caretIn = topOf(page.getSelection()?.anchorNode ?? null);
    placed();
  };
  const left = () => {
    pointed = null;
    placed();
  };

  chip.addEventListener("mousedown", (event) => event.preventDefault());
  chip.addEventListener("click", () => {
    if (!shown) return;
    const box = chip.getBoundingClientRect();
    const frame = view?.frameElement?.getBoundingClientRect();
    const [x, y] = [frame?.left ?? 0, frame?.top ?? 0];
    asked(shown, {
      x: x + box.left,
      y: y + box.bottom + 4,
      top: y + box.top,
      right: x + box.right,
    });
  });
  page.addEventListener("mousemove", moved);
  page.addEventListener("selectionchange", chose);
  page.addEventListener("scroll", placed, true);
  // A new text size moves every block under a chip that stays where it was.
  view?.addEventListener("resize", placed);
  page.documentElement.addEventListener("mouseleave", left);

  return {
    stop: () => {
      page.removeEventListener("mousemove", moved);
      page.removeEventListener("selectionchange", chose);
      page.removeEventListener("scroll", placed, true);
      view?.removeEventListener("resize", placed);
      page.documentElement.removeEventListener("mouseleave", left);
      chip.remove();
    },
  };
};
