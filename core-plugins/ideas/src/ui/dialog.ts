import { made } from "../../sdk/draw.ts";

let dialogs = 0;

/** A question over the sheet, which Escape closes. Put it on the page before `showModal`. */
export function dialog(close: () => void) {
  dialogs += 1;
  const title = made("h2", { id: `dialog-${dialogs}` });
  const box = made("dialog", {}, title);
  box.setAttribute("aria-labelledby", title.id);
  box.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  return { box, title };
}
