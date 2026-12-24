import type { SkillMeter } from "tisty-api";

const KEPT = "_-.:@";
const AT_MOST = 128;

const keyOf = (said: string): string =>
  [...said.trim().replace(/^\/+/, "")]
    .filter((one) => /[A-Za-z0-9]/.test(one) || KEPT.includes(one))
    .slice(0, AT_MOST)
    .join("")
    .toLowerCase();

export const meterFor = (all: readonly SkillMeter[], name: string): SkillMeter | undefined => {
  const wanted = keyOf(name);
  return wanted ? all.find((one) => keyOf(one.name) === wanted) : undefined;
};
