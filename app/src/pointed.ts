// A field takes the ring even from a click, so the page says whether the focus came from the pointer.
// Until a key is pressed the focus is the window's own doing, and is worn as quietly.
export const pointed = (root: HTMLElement = document.documentElement) => {
  let pressed = true;
  let left: Element | null = null;
  const press = () => {
    pressed = true;
  };
  const key = () => {
    pressed = false;
  };
  // Keys in a frame are not heard here, and coming back to the window is not a new focus.
  const leave = () => {
    pressed = false;
    left = document.activeElement;
  };
  const arrive = (event: FocusEvent) => {
    if (event.target !== left) root.toggleAttribute("data-pointed", pressed);
    left = null;
  };
  window.addEventListener("pointerdown", press, true);
  window.addEventListener("keydown", key, true);
  window.addEventListener("blur", leave);
  window.addEventListener("focusin", arrive, true);
  return () => {
    window.removeEventListener("pointerdown", press, true);
    window.removeEventListener("keydown", key, true);
    window.removeEventListener("blur", leave);
    window.removeEventListener("focusin", arrive, true);
  };
};
