import { useEffect, useState } from "react";
import { AGENTS_CHANGED } from "./agentsSync";
import {
  agentsSkillReaderLet,
  agentsSkillTheirs,
  type SkillReader,
  skillReaders,
} from "./api/linkedFiles";

export { type SkillReader, skillReaders } from "./api/linkedFiles";

export const letReader = async (id: string, yes: boolean): Promise<SkillReader[]> => {
  const readers = await agentsSkillReaderLet(id, yes);
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return readers;
};

export const keepTheirs = async (at: string, keep: boolean): Promise<void> => {
  await agentsSkillTheirs(at, keep);
  window.dispatchEvent(new Event(AGENTS_CHANGED));
};

export function useSkillReaders(): [SkillReader[], (all: SkillReader[]) => void] {
  const [readers, setReaders] = useState<SkillReader[]>([]);
  useEffect(() => {
    let live = true;
    const look = () => {
      skillReaders()
        .then((all) => live && setReaders(all))
        .catch(() => undefined);
    };
    look();
    window.addEventListener(AGENTS_CHANGED, look);
    return () => {
      live = false;
      window.removeEventListener(AGENTS_CHANGED, look);
    };
  }, []);
  return [readers, setReaders];
}
