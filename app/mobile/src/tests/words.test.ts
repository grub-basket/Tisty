import { afterEach, describe, expect, it, vi } from "vitest";
import { refusalOf } from "../bridge";
import { plainly, t } from "../words";

describe("plainly", () => {
  afterEach(() => vi.restoreAllMocks());

  it("says a refusal the desktop knows in the person's language, with its name", () => {
    expect(plainly({ code: "syncNeeds", name: "1.60" })).toBe(t("syncNeeds", "1.60"));
    expect(plainly({ code: "notATaskId" })).toBe(t("notATaskId"));
  });

  it("reads a refusal the shell flattened to «code: name»", () => {
    expect(plainly(refusalOf("cannotRead: attachments/plano.pdf"))).toBe(
      t("cannotRead", "attachments/plano.pdf"),
    );
  });

  it("never shows the shell's own English sentence", () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const said = plainly(refusalOf("this phone has no cloud yet"));
    expect(said).toBe(t("mobileFailed"));
    expect(said).not.toContain("cloud yet");
  });

  it("does not take a sentence cut at its colon for a code", () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    const said = plainly(refusalOf("the server does not guard its writes: Err(Lost)"));
    expect(said).toBe(t("mobileFailed"));
  });

  it("falls back for a code no dictionary has", () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    expect(plainly({ code: "boom", name: "x" })).toBe(t("mobileFailed"));
  });
});
