import { call } from "../../sdk/bridge.ts";

const held = new Map<string, string>();

// Read once before the view draws, so it starts as the person left it; each change goes back to Tisty.
// One at a time and only what is there: Tisty refuses a fifth call at once, and the network is being read meanwhile.
export async function recalled(keys: readonly string[]): Promise<void> {
  try {
    const { items } = await call("store.list", {});
    for (const key of keys.filter((one) => items.includes(one))) {
      const { value } = await call("store.get", { key });
      if (typeof value === "string") held.set(key, value);
    }
  } catch {
    // The rest starts as new: waiting on each that fails would keep the view blank.
  }
}

export const kept = (key: string): string | null => held.get(key) ?? null;

export const keep = (key: string, value: string | null) => {
  if (value === null) {
    held.delete(key);
    void call("store.delete", { key }).catch(() => undefined);
  } else {
    held.set(key, value);
    void call("store.set", { key, value }).catch(() => undefined);
  }
};
