import type { DocCard, UiOpenArgs } from "tisty-api";
import { call, Refused } from "../../sdk/bridge.ts";
import type { Named } from "../core/marks.ts";

export async function everyDoc(): Promise<readonly DocCard[]> {
  const found: DocCard[] = [];
  let after: string | null = null;
  do {
    const { items, next }: { items: readonly DocCard[]; next: string | null } = await call(
      "docs.list",
      after === null ? {} : { after },
    );
    found.push(...items);
    after = next;
  } while (after !== null);
  return found;
}

export async function taskNamed(id: string): Promise<Named> {
  try {
    const { title } = await call("tasks.get", { id });
    return { title };
  } catch (why) {
    return why instanceof Refused && why.why === "missing" ? "gone" : "unread";
  }
}

export const openThere = (at: UiOpenArgs): void => void call("ui.open", at).catch(() => undefined);
