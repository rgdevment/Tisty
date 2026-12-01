import { SKILLED, takesHooks } from "./agentsOffered";
import type { TistySkills } from "./agentsSync";
import type { Agent, Wired } from "./core";
import { type Need, needOf } from "./wiredHooks";

export interface HookLine {
  readonly id: string;
  readonly name: string;
  readonly on: boolean;
}

export const tistyHookLines = (agents: readonly Wired[] | null): HookLine[] =>
  (agents ?? [])
    .filter((one) => one.wired && !!one.hooks)
    .map((one) => ({
      id: one.id,
      name: one.name,
      on: !!(one.hooks?.on || one.hooks?.plugged),
    }));

export type Dot = "on" | "asks" | "off";

export interface OwnSkills {
  readonly on: boolean;
  readonly adds: boolean;
}

export interface OwnHooks {
  readonly lines: HookLine[];
  readonly adds: Wired[];
  readonly muted: boolean;
}

export interface Asking {
  readonly id: string;
  readonly name: string;
  readonly need: Need;
}

export interface Own {
  readonly skills: OwnSkills | null;
  readonly hooks: OwnHooks | null;
  readonly asking: Asking[];
  readonly dot: Dot;
}

interface Seen {
  agent: Agent | null | undefined;
  agents: readonly Wired[] | null;
  skills: TistySkills | null | undefined;
}

const here = (agents: readonly Wired[] | null) =>
  (agents ?? []).filter((one) => one.wired && !one.astray && !one.place);

function skillsOf(agents: readonly Wired[], skills: TistySkills | null | undefined) {
  if (!skills || skills.skills.length === 0) return null;
  const wanted = agents.filter((one) => one.id in SKILLED);
  const plugged =
    wanted.length > 0 && wanted.every((one) => skills.plugged.includes(SKILLED[one.id]));
  const on = skills.on || plugged;
  if (!on && skills.landing.length === 0) return null;
  return { on, adds: !on && skills.landing.length > 0 };
}

function hooksOf(agents: readonly Wired[], agent: Agent | null | undefined): OwnHooks | null {
  const lines = tistyHookLines(agents);
  if (lines.length === 0) return null;
  const muted = agent?.hooks === false;
  const held = muted || agent?.on === false;
  const adds = held
    ? []
    : agents.filter(
        (one) => takesHooks(one) && !one.hooks?.pluginUnknown && !one.hooks?.stray?.length,
      );
  return { lines, adds, muted };
}

const askingOf = (agents: readonly Wired[] | null): Asking[] =>
  (agents ?? []).flatMap((one) => {
    const need = one.place ? undefined : needOf(one);
    return need ? [{ id: one.id, name: one.name, need }] : [];
  });

export const hooksOn = (hooks: OwnHooks | null): number =>
  hooks && !hooks.muted ? hooks.lines.filter((one) => one.on).length : 0;

const dotOf = (skills: OwnSkills | null, hooks: OwnHooks | null, asking: Asking[]): Dot => {
  if (asking.length > 0) return "asks";
  return skills?.on || hooksOn(hooks) > 0 ? "on" : "off";
};

export function ownOf({ agent, agents, skills }: Seen): Own {
  const joined = here(agents);
  const taught = skillsOf(joined, skills);
  const hooks = hooksOf(joined, agent);
  const asking = askingOf(agents);
  return { skills: taught, hooks, asking, dot: dotOf(taught, hooks, asking) };
}

export const shown = (own: Own): boolean =>
  own.skills !== null || own.hooks !== null || own.asking.length > 0;

export const adds = (own: Own): boolean =>
  (own.skills?.adds ?? false) || (own.hooks?.adds.length ?? 0) > 0;
