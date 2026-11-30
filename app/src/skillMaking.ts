import { invoke } from "@tauri-apps/api/core";
import { AGENTS_CHANGED } from "./agentsSync";
import { stored } from "./stored";

export type Whom = "global" | "claude" | "codex";

export const WHOM: readonly Whom[] = ["global", "claude", "codex"];

export interface PlanRow {
  folder: string;
  readers: string[];
  change: "+" | "=" | "-";
}

export interface Short {
  name: string;
  file: string;
  readers: string[];
}

const NAME = /^[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?$/;

export const skillNameFits = (name: string): boolean => NAME.test(name);

export const whomOfLevel = (level: string): Whom =>
  level === "global" || level === "claude" ? level : "codex";

const changed = () => window.dispatchEvent(new Event(AGENTS_CHANGED));

export const skillPlan = (name: string, from: string | null, to: Whom): Promise<PlanRow[]> =>
  invoke("agents_skill_plan", { name, from, to });

export const skillNew = async (
  name: string,
  about: string,
  level: Whom,
  here: boolean,
): Promise<{ id: string; title: string }> => {
  const made = await invoke<{ id: string; title: string }>("agents_skill_new", {
    name,
    about,
    level,
    here,
  });
  changed();
  return made;
};

export const skillWhom = async (file: string, level: Whom): Promise<void> => {
  await invoke("agents_skill_whom", { file, level });
  changed();
};

export const skillsShort = (): Promise<Short[]> => invoke("agents_skills_short");

export const skillsToAll = async (files: readonly string[]): Promise<void> => {
  await invoke("agents_skills_to_all", { files });
  changed();
};

export const shortLeft = stored<string[]>("tisty.agents.shortLeft", (said) =>
  Array.isArray(said) ? said.filter((one) => typeof one === "string") : [],
);
