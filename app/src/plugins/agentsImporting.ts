import type { OpenPlugin } from "../api/pluginOpened";
import { askPerson, oneAtATime } from "./asking";
import { BridgeRefusal, type Methods, type Waiting } from "./bridge";
import type { Hand } from "./gesture";
import { called } from "./methods";
import { saidEnough, saidNo, saidYes } from "./noes";

export const IMPORT_METHOD = "agents.openImport";

interface Ended {
  readonly answer: "done" | "declined";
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
  if (!claim) throw new BridgeRefusal("denied");
  if (saidEnough(plugin.id)) return DECLINED;
  await called(plugin.id, IMPORT_METHOD, args, signal);
  // A command may have ended while Rust looked, or the gesture gone to another call.
  if (!claim()) throw new BridgeRefusal("denied");
  let many = 0;
  const asked = {
    kind: "import",
    plugin: plugin.name,
    from: plugin,
    brought: (more: number) => {
      many += more;
    },
  } as const;
  await waiting(askPerson(asked, async () => undefined, signal));
  // What came in stays in, however the dialog closed.
  if (many > 0) {
    saidYes(plugin.id);
    hand.agreed();
    return { answer: "done", brought: many };
  }
  if (!signal?.aborted) {
    saidNo(plugin.id, []);
    hand.refused();
  }
  return DECLINED;
}

export const importsAgents = (plugin: OpenPlugin, hand: Hand): Methods => ({
  [IMPORT_METHOD]: {
    permission: "agents.import",
    patient: true,
    run: (args, signal, waiting = (asked) => asked) =>
      oneAtATime(plugin.id, () => imported(plugin, hand, args, signal, waiting)),
  },
});
