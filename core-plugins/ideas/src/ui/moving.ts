const EARLIER = ["ArrowUp", "ArrowLeft"];
const LATER = ["ArrowDown", "ArrowRight"];

const onMac = /mac/i.test(navigator.userAgent);
const moves = (event: KeyboardEvent): boolean =>
  onMac ? event.ctrlKey && event.altKey && !event.metaKey && !event.shiftKey : event.altKey;

export const MOVE_SHORTCUTS = onMac
  ? "Control+Alt+ArrowUp Control+Alt+ArrowDown"
  : "Alt+ArrowUp Alt+ArrowDown";

interface Movable {
  may(): boolean;
  lift(x: number, y: number): void;
  /** One place earlier or later. */
  move(by: number): void;
}

/** Lets a note be taken by any part of it that is not to write or to press, or moved with the arrows. */
export function movable(note: HTMLElement, { may, lift, move }: Movable): void {
  note.addEventListener("pointerdown", (event) => {
    if (!may() || event.button !== 0) return;
    if ((event.target as Element).closest("textarea, button")) return;
    event.preventDefault();
    lift(event.clientX, event.clientY);
  });
  note.addEventListener("keydown", (event) => {
    if (!may() || !moves(event)) return;
    const by = EARLIER.includes(event.key) ? -1 : LATER.includes(event.key) ? 1 : 0;
    if (!by) return;
    event.preventDefault();
    move(by);
  });
}
