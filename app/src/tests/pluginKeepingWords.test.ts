import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Card, Place } from "../api/pluginKeeping";
import { adopt, t } from "../locales";
import {
  canOf,
  firstPick,
  kept,
  mustPick,
  placed,
  reachSaid,
  refusedAs,
  taken,
  troubleOf,
  warnedOn,
  warningFor,
} from "../plugins/keeping";
import { saidPlainly } from "../refusal";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

beforeEach(() => adopt("en"));

const asking = (over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id: "tasks.read",
    required: true,
    class: "minimal",
    changesTisty: false,
    reach: "everything",
    chosen: null,
    within: null,
    ...over,
  };
  return { key: `${made.id} ${JSON.stringify(made.reach)}`, ...made };
};

const places: Place[] = [
  { id: "a", name: "Work" },
  { id: "b", name: "Inbox" },
];

describe("the words a plugin permission is told in", () => {
  it("says what a known permission lets a plugin do", () => {
    expect(canOf("tasks.read")).toBe("Read your tasks");
    expect(canOf("processes.run")).toBe("Run programs on this computer");
  });

  it("says it in Spanish when the language is Spanish", () => {
    adopt("es");

    expect(canOf("tasks.read")).toBe("Leer tus tareas");
  });

  it("gives the id back when it does not know the permission", () => {
    expect(canOf("brand.new")).toBe("brand.new");
  });

  it("fills a refusal with the name it was about", () => {
    expect(refusedAs("overCeiling", "processes.run")).toBe(
      "It needs a permission its origin does not allow: Run programs on this computer. It does not install.",
    );
    expect(refusedAs("lookAgain")).toBe("The folder changed since you chose it. Choose it again.");
  });

  it("falls back to the general refusal when the code is not a plugin one", () => {
    expect(refusedAs("nothingLikeIt")).toBe(saidPlainly({ code: "nothingLikeIt" }));
    expect(refusedAs("nothingLikeIt")).not.toContain("pluginNo");
  });

  it("reads the code out of a problem, or says it plainly", () => {
    expect(troubleOf({ code: "communityOff" })).toBe(t("pluginNoCommunityOff"));
    expect(troubleOf("boom")).toBe(saidPlainly("boom"));
    expect(troubleOf(undefined)).toBe(saidPlainly(undefined));
    expect(troubleOf({ code: 4 })).toBe(saidPlainly({ code: 4 }));
  });
});

describe("how far a permission reaches", () => {
  it("says nothing when it reaches everything", () => {
    expect(reachSaid(asking())).toBeUndefined();
  });

  it("lists the hosts it may call", () => {
    expect(reachSaid(asking({ reach: { hosts: ["a.com", "b.org"] } }))).toBe(
      "Only to: a.com, b.org",
    );
  });

  it("names the event it hears, or the raw name when it does not know it", () => {
    expect(reachSaid(asking({ reach: { event: "tasks" } }))).toBe("when you save tasks");
    expect(reachSaid(asking({ reach: { event: "sync" } }))).toBe("when a sync brings changes");
    expect(reachSaid(asking({ reach: { event: "weird" } }))).toBe("weird");
  });

  it("says the list or folder it suggests", () => {
    expect(reachSaid(asking({ reach: { list: "Inbox" } }))).toBe("It suggests “Inbox”.");
    expect(reachSaid(asking({ reach: { folder: "Notes" } }))).toBe("It suggests “Notes”.");
  });
});

