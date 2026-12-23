import { type Design, dressed, shell } from "tisty-editor/read";
import { LIVELY_CSS } from "tisty-sheet/lively";
import task from "./taskpage.css?raw";
import { darkNow } from "./theming";

export const framed = (html: string, bar = ""): string =>
  shell(html, darkNow(), `${bar}${task}${LIVELY_CSS}`);

const SHEET = "--tisty-sheet";

export const dressedAsWindow = (page: Document, design?: Design) => {
  dressed(page, darkNow(), design);
  // A page is given the window's own colours, and one inside a task's panel lies on the panel's.
  const panel = page.defaultView?.frameElement?.closest(".side-task");
  if (panel)
    page.documentElement.style.setProperty(SHEET, getComputedStyle(panel).getPropertyValue(SHEET));
};
