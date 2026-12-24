import { made } from "../../sdk/draw.ts";

export const button = (
  words: string,
  press: () => void,
  said: { readonly className?: string } = {},
): HTMLButtonElement => made("button", { type: "button", onclick: press, ...said }, words);

/** A `data-` with no value, there only while it is so. */
export function flag(one: HTMLElement, name: string, on: boolean): void {
  if (on) one.dataset[name] = "";
  else delete one.dataset[name];
}

// A word chosen with Enter on a Mac comes once composed, and only this old code tells it.
export const isComposed = (event: KeyboardEvent): boolean =>
  event.isComposing || event.keyCode === 229;
