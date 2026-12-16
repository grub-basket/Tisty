import { renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { type PageReach, pageReach, useSheetReach } from "../ui/editorReach";

const reachOf = (name: string): PageReach =>
  ({ formattable: true, limited: false, name }) as unknown as PageReach;

const shownSheet = (reach: PageReach) => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  return renderHook(() =>
    useSheetReach({ current: frame.contentWindow }, { current: () => reach }),
  );
};

describe("the page the palette and the bar reach", () => {
  afterEach(() => {
    for (const frame of document.querySelectorAll("iframe")) frame.remove();
    (document.activeElement as HTMLElement | null)?.blur?.();
  });

  it("is the only sheet shown, though nothing has touched it yet", () => {
    const one = reachOf("one");
    const { unmount } = shownSheet(one);
    expect(pageReach()).toBe(one);
    unmount();
  });

  it("is none of two sheets shown while neither holds the keys nor was touched", () => {
    const first = shownSheet(reachOf("first"));
    const second = shownSheet(reachOf("second"));
    expect(pageReach()).toBeNull();
    first.unmount();
    second.unmount();
  });

  it("is the sheet that holds the keys when two are shown", () => {
    const first = shownSheet(reachOf("first"));
    const held = reachOf("held");
    const second = shownSheet(held);
    (document.querySelectorAll("iframe")[1] as HTMLIFrameElement).focus();
    expect(pageReach()).toBe(held);
    first.unmount();
    second.unmount();
  });
});
