import type { Answer } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { askPerson, oneAtATime } from "./asking";
import type { Methods, Waiting } from "./bridge";
import { type Hand, handless } from "./gesture";
import { called } from "./methods";
import { saidEnough, saidNo, saidYes } from "./noes";

export const IMPORT_METHOD = "agents.openImport";

interface Ended {
  readonly answer: Answer;
  readonly brought: number;
}

const DECLINED: Ended = { answer: "declined", brought: 0 };

async function imported(
  plugin: OpenPlugin,
  hand: Hand,
  args: unknown,
  signal: AbortSignal | undefined,
  waiting: Waiting,
): Promise<Ended> {
  const claim = await hand.claimToAsk();
  if (!claim) throw handless();
  if (saidEnough(plugin)) return DECLINED;
  await called(plugin.id, IMPORT_METHOD, args, signal);
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw handless();
  let many = 0;
  let tried = false;
  const asked = {
    kind: "import",
    plugin: plugin.name,
    from: plugin,
    brought: (more: number) => {
      tried = true;
      many += more;
    },
  } as const;
  await waiting(askPerson(asked, async () => undefined, signal));
  // What came in stays in, however the dialog closed.
  if (many > 0) {
    saidYes(plugin);
    hand.agreed();
    return { answer: "done", brought: many };
  }
  if (!signal?.aborted) {
    saidNo(plugin, []);
    hand.refused();
  }
  return tried ? { ...DECLINED, answer: "failed" } : DECLINED;
}

export const importsAgents = (plugin: OpenPlugin, hand: Hand): Methods => ({
  [IMPORT_METHOD]: {
    permission: "agents.import",
    patient: true,
    run: (args, signal, waiting = (asked) => asked) =>
      oneAtATime(plugin.id, () => imported(plugin, hand, args, signal, waiting)),
  },
});
