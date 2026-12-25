import { BridgeRefusal } from "./bridge";
import { GESTURE } from "./lacking";

/** Said to a call that needed the person's hand behind it and had none left. */
export const handless = () =>
  new BridgeRefusal("denied", {
    data: { lacks: { by: "person", permission: GESTURE, ask: "now" } },
  });

export const GESTURE_MS = 1_000;
// The gesture and the call it allows come through two ports, and WebKit was seen to hand over the call 15 ms sooner.
export const ON_ITS_WAY_MS = 100;

export type Claim = () => boolean;

export interface Hand {
  // Asked for as a call comes in, so what Tisty takes to look before it spends the gesture does not count.
  claim(): Promise<Claim | undefined>;
  // A yes brings one more question, and never a copy or a window: the person agreed to what they read, not to those.
  claimToAsk(): Promise<Claim | undefined>;
  agreed(): void;
  refused(): void;
}

export interface Gesture extends Hand {
  made(): void;
  recent(): boolean;
}

interface Act {
  readonly at: number;
  spent: boolean;
}

export function oneGesture(lasts = GESTURE_MS): Gesture {
  let last: Act | undefined;
  let yes: Act | undefined;
  const waiting = new Set<() => void>();
  const act = (): Act => ({ at: performance.now(), spent: false });
  const fresh = (one?: Act) => one !== undefined && performance.now() - one.at < lasts;
  const held = (...acts: (Act | undefined)[]): Claim | undefined => {
    const one = acts.find((each) => fresh(each) && !each?.spent);
    if (!one) return undefined;
    return () => {
      const good = !one.spent;
      one.spent = true;
      return good;
    };
  };
  const next = () =>
    new Promise<void>((done) => {
      const heard = () => {
        clearTimeout(timer);
        waiting.delete(heard);
        done();
      };
      const timer = setTimeout(heard, ON_ITS_WAY_MS);
      waiting.add(heard);
    });
  return {
    made() {
      last = act();
      for (const one of waiting) one();
    },
    agreed() {
      yes = act();
    },
    refused() {
      for (const one of [last, yes]) if (one) one.spent = true;
    },
    recent: () => fresh(last) || fresh(yes),
    async claim() {
      const now = held(last);
      if (now) return now;
      await next();
      return held(last);
    },
    async claimToAsk() {
      const now = held(yes, last);
      if (now) return now;
      await next();
      return held(yes, last);
    },
  };
}

export function handWhile(here: () => boolean, hand: Hand): Hand {
  const stillHere = async (claim: Hand["claim"]) => {
    const one = here() ? await claim() : undefined;
    return one && (() => here() && one());
  };
  return {
    claim: () => stillHere(hand.claim),
    claimToAsk: () => stillHere(hand.claimToAsk),
    agreed: hand.agreed,
    refused: hand.refused,
  };
}

/** A command they ran in this window is their hand while it runs, and otherwise what they press in the frame. */
export function commanded(running: () => boolean, hand: Hand): Hand {
  const command = handOf(running);
  return {
    ...hand,
    claim: async () => (await command.claim()) ?? hand.claim(),
    claimToAsk: async () => (await command.claimToAsk()) ?? hand.claimToAsk(),
  };
}

// A command the person ran is their hand for as long as it runs, however many things it asks.
export function handOf(running: () => boolean): Hand {
  const claim = async () => (running() ? running : undefined);
  return { claim, claimToAsk: claim, agreed: () => undefined, refused: () => undefined };
}
