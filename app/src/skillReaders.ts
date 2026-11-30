import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { AGENTS_CHANGED } from "./agentsSync";

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "notNow";
  clashes: string[];
}

export const skillReaders = (): Promise<SkillReader[]> => invoke("agents_skill_readers");

export const letReader = async (id: string, yes: boolean): Promise<SkillReader[]> => {
  const readers = await invoke<SkillReader[]>("agents_skill_reader_let", { id, yes });
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return readers;
};

export const keepTheirs = async (at: string, keep: boolean): Promise<void> => {
  await invoke("agents_skill_theirs", { at, keep });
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
