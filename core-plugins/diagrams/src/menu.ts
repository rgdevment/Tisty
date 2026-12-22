import type { Choice } from "./exports";

const EDGE = 8;

/** A menu under what opened it, walked with the arrows and gone with Escape or a press outside. */
export const menu = (under: HTMLElement, label: string, choices: Choice[], gone = () => {}) => {
  const card = document.createElement("div");
  card.className = "menu";
  card.setAttribute("role", "menu");
  card.setAttribute("aria-label", label);
  const close = (back = false) => {
    if (!card.isConnected) return;
    card.remove();
    window.removeEventListener("pointerdown", outside, true);
    window.removeEventListener("blur", away);
    if (back) under.focus();
    gone();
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
    row.addEventListener("pointermove", () => row.focus());
    card.append(row);
    return row;
  });
  card.addEventListener("keydown", (event) => {
    const at = rows.indexOf(document.activeElement as HTMLButtonElement);
    const step = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[event.key];
    if (step !== undefined) {
      event.preventDefault();
      rows.at(step % rows.length)?.focus();
    } else if (event.key === "Escape" || event.key === "Tab") {
      event.preventDefault();
      event.stopPropagation();
      close(true);
    }
  });
  document.body.append(card);
  const box = under.getBoundingClientRect();
  card.style.left = `${Math.max(EDGE, Math.min(box.left, innerWidth - card.offsetWidth - EDGE))}px`;
  card.style.top = `${box.bottom + 4 + scrollY}px`;
  window.addEventListener("pointerdown", outside, true);
  window.addEventListener("blur", away);
  rows[0]?.focus({ preventScroll: true });
  return card;
};
