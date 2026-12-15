import { beforeEach, describe, expect, it } from "vitest";
import { foldKeys, foldsOf, foldsPut, foldsRestored, foldsWatched } from "../foldsKept";

const KEY = "tisty.folds";
const saved = () => JSON.parse(localStorage.getItem(KEY) ?? "{}");

const draw = () => {
  document.body.innerHTML =
    "<details><summary>Same</summary>a</details><details><summary>Same</summary>b<details><summary>Inner</summary>c</details></details>";
  return Array.from(document.querySelectorAll("details"));
};

beforeEach(() => {
  foldsPut("d1", []);
  foldsPut("d2", []);
  localStorage.clear();
});

describe("the folds a computer left open", () => {
  it("knows each fold by its words and by how many of the same words came first", () => {
    draw();
    expect([...foldKeys(document).keys()]).toEqual(["Same#0", "Same#1", "Inner#0"]);
  });

  it("keeps nothing for a document that has none open", () => {
    foldsPut("d1", ["Same#0"]);
    foldsPut("d1", []);
    expect(saved()).toEqual({});
    expect(foldsOf("d1")).toEqual([]);
  });

  it("opens again only the folds that were left open, in their own document", () => {
    const [first, second, inner] = draw();
    foldsPut("d1", ["Same#1", "Inner#0"]);
    foldsPut("d2", ["Same#0"]);
    foldsRestored(document, "d1");
    expect([first.open, second.open, inner.open]).toEqual([false, true, true]);
  });

  it("leaves a document with nothing kept as it was drawn", () => {
    const folds = draw();
    foldsRestored(document, "d1");
    expect(folds.some((one) => one.open)).toBe(false);
  });

  it("remembers a fold the moment it opens and forgets it when it closes", async () => {
    const [first, , inner] = draw();
    const stop = foldsWatched(document, () => "d1");
    first.open = true;
    inner.open = true;
    await new Promise((done) => setTimeout(done, 20));
    expect(saved()).toEqual({ d1: ["Same#0", "Inner#0"] });
    first.open = false;
    await new Promise((done) => setTimeout(done, 20));
    expect(saved()).toEqual({ d1: ["Inner#0"] });
    stop();
  });

  it("remembers nothing while the page names no document", async () => {
    const [first] = draw();
    const stop = foldsWatched(document, () => undefined);
    first.open = true;
    await new Promise((done) => setTimeout(done, 20));
    expect(saved()).toEqual({});
    stop();
  });

  it("forgets a remembered fold that the page no longer draws", () => {
    draw();
    foldsPut("d1", ["Same#0", "Gone#0"]);
    foldsRestored(document, "d1");
    expect(saved()).toEqual({ d1: ["Same#0"] });
  });
});
