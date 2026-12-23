import type { Choice } from "./exports";

const EDGE = 8;

// What opens a menu may lie outside the page, where a second press of it is not heard here.
let closing = () => {};

/** A menu under what opened it, walked with the arrows and gone with Escape or a press outside. */
export const menu = (
  under: HTMLElement | number,
  label: string,
  choices: Choice[],
  gone: (back: boolean) => void = () => {},
) => {
  closing();
  const card = document.createElement("div");
  card.className = "menu";
  card.setAttribute("role", "menu");
  card.setAttribute("aria-label", label);
  const close = (back = false) => {
    if (!card.isConnected) return;
    card.remove();
    window.removeEventListener("pointerdown", outside, true);
    window.removeEventListener("blur", away);
    window.removeEventListener("keydown", walked, true);
    if (back && typeof under !== "number") under.focus();
    gone(back);
  };
  const outside = (event: Event) => {
    if (!card.contains(event.target as Node)) close();
  };
  const away = () => close();
  const rows = choices.map(({ label: words, apart, pick }) => {
    if (apart) card.append(document.createElement("hr"));
    const row = document.createElement("button");
    row.type = "button";
    row.setAttribute("role", "menuitem");
    row.tabIndex = -1;
    row.textContent = words;
    row.addEventListener("click", () => {
      pick();
      close(true);
    });
    row.addEventListener("pointermove", () => go(row));
    card.append(row);
    return row;
  });
  const walked = (event: KeyboardEvent) => {
    const at = rows.findIndex((row) => row.classList.contains("at"));
    const step = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[event.key];
    if (step !== undefined) {
      event.preventDefault();
      go(rows.at(step % rows.length));
    } else if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    } else if (event.key === "Enter" && document.activeElement !== rows[at]) {
      event.preventDefault();
      rows[at]?.click();
    }
  };
  const go = (row?: HTMLButtonElement) => {
    for (const one of rows) one.classList.toggle("at", one === row);
    row?.focus({ preventScroll: true });
  };
  closing = close;
  document.body.append(card);
  const box =
    typeof under === "number" ? { left: under, bottom: -4 } : under.getBoundingClientRect();
  card.style.left = `${Math.max(EDGE, Math.min(box.left, innerWidth - card.offsetWidth - EDGE))}px`;
  card.style.top = `${box.bottom + 4 + scrollY}px`;
  window.addEventListener("pointerdown", outside, true);
  window.addEventListener("blur", away);
  window.addEventListener("keydown", walked, true);
  go(rows[0]);
  return card;
};
