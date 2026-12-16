import { describe, expect, it, vi } from "vitest";
import { onRecorded, recorded, turnOf, turnsAnew, unheard } from "../ui/pageWriter";

describe("a step kept by the page", () => {
  it("is heard for a plain step", () => {
    const hear = vi.fn();
    const stop = onRecorded(hear);
    const turns = turnsAnew();
    recorded(turns, { ...turnOf("", "a"), typed: 0 });
    expect(hear).toHaveBeenCalledTimes(1);
    expect(hear).toHaveBeenCalledWith(turns);
    stop();
  });

  it("is heard when it joins the step before it", () => {
    const turns = turnsAnew();
    recorded(turns, { from: 0, removed: "", added: "a", at: 0, typed: 0 });
    const hear = vi.fn();
    const stop = onRecorded(hear);
    recorded(turns, { from: 1, removed: "", added: "b", at: 1, typed: 100 });
    expect(turns.undone).toHaveLength(1);
    expect(hear).toHaveBeenCalledTimes(1);
    stop();
  });

  it("is heard once for a key the page turned into something else", () => {
    const hear = vi.fn();
    const stop = onRecorded(hear);
    const turns = turnsAnew();
    recorded(turns, { from: 0, removed: "", added: "- ", at: 0, typed: 0 }, "", {
      text: " ",
      at: 1,
    });
    expect(turns.undone).toHaveLength(2);
    expect(hear).toHaveBeenCalledTimes(1);
    stop();
  });

  it("is no longer heard once the listener leaves", () => {
    const hear = vi.fn();
    const stop = onRecorded(hear);
    stop();
    recorded(turnsAnew(), { from: 0, removed: "", added: "a", at: 0 });
    expect(hear).not.toHaveBeenCalled();
  });

  it("is not heard when kept for what was written elsewhere", () => {
    const hear = vi.fn();
    const stop = onRecorded(hear);
    unheard(() => recorded(turnsAnew(), turnOf("a\n\nb", "")));
    expect(hear).not.toHaveBeenCalled();
    stop();
  });
});
