import { call } from "../../sdk/bridge.ts";
import { AT_FIRST, type Choice, type Choices } from "../core/choosing.ts";

// As Tisty's own view kept them in 1.60.0: only what is not as at first is held, and with this word.
const HELD: Readonly<Record<Choice, { readonly key: string; readonly other: string }>> = {
  travellers: { key: "tisty.brainstyTravellers", other: "off" },
  turning: { key: "tisty.brainstySpin", other: "off" },
  agents: { key: "tisty.brainstyAgents", other: "shown" },
  legend: { key: "tisty.brainstyLegend", other: "open" },
};
const ALL = Object.keys(HELD) as readonly Choice[];

let left: Choices = AT_FIRST;

// Read once before the view draws, so it starts as the person left it; each change goes back to Tisty.
// One at a time and only what is there: Tisty refuses a fifth call at once, and the network is being read meanwhile.
export async function recalled(): Promise<void> {
  left = AT_FIRST;
  try {
    const { items } = await call("store.list", {});
    for (const which of ALL) {
      const { key, other } = HELD[which];
      if (!items.includes(key)) continue;
      const { value } = await call("store.get", { key });
      if (value === other) left = { ...left, [which]: !AT_FIRST[which] };
    }
  } catch (error) {
    // The rest starts as new: waiting on each that fails would keep the view blank.
    console.warn("what was chosen could not be read", error);
  }
}

export const kept = (which: Choice): boolean => left[which];

/** Keeps a choice for the next time; one that could not be kept holds while the view is open. */
export const keep = (which: Choice, on: boolean): void => {
  const { key, other } = HELD[which];
  left = { ...left, [which]: on };
  const asked =
    on === AT_FIRST[which]
      ? call("store.delete", { key })
      : call("store.set", { key, value: other });
  asked.catch((error: unknown) => console.warn(`${which} could not be kept`, error));
};
