import { call } from "./bridge";

const held = new Map<string, string>();

// Read once before the view draws, so it starts as the person left it; each change goes back to Tisty.
export async function recalled(keys: readonly string[]): Promise<void> {
  await Promise.all(
    keys.map((key) =>
      call("store.get", { key }).then(
        ({ value }) => {
          if (typeof value === "string") held.set(key, value);
        },
        () => undefined,
      ),
    ),
  );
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
