import { createContext, useContext } from "react";
import type { Draw } from "./exporting";
import { dictionaryOf, type Say, sayIn } from "./words";

export interface Hands {
  readonly say: Say;
  readonly draw: Draw;
  readonly copy: (text: string) => Promise<void>;
  readonly looks: Looks;
}

export interface Looks {
  readonly button: string;
}

const Handed = createContext<Hands>({
  say: sayIn(dictionaryOf("en")),
  draw: () => Promise.resolve(null),
  copy: () => Promise.resolve(),
  looks: { button: "" },
});

export const HandsGiven = Handed.Provider;
export const useHands = (): Hands => useContext(Handed);
export const useSay = (): Say => useContext(Handed).say;
