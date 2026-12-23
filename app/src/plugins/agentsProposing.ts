import type { OpenPlugin } from "tisty-api";
import { pluginAgentsWrite } from "../api/plugins";
import { type AgentsAsked, askPerson, LeftOut, oneAtATime } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import type { Hand } from "./gesture";
import { called } from "./methods";
import { saidEnough, saidNo, saidNoTo, saidYes } from "./noes";

export const AGENTS_WRITES = [
  "agents.setHere",
  "agents.addLead",
  "agents.createRule",
  "agents.copyRule",
  "agents.createSkill",
  "agents.moveSkill",
] as const;

type Method = (typeof AGENTS_WRITES)[number];

const MAKES: readonly Method[] = ["agents.createRule", "agents.copyRule", "agents.createSkill"];

type Looked =
  | { readonly kind: "settled" }
  | ({ readonly ticket: string; readonly print: string } & Omit<AgentsAsked, "plugin">);

interface Ended {
  readonly answer: "done" | "declined";
  readonly id?: string | null;
}

// Rust hands what would change to the window alone: the plugin learns how it ended and the id of what was made.
async function changed(
  plugin: OpenPlugin,
  hand: Hand,
  method: Method,
  args: unknown,
  signal: AbortSignal | undefined,
  waiting: Waiting,
): Promise<Ended> {
  const ended = (answer: Ended["answer"], id: string | null = null): Ended =>
    MAKES.includes(method) ? { answer, id } : { answer };
  const claim = await hand.claimToAsk();
  if (!claim) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return ended("declined");
  const looked = (await called(plugin.id, method, args, signal)) as Looked;
  if (looked.kind === "settled") return ended("done");
  const { ticket, print, ...shown } = looked;
  if (saidNoTo(plugin.id, print)) return ended("declined");
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw new BridgeRefusal("denied");
  let done: { id: string | null } | undefined;
  let failed = false;
  const write = async () => {
    const written = await pluginAgentsWrite(plugin.id, ticket).catch((problem) => {
      failed = true;
      throw problem;
    });
    done = { id: written.id };
    if (written.left.length > 0) throw new LeftOut(written.left);
  };
  await waiting(askPerson({ ...shown, plugin: plugin.name, from: plugin }, write, signal));
  if (done) {
    saidYes(plugin.id);
    hand.agreed();
    return ended("done", done.id);
  }
  if (!signal?.aborted) {
    saidNo(plugin.id, print, failed);
    hand.refused();
  }
  return ended("declined");
}

export function writesAgents(plugin: OpenPlugin, hand: Hand): Methods {
  const methods: Record<string, Methods[string]> = {};
  for (const method of AGENTS_WRITES)
    methods[method] = {
      permission: "agents.write",
      patient: true,
      run: (args, signal, waiting = (asked) => asked) =>
        oneAtATime(plugin.id, () => changed(plugin, hand, method, args, signal, waiting)),
    };
  return methods;
}
