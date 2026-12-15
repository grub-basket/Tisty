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
