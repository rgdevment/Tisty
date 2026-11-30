import { addExtras, type Outcome } from "./agentsMending";
import { markOffered, takesHooks } from "./agentsOffered";
import { type TistySkills, tistySkills } from "./agentsSync";
import { agentState, agentTurn, seenAgents, type Wired, wireAgent } from "./core";
import { connectedByPlugin } from "./hookBringers";
import { fill, t } from "./locales";
import { saidPlainly } from "./refusal";

export interface Joined {
  name: string;
  said: string;
  warn: boolean;
}

export const ready = (one: Wired) =>
  !one.place &&
  !one.wired &&
  !one.byPlugin &&
  !one.astray &&
  !one.apart &&
  !one.unread &&
  !one.byHand &&
  !one.maybe;

export const teachable = (skills: TistySkills | null): boolean =>
  !!skills && !skills.on && skills.skills.length > 0 && skills.landing.length > 0;

const failedSaid = (told: Outcome): string =>
  (told.failed ?? []).map(({ what, why }) => (what ? `${what}: ${why}` : why)).join(" ");

const trusted = (one: Pick<Wired, "id">) => one.id.endsWith("codex");

export function joinedSaid(one: Wired, told: Outcome | undefined): Joined {
  if (told?.failed?.length) return { name: one.name, said: failedSaid(told), warn: true };
  if (told && !told.wrote && told.done)
    return { name: one.name, said: fill("welcomeAgentsOnWith", told.done), warn: false };
  if (told?.wrote && trusted(one))
    return { name: one.name, said: t("welcomeAgentsTrust"), warn: true };
  return { name: one.name, said: t("welcomeAgentsOn"), warn: false };
}

async function wired(all: readonly Wired[]): Promise<{ joined: Wired[]; failed: Joined[] }> {
  const joined: Wired[] = [];
  const failed: Joined[] = [];
  for (const one of all) {
    try {
      await wireAgent(one.id);
      joined.push(one);
    } catch (e) {
      failed.push(
        connectedByPlugin(e)
          ? { name: one.name, said: t("welcomeAgentsByPlugin"), warn: false }
          : { name: one.name, said: saidPlainly(e), warn: true },
      );
    }
  }
  return { joined, failed };
}

export async function turnOnAgents(): Promise<Joined[]> {
  const door = await agentState();
  if (!door.on) await agentTurn(true);
  const seen = await seenAgents();
  const { joined, failed } = await wired(seen.filter(ready));
  if (joined.length === 0) return failed;
  markOffered(joined.map((one) => one.id));
  const now = await seenAgents().catch(() => seen);
  const hooks = now.filter((one) => joined.some((it) => it.id === one.id) && takesHooks(one));
  const skills = await tistySkills().catch(() => null);
  const told = await addExtras(hooks, teachable(skills));
  const lines = joined.map((one) =>
    joinedSaid(
      one,
      told.find((it) => it.id === one.id),
    ),
  );
  const taught = told.filter((one) => !joined.some((it) => it.id === one.id) && one.failed);
  return [
    ...lines,
    ...failed,
    ...taught.map((one) => ({ name: one.name, said: failedSaid(one), warn: true })),
  ];
}
