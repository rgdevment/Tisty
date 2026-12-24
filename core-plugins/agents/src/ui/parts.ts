import { each, made, place, say } from "../../sdk/draw.ts";
import { glyph, type Icon } from "./icons.ts";

export type Tone = "amber" | "red";

/**
 * Says anew in it what is only read. When it comes out the same, what is there stays, with what the person has selected and
 * how far down they are.
 */
export function readOnly(into: Element, inside: readonly (Node | string)[]): void {
  const next = into.cloneNode(false) as Element;
  next.append(...inside);
  if (!into.isEqualNode(next)) into.replaceChildren(...next.childNodes);
}

/** A part that is not always there: gone, it forgets what it knew. */
export function sometimes<T, D>(make: () => (now: T) => D): (now: T | null) => D | null {
  const draw = each<T, D, []>(() => "", make);
  return (now) => draw(now === null ? [] : [now])[0] ?? null;
}

export const line = (words: string, className = ""): HTMLParagraphElement =>
  made("p", { className }, words);

interface Pressed {
  readonly label: string;
  readonly disabled?: boolean;
  readonly expanded?: boolean;
}

export interface Button {
  readonly one: HTMLButtonElement;
  draw(now: Pressed): HTMLButtonElement;
}

/** A button with its words, as one of those in a row or as a link inside a line. */
export function button(kind: "action" | "link", onclick: () => void, icon?: Icon): Button {
  const label = made("span");
  const drawing = icon ? [glyph(icon, 13)] : [];
  const one = made("button", { type: "button", className: kind, onclick }, ...drawing, label);
  return {
    one,
    draw({ label: words, disabled = false, expanded }) {
      say(label, words);
      one.disabled = disabled;
      if (expanded !== undefined) one.ariaExpanded = String(expanded);
      return one;
    },
  };
}

/** What could not be read and why, said as it comes, with the way to read it again. */
export function unread(className: string, retry: () => void) {
  const [what, why] = [made("p"), made("p")];
  const again = button("action", retry, "refresh");
  const one = made("div", { role: "alert" });
  let waited = false;
  return (
    said: { readonly what?: string; readonly why: string },
    busy: boolean,
    label: string,
  ): HTMLElement => {
    one.className = className;
    say(what, said.what ?? "");
    // The same reason a second time is written anew, or whoever hears the page would not know it failed again.
    if (waited && !busy) why.textContent = said.why;
    else say(why, said.why);
    waited = busy;
    place(one, [said.what ? what : null, why, again.draw({ label, disabled: busy })]);
    return one;
  };
}

export interface Told {
  readonly label: string;
  readonly value: string;
  readonly tone?: Tone;
  readonly small?: boolean;
  /** Whether what it opened goes on right below, as part of it. */
  readonly opened?: boolean;
}

/** One line of the card: what it is about, what is said of it, and what can be done there. */
export function fact(): (told: Told, ...more: readonly (Element | null)[]) => HTMLElement {
  const label = made("dt");
  const value = made("span");
  const says = made("dd", {}, value);
  const one = made("div", {}, label, says);
  return (told, ...more) => {
    say(label, told.label);
    say(value, told.value);
    value.className = told.tone ?? "";
    one.className = `fact${told.small ? " small" : ""}${told.opened ? " opened" : ""}`;
    place(says, [value, ...more]);
    return one;
  };
}

export const chips = (names: readonly string[]): HTMLElement[] =>
  names.map((name) => made("span", { className: "chip" }, name));
