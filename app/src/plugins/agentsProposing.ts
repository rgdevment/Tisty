import type { Answer } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import {
  type AgentsWritten,
  type FormMade,
  type FormSaved,
  pluginAgentsEntry,
  pluginAgentsForm,
  pluginAgentsHook,
  pluginAgentsWrite,
} from "../api/plugins";
import {
  type AgentsAsked,
  type Asked,
  askPerson,
  type EntryAsked,
  type FormAsked,
  type HookAsked,
  LEAVES_OUT,
  LeftOut,
  oneAtATime,
} from "./asking";
import type { Methods, Waiting } from "./bridge";
import { type Hand, handless } from "./gesture";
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

export const AGENTS_HOOKS = ["agents.createHook", "agents.setHook"] as const;
export const AGENTS_ENTRIES = ["agents.setHookEntry"] as const;

type Method =
  | (typeof AGENTS_WRITES)[number]
  | (typeof AGENTS_HOOKS)[number]
  | (typeof AGENTS_ENTRIES)[number];
type Yes = (id: string, ticket: string, marked: readonly string[]) => Promise<AgentsWritten>;
type Shown<T> = T extends { readonly plugin: string } ? Omit<T, "plugin"> : never;

const MAKES: readonly Method[] = [
  "agents.createRule",
  "agents.copyRule",
  "agents.createSkill",
  "agents.createHook",
];

type Looked =
  | { readonly kind: "settled" }
  | ({ readonly kind: "form"; readonly ticket: string } & Pick<FormAsked, "makes" | "told">)
  | ({ readonly ticket: string; readonly print: string } & Shown<
      AgentsAsked | HookAsked | EntryAsked
    >);

interface Ended {
  readonly answer: Answer;
  readonly id?: string | null;
}

// Rust hands what would change to the window alone: the plugin learns how it ended and the id of what was made.
async function changed(
  plugin: OpenPlugin,
  hand: Hand,
  method: Method,
  yes: Yes,
  args: unknown,
  signal: AbortSignal | undefined,
  waiting: Waiting,
): Promise<Ended> {
  const ended = (answer: Ended["answer"], id: string | null = null): Ended =>
    MAKES.includes(method) ? { answer, id } : { answer };
  const claim = await hand.claimToAsk();
  if (!claim) throw handless();
  if (saidEnough(plugin)) return ended("declined");
  const looked = (await called(plugin.id, method, args, signal)) as Looked;
  if (looked.kind === "settled") return ended("done");
  let failed = false;
  const failing = (problem: unknown): never => {
    failed = true;
    throw problem;
  };
  if (looked.kind === "form") {
    if (!claim()) throw handless();
    const { ticket, makes, told } = looked;
    let made: FormMade | undefined;
    const save = async (saved: FormSaved) => {
      made = await pluginAgentsForm(plugin.id, ticket, saved).catch(failing);
      return made;
    };
    const form = { kind: "form", plugin: plugin.name, from: plugin, makes, told, save } as Asked;
    await waiting(askPerson(form, async () => undefined, signal));
    if (made) {
      saidYes(plugin);
      hand.agreed();
      return ended("done", made.told ? made.id : null);
    }
    if (!signal?.aborted) {
      saidNo(plugin, []);
      hand.refused();
    }
    return ended(failed ? "failed" : "declined");
  }
  const { ticket, print, ...shown } = looked;
  if (saidNoTo(plugin, print)) return ended("declined");
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw handless();
  let done: { id: string | null } | undefined;
  const write = async (marked: readonly string[]) => {
    const written = await yes(plugin.id, ticket, marked).catch(failing);
    done = { id: written.id };
    if (written.left.length > 0) throw new LeftOut(written.left);
  };
  await waiting(askPerson({ ...shown, plugin: plugin.name, from: plugin }, write, signal));
  if (done) {
    saidYes(plugin);
    hand.agreed();
    return ended("done", done.id);
  }
  if (!signal?.aborted) {
    saidNo(plugin, print, failed);
    hand.refused();
  }
  return ended(failed ? "failed" : "declined");
}

function proposed(
  plugin: OpenPlugin,
  hand: Hand,
  names: readonly Method[],
  permission: string,
  yes: Yes,
): Methods {
  const methods: Record<string, Methods[string]> = {};
  for (const method of names)
    methods[method] = {
      permission,
      patient: true,
      run: (args, signal, waiting = (asked) => asked) =>
        oneAtATime(plugin.id, () => changed(plugin, hand, method, yes, args, signal, waiting)),
    };
  return methods;
}

export const writesAgents = (plugin: OpenPlugin, hand: Hand): Methods =>
  proposed(plugin, hand, AGENTS_WRITES, "agents.write", (id, ticket) =>
    pluginAgentsWrite(id, ticket),
  );

export const writesHooks = (plugin: OpenPlugin, hand: Hand): Methods => ({
  ...proposed(plugin, hand, AGENTS_HOOKS, "agents.hooks", (id, ticket, marked) =>
    pluginAgentsHook(id, ticket, !marked.includes(LEAVES_OUT)),
  ),
  ...proposed(plugin, hand, AGENTS_ENTRIES, "agents.hooks", (id, ticket) =>
    pluginAgentsEntry(id, ticket),
  ),
});
