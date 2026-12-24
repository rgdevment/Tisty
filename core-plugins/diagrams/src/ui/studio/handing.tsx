import { createContext, type FormEvent, type KeyboardEvent, useContext, useEffect } from "react";
import type { Draw } from "./exporting";
import { letterOf, modKey } from "./macKeys";
import { dictionaryOf, type Say, sayIn } from "./words";

/** What the app the studio lives in hands it: its words, Mermaid's drawing, the clipboard and its looks. */
export interface Hands {
  readonly say: Say;
  readonly draw: Draw;
  readonly copy: (text: string) => Promise<void>;
  /** Told whether a field holds words the diagram does not have yet. */
  readonly onTyping: (typing: boolean) => void;
  // The app's own classes, so the studio's buttons look like the rest of it.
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

/** Leaves the field on the key that saves, which goes on to the window with the words already in the diagram. */
export function leftToSave(event: KeyboardEvent<HTMLInputElement>): boolean {
  if (!modKey(event) || letterOf(event) !== "s") return false;
  event.currentTarget.blur();
  return true;
}
