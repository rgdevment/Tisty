import { useEffect, useSyncExternalStore } from "react";
import { AGENTS_CHANGED } from "./agentsSync";
import type { SkillMeter } from "./api/agentShapes";
import { agentSkillMeters, agentSkillUse, agentSkillUseSet } from "./api/linkedFiles";
import { lookSkillUse } from "./hookMeter";

export type { SkillMeter } from "./api/agentShapes";
export interface Measured {
  readonly on: boolean | null;
  readonly meters: readonly SkillMeter[];
}

// Off still answers every skill with no use, so only the switch says whether to show it.
let measured: Measured = { on: null, meters: [] };
let asking: Promise<void> | null = null;
let written = 0;
const told = new Set<() => void>();

const tell = (now: Measured) => {
  measured = now;
  for (const one of told) one();
};

// A read begun before a write would bring the old switch back, so it is dropped and read again.
export const lookSkillMeters = (): Promise<void> => {
  if (asking) return asking;
  const since = written;
  asking = Promise.all([agentSkillUse(), agentSkillMeters()])
    .then(([on, meters]) => {
      if (since === written)
        tell({ on: on !== false, meters: Array.isArray(meters) ? meters : [] });
    })
    .catch(() => undefined)
    .finally(() => {
      asking = null;
      if (since !== written) void lookSkillMeters();
    });
  return asking;
};

export const measureSkills = async (on: boolean): Promise<void> => {
  await agentSkillUseSet(on);
  written += 1;
  tell({ ...measured, on });
  void lookSkillUse(on);
  window.dispatchEvent(new Event(AGENTS_CHANGED));
};

const subscribe = (change: () => void) => {
  told.add(change);
  return () => {
    told.delete(change);
  };
};

export function useSkillMeters(): Measured {
  const now = useSyncExternalStore(subscribe, () => measured);
  useEffect(() => {
    const again = () => void lookSkillMeters();
    again();
    window.addEventListener(AGENTS_CHANGED, again);
    window.addEventListener("focus", again);
    return () => {
      window.removeEventListener(AGENTS_CHANGED, again);
      window.removeEventListener("focus", again);
    };
  }, []);
  return now;
}

export const useMeasuring = (): boolean | null => useSkillMeters().on;

const KEPT = "_-.:@";
const AT_MOST = 128;

export const skillKey = (said: string): string =>
  [...said.trim().replace(/^\/+/, "")]
    .filter((one) => /[A-Za-z0-9]/.test(one) || KEPT.includes(one))
    .slice(0, AT_MOST)
    .join("")
    .toLowerCase();

export const meterFor = (meters: readonly SkillMeter[], name: string): SkillMeter | undefined => {
  const wanted = skillKey(name.split("/")[0] ?? name);
  return wanted ? meters.find((one) => skillKey(one.skill) === wanted) : undefined;
};

// Where an agent's use goes unseen, no use is no proof the skill is idle.
export const unused = (meter: SkillMeter): boolean =>
  meter.uses === 0 && meter.unseenIn.length === 0;
