import { BridgeRefusal } from "./bridge";

export const argued = <K extends string>(
  args: unknown,
  known: readonly K[],
): Partial<Record<K, unknown>> => {
  if (args === null || args === undefined) return {};
  const fine =
    typeof args === "object" &&
    !Array.isArray(args) &&
    Object.keys(args).every((one) => known.includes(one as K));
  if (!fine) throw new BridgeRefusal("invalid");
  return args as Partial<Record<K, unknown>>;
};
