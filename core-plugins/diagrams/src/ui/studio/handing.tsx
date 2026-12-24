import { createContext, type FormEvent, useContext, useEffect } from "react";
import type { Draw } from "./exporting";
import { dictionaryOf, type Say, sayIn } from "./words";

export interface Hands {
  readonly say: Say;
  readonly draw: Draw;
  readonly copy: (text: string) => Promise<void>;
  /** Told whether a field holds words the diagram does not have yet. */
  readonly onTyping: (typing: boolean) => void;
  readonly looks: Looks;
}

export interface Looks {
  readonly button: string;
}

const Handed = createContext<Hands>({
  say: sayIn(dictionaryOf("en")),
  draw: () => Promise.resolve(null),
  copy: () => Promise.resolve(),
  onTyping: () => {},
  looks: { button: "" },
});

export const HandsGiven = Handed.Provider;
export const useHands = (): Hands => useContext(Handed);
export const useSay = (): Say => useContext(Handed).say;

/** Hears a field that gives its words to the diagram only once it is left. `given` is what the diagram has of it. */
export function useTyping(given: string | undefined): (event: FormEvent<HTMLInputElement>) => void {
  const { onTyping } = useHands();
  useEffect(() => () => onTyping(false), [onTyping, given]);
  return ({ currentTarget: field }) => onTyping(field.value !== field.defaultValue);
}
