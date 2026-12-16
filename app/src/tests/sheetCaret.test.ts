import { describe, expect, it, vi } from "vitest";
import { caretLaid, caretWished } from "../ui/sheetCaret";

const hands = () => ({ placeAt: vi.fn() }) as unknown as Parameters<typeof caretLaid>[3];

const page = () => ({ defaultView: { focus: vi.fn() } }) as unknown as Document;

describe("the caret a document was left with", () => {
  it("is laid again where it stood, within the words there are now", () => {
    const wish = { current: caretWished("a.md", 40) };
    const writer = hands();
    expect(caretLaid(wish, "a.md", page(), writer, "# A\n\nshort")).toBe(true);
    expect(writer.placeAt).toHaveBeenCalledWith(10);
    expect(wish.current).toBeNull();
  });

  it("is not laid on another document", () => {
    const wish = { current: caretWished("a.md", 3) };
    const writer = hands();
    expect(caretLaid(wish, "b.md", page(), writer, "# B")).toBe(false);
    expect(writer.placeAt).not.toHaveBeenCalled();
    expect(wish.current).not.toBeNull();
  });

  it("leaves a page with no words waiting at its title", () => {
    const wish = { current: caretWished("a.md", 0) };
    const writer = hands();
    expect(caretLaid(wish, "a.md", page(), writer, "  ")).toBe(false);
    expect(writer.placeAt).not.toHaveBeenCalled();
    expect(wish.current).toBeNull();
  });
});
