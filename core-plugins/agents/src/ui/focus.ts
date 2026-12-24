const STOPS = "button:not(:disabled), input:not(:disabled)";

const stopsIn = (one: Element) => [...one.querySelectorAll<HTMLElement>(STOPS)];

interface Held {
  readonly one: HTMLElement;
  readonly row: Element | null;
  readonly before: readonly HTMLElement[];
}

/**
 * Where the keyboard was in the card. A button that waits for an answer lets go of the focus, and may be gone once it comes:
 * the focus goes back to it, to what took its place in its row, or to what comes next. Never when the person went elsewhere.
 */
export function focusIn(into: Element) {
  let held: Held | null = null;
  const next = ({ one, row, before }: Held): HTMLElement | undefined => {
    const now = stopsIn(into);
    if (now.includes(one)) return one;
    const instead = row && now.find((each) => row.contains(each) && !before.includes(each));
    return instead || now[Math.min(before.indexOf(one), now.length - 1)];
  };
  return {
    remember() {
      const before = stopsIn(into);
      const one = before.find((each) => each === document.activeElement);
      held = one ? { one, row: one.parentElement, before } : null;
    },
    giveBack() {
      const isLost = document.activeElement === document.body && document.hasFocus();
      if (held && isLost) next(held)?.focus({ preventScroll: true });
      held = null;
    },
  };
}
