import { afterEach, describe, expect, it } from "vitest";
import { changeOf } from "../ui/pageEdits";
import { lockedOut } from "../ui/pageLocked";

const TASK = "## Pasos\n\n- [ ] uno\n\n## Notas\n<!-- Lo que anotas -->\n\nalgo\n";

const MOVED = "## Notas\n<!-- Lo que anotas -->\n\nalgo\n\n## Pasos\n\n- [ ] uno\n";

const refused = (now: string) => lockedOut(document, TASK, changeOf(TASK, now));

const as = (...looks: string[]) => document.documentElement.classList.add(...looks);

afterEach(() => document.documentElement.classList.remove("untitled", "shaping"));

describe("the words a task's page keeps around its section names", () => {
  it("lets a document change as it is asked", () => {
    expect(refused("x\n")).toBe(false);
  });

  it("refuses, while sections are edited, taking a step or words outside a name", () => {
    as("untitled", "shaping");
    expect(refused(TASK.replace("- [ ] uno\n\n", ""))).toBe(true);
    expect(refused(TASK.replace("\n\n## Notas", "## Notas"))).toBe(true);
  });

  it("lets, while sections are edited, a name and a hint change and a section move whole", () => {
    as("untitled", "shaping");
    expect(refused(TASK.replace("Pasos", "Riesgos"))).toBe(false);
    expect(refused(TASK.replace("Lo que anotas", "Lo que queda"))).toBe(false);
    expect(refused(MOVED)).toBe(false);
    expect(refused(`${TASK}\n## Nueva\n`)).toBe(false);
  });

  it("refuses, outside shaping, words typed over names and the words around them", () => {
    as("untitled");
    expect(refused("## Pasos\n\n- [ ] x\n")).toBe(true);
  });

  it("lets, outside shaping, a name go alone, a step change and a section move", () => {
    as("untitled");
    expect(refused(TASK.replace("## Notas\n", ""))).toBe(false);
    expect(refused(TASK.replace("uno", "dos"))).toBe(false);
    expect(refused(MOVED)).toBe(false);
  });
});

describe("what a task's page reads as a hint", () => {
  const withHint = (hint: string) => `## Notas\n${hint}\n\nalgo\n`;
  const hintChanged = (hint: string) => {
    const before = withHint(hint);
    return lockedOut(document, before, changeOf(before, before.replace(hint, "x")));
  };

  it("lets a hint be changed while sections are edited and refuses what is not one", () => {
    as("untitled", "shaping");
    expect(hintChanged("<!-- Lo que haces -->")).toBe(false);
    expect(hintChanged("<!---->")).toBe(false);
    expect(hintChanged("<!-->")).toBe(true);
    expect(hintChanged("<!--->")).toBe(true);
    expect(hintChanged("<!-- a")).toBe(true);
  });

  it("does not take a line broken inside as a hint", () => {
    as("untitled", "shaping");
    expect(hintChanged("<!-- a\u2028b -->")).toBe(true);
  });

  it("reads a very long hint at once", () => {
    as("untitled", "shaping");
    expect(hintChanged(`<!-- ${"a ".repeat(100000)}-->`)).toBe(false);
  }, 2000);
});
