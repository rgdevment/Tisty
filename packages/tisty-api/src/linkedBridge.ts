import type { TistyMethods } from "./contract";

export type LinkedMethods = Pick<
  TistyMethods,
  "linked.ask" | "linked.check" | "linked.get" | "linked.list" | "linked.propose" | "linked.resolve"
>;
