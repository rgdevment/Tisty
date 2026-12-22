type Room = HTMLElement & { moveBefore?: (one: Node, before: Node | null) => void };

let room: Room | undefined;

const roomFor = (): Room => {
  if (room?.isConnected) return room;
  room = document.createElement("div");
  room.setAttribute("aria-hidden", "true");
  room.style.cssText =
    "position:fixed;inset:0;opacity:0;pointer-events:none;z-index:-1;overflow:hidden";
  document.body.append(room);
  return room;
};

// Moved alive where the engine can: any other way of moving a frame loads it again. Says whether it is still there to answer.
export function outOfSight(frame: HTMLIFrameElement): boolean {
  const to = roomFor();
  if (!to.moveBefore || !frame.isConnected) {
    frame.remove();
    return false;
  }
  to.moveBefore(frame, null);
  frame.tabIndex = -1;
  frame.blur();
  return true;
}

// A page can take the focus by itself, and one nobody sees would take the person's keys with it.
export function keepsFocus(frame: HTMLIFrameElement, up: () => boolean): () => void {
  let last: Element | null = document.activeElement;
  const back = () => {
    if (up() || document.activeElement !== frame) return;
    frame.blur();
    if (last instanceof HTMLElement && last.isConnected) last.focus({ preventScroll: true });
  };
  const seen = (event: FocusEvent) => {
    if (event.target !== frame && event.target instanceof Element) last = event.target;
    back();
  };
  document.addEventListener("focusin", seen);
  window.addEventListener("blur", back);
  return () => {
    document.removeEventListener("focusin", seen);
    window.removeEventListener("blur", back);
  };
}