describe("picking a place for a permission", () => {
  it("asks for a pick only when a place was chosen and the reach is not everything", () => {
    expect(mustPick(asking({ chosen: "list", reach: { list: "Inbox" } }))).toBe(true);
    expect(mustPick(asking({ chosen: "folder", reach: { folder: "Notes" } }))).toBe(true);
    expect(mustPick(asking({ chosen: "list", reach: "everything" }))).toBe(false);
    expect(mustPick(asking({ chosen: null, reach: { list: "Inbox" } }))).toBe(false);
  });

  it("matches the suggested place by name, ignoring case", () => {
    expect(firstPick(asking({ chosen: "list", reach: { list: "inbox" } }), places)).toBe("b");
    expect(firstPick(asking({ chosen: "list", reach: { list: "WORK" } }), places)).toBe("a");
  });

  it("picks nothing when the name matches no place or nothing was suggested", () => {
    expect(firstPick(asking({ chosen: "list", reach: { list: "Elsewhere" } }), places)).toBe(
      undefined,
    );
    expect(firstPick(asking({ chosen: "list", reach: "everything" }), places)).toBe(undefined);
    expect(firstPick(asking({ chosen: "list", reach: { hosts: ["a.com"] } }), places)).toBe(
      undefined,
    );
  });

  it("is placed when every permission that needs a place has one", () => {
    const needs = asking({ id: "tasks.write", chosen: "list", reach: { list: "Inbox" } });

    expect(placed([asking(), needs], { [needs.key]: "b" })).toBe(true);
    expect(placed([asking(), needs], {})).toBe(false);
    expect(placed([asking()], {})).toBe(true);
  });

  it("finds a suggested folder by the last part of its path, only when one alone matches", () => {
    const notes = asking({ id: "docs.read", chosen: "folder", reach: { folder: "Notes" } });

    expect(firstPick(notes, [{ id: "a", name: "Work / Notes" }])).toBe("a");
    expect(
      firstPick(notes, [
        { id: "a", name: "Work / Notes" },
        { id: "b", name: "Home / Notes" },
      ]),
    ).toBeUndefined();
    expect(
      firstPick(notes, [
        { id: "a", name: "Work / Notes" },
        { id: "c", name: "Notes" },
      ]),
    ).toBe("c");
  });

  it("says the diary reach in words and asks no place for it", () => {
    const diary = asking({ id: "docs.read", chosen: null, reach: "diary" });

    expect(reachSaid(diary)).toBe("Only your diary");
    expect(mustPick(diary)).toBe(false);
    expect(firstPick(diary, [{ id: "a", name: "diary" }])).toBeUndefined();
  });

  it("keeps a pick for each reach of one permission asked twice", () => {
    const work = asking({ chosen: "list", reach: { list: "Work" } });
    const home = asking({ chosen: "list", reach: { list: "Home" } });

    expect(work.key).not.toBe(home.key);
    expect(placed([work, home], { [work.key]: "a" })).toBe(false);
    expect(kept([work, home], { [work.key]: "a", [home.key]: "b" })).toEqual({
      [work.key]: "a",
      [home.key]: "b",
    });
  });

  it("keeps only the picks of permissions that choose a place", () => {
    const needs = asking({ id: "tasks.write", chosen: "list", reach: { list: "Inbox" } });
    const loose = asking({ id: "docs.read" });

    expect(kept([needs, loose], { [needs.key]: "b", [loose.key]: "x" })).toEqual({
      [needs.key]: "b",
    });
    expect(kept([needs], {})).toEqual({});
  });
});

describe("what a way of installing takes and warns about", () => {
  const card = {
    required: [asking({ id: "tasks.read" })],
    optional: [asking({ id: "docs.read", required: false })],
    warnedAll: { class: "risky", ids: ["docs.read"] },
    warnedRequired: null,
  } as unknown as Card;

  it("takes the required ones alone, or every one", () => {
    expect(taken(card, "required").map((one) => one.id)).toEqual(["tasks.read"]);
    expect(taken(card, "all").map((one) => one.id)).toEqual(["tasks.read", "docs.read"]);
  });

  it("warns by the way chosen", () => {
    expect(warnedOn(card, "all")).toEqual({ class: "risky", ids: ["docs.read"] });
    expect(warnedOn(card, "required")).toBeNull();
  });
});

describe("the warning on a single permission", () => {
  it("warns for a risky or critical one of a community plugin", () => {
    expect(warningFor(false, asking({ id: "network", class: "risky" }))).toEqual({
      class: "risky",
      ids: ["network"],
    });
    expect(warningFor(false, asking({ id: "processes.run", class: "critical" }))?.class).toBe(
      "critical",
    );
  });

  it("does not warn for an official plugin", () => {
    expect(warningFor(true, asking({ class: "critical" }))).toBeNull();
  });

  it("does not warn for a minimal or medium permission", () => {
    expect(warningFor(false, asking({ class: "minimal" }))).toBeNull();
    expect(warningFor(false, asking({ class: "medium" }))).toBeNull();
  });
});
