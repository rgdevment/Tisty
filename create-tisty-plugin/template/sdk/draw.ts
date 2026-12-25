// What an element takes as a property. The rest is an attribute, or is written on the element once made.
type Said<T> = Partial<Omit<T, "children" | "style" | "dataset" | "form" | "list">>;

/** An element with its properties and what goes inside: `made("button", { type: "button", onclick }, words)`. */
export function made<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  said: Said<HTMLElementTagNameMap[K]> = {},
  ...inside: readonly (Node | string)[]
): HTMLElementTagNameMap[K] {
  const one = document.createElement(tag);
  // Its options go in first, or a list to choose from would not take its value.
  one.append(...inside);
  const all = Object.entries(said).filter(([, value]) => value !== undefined);
  // The value goes last: it is cut to the kind and the limits there are when it is written.
  all.sort(([a], [b]) => Number(a === "value") - Number(b === "value"));
  return Object.assign(one, Object.fromEntries(all));
}

/** A field to look for something. What is written there stays as it is: elsewhere, macOS mends it. */
export function searchField(said: Said<HTMLInputElement> = {}): HTMLInputElement {
  const one = made("input", { type: "search", ...said });
  one.setAttribute("autocorrect", "off");
  one.setAttribute("autocapitalize", "off");
  one.setAttribute("spellcheck", "false");
  return one;
}

/** A piece of a picture, by the attributes of SVG: `drawn("svg", { viewBox: "0 0 24 24" }, drawn("path", { d }))`. */
export function drawn<K extends keyof SVGElementTagNameMap>(
  tag: K,
  said: Readonly<Record<string, string>> = {},
  ...inside: readonly Node[]
): SVGElementTagNameMap[K] {
  const one = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [name, value] of Object.entries(said)) one.setAttribute(name, value);
  one.append(...inside);
  return one;
}

/** An icon, from the `d` of each line and whatever else `drawn` made: `icon("M20 6 9 17l-5-5")`. It is as tall as the words. */
export const icon = (...pieces: readonly (string | SVGElement)[]): SVGSVGElement =>
  drawn(
    "svg",
    { viewBox: "0 0 24 24", "aria-hidden": "true", class: "glyph" },
    ...pieces.map((one) => (typeof one === "string" ? drawn("path", { d: one }) : one)),
  );

/** Says these words in it, and touches nothing when it says them already. */
export function say(one: Element, words: string): void {
  if (one.textContent !== words) one.textContent = words;
}

/** Names what shows no words, as a button with only an icon: under the pointer, and for who hears the page. */
export function name(one: HTMLElement, words: string): void {
  one.title = words;
  one.ariaLabel = words;
}

/**
 * What draws each one of a list, kept by its key while it is in the list: `each((task) => task.id, row)`. `make` makes its
 * elements once and gives back what draws them, which is told the one of now and whatever else is given.
 */
export function each<T, D, More extends readonly unknown[]>(
  keyOf: (one: T) => string,
  make: (one: T) => (one: T, ...more: More) => D,
): (all: readonly T[], ...more: More) => D[] {
  let kept = new Map<string, (one: T, ...more: More) => D>();
  return (all, ...more) => {
    const now: typeof kept = new Map();
    const drawings = all.map((one) => {
      const key = keyOf(one);
      const draw = kept.get(key) ?? make(one);
      now.set(key, draw);
      return draw(one, ...more);
    });
    kept = now;
    return drawings;
  };
}

let placing = false;

/** Whether the focus is leaving because `place` takes or moves what holds it, and not because the person left. */
export const isPlacing = (): boolean => placing;

/**
 * Leaves in it these elements alone, in this order. The one that holds the focus stays still while the rest moves around it,
 * or gets it back when it comes from elsewhere, so nobody loses the place where they were writing.
 */
export function place(into: Element, wanted: readonly (Element | null)[]): void {
  const around = placing;
  placing = true;
  try {
    arrange(into, wanted);
  } finally {
    placing = around;
  }
}

function arrange(into: Element, wanted: readonly (Element | null)[]): void {
  const all = wanted.filter((one) => one !== null);
  const stays = new Set(all);
  for (const one of [...into.childNodes]) if (!stays.has(one as Element)) one.remove();
  const here = all.filter((one) => one.parentNode === into);
  const focused = document.activeElement;
  const still = here.find((one) => one.contains(focused)) ?? here[0];
  const from = still ? all.indexOf(still) : 0;
  let beside = still ?? all[0];
  if (!beside) return;
  if (!still) into.append(beside);
  for (const one of all.slice(from + 1)) {
    if (beside.nextElementSibling !== one) beside.after(one);
    beside = one;
  }
  beside = all[from] ?? beside;
  for (const one of all.slice(0, from).reverse()) {
    if (beside.previousElementSibling !== one) beside.before(one);
    beside = one;
  }
  if (
    focused instanceof HTMLElement &&
    focused !== document.activeElement &&
    into.contains(focused)
  ) {
    focused.focus({ preventScroll: true });
  }
}
