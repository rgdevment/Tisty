import { type RefObject, useEffect } from "react";

export const REACHABLE =
  'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), summary, [tabindex]:not([tabindex="-1"])';

export const tabbedInside = (box: HTMLElement, backwards: boolean): HTMLElement | null => {
  const inside = Array.from(box.querySelectorAll<HTMLElement>(REACHABLE));
  if (inside.length === 0) return null;
  const first = backwards ? inside[inside.length - 1] : inside[0];
  const at = box.ownerDocument.activeElement;
  if (!at || at === box || !box.contains(at)) return first;
  const ahead = backwards ? Node.DOCUMENT_POSITION_PRECEDING : Node.DOCUMENT_POSITION_FOLLOWING;
  return inside.some((one) => at.compareDocumentPosition(one) & ahead) ? null : first;
};

// What sits over the window takes the focus in, keeps it inside and gives it back when it shuts.
export const useHeldFocus = (
  box: RefObject<HTMLElement | null>,
  first?: RefObject<HTMLElement | null>,
) => {
  const opening = () => first?.current ?? box.current?.querySelector<HTMLElement>(REACHABLE);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the focus is taken once, when it opens
  useEffect(() => {
    const came = document.activeElement as HTMLElement | null;
    // A long dialog whose first button sits at its end still opens at its title.
    opening()?.focus({ preventScroll: true });
    return () => came?.focus?.();
  }, [box]);

  const wrapped = (event: React.KeyboardEvent) => {
    if (event.key !== "Tab" || !box.current) return;
    const next = tabbedInside(box.current, event.shiftKey);
    if (!next) return;
    event.preventDefault();
    next.focus();
  };

  const held = (event: React.FocusEvent) => {
    const to = event.relatedTarget as HTMLElement | null;
    // Another dialog opened over this one keeps the focus it takes.
    if (event.currentTarget.contains(to) || to?.closest("[role=dialog]")) return;
    if (document.activeElement !== document.body) return;
    // WebKit gives a pressed button no focus, so taking it back must not roll the button from under the pointer.
    opening()?.focus({ preventScroll: true });
  };

  return { wrapped, held };
};
