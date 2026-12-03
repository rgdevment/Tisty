import {
  type Attaching,
  attachedAs,
  ending,
  type Lender,
  type Lending,
  lend,
  named,
  notWidget,
  SEEABLE,
  widgetsDrawn,
} from "tisty-sheet";
import { fileUrl, keptHere, served, weighs } from "./host";
import { bringNearPictures } from "./pictures";
import type { Words } from "./words";

const themed = (page: Document, run: () => void): (() => void) => {
  const watching = new MutationObserver(run);
  watching.observe(page.documentElement, { attributeFilter: ["class"] });
  return () => watching.disconnect();
};

export const drawnOwn = (
  page: Document,
  words: Words,
  dark: () => boolean,
  heic: boolean,
): Lending[] => {
  const pictured = (src: string): boolean => {
    const kind = ending(src);
    return SEEABLE.includes(kind) || (heic && kind === "heic");
  };
  const attached = (src: string): boolean =>
    src !== "" && !/^[a-z][a-z0-9+.-]*:/i.test(src) && !pictured(src);
  const say = (word: string, name?: string): string =>
    word === "tryAgain" ? words.say("retry") : words.tell(word, name);
  const host: Attaching = {
    serve: served,
    url: fileUrl,
    keptHere,
    weighs,
    again: () => {},
    showing: () => () => {},
    plainly: () => words.say("failed"),
    say,
    named,
  };
  const sheet = page.querySelector<HTMLElement>(".page");
  if (sheet) bringNearPictures(sheet, pictured);
  for (const img of page.querySelectorAll<HTMLImageElement>(".page img[src]")) {
    const src = img.getAttribute("src") ?? "";
    if (attached(src)) attachedAs(page, img, src, () => true, [], host);
  }
  const lender: Lender = { say, dark, onTheme: (run) => themed(page, run) };
  return widgetsDrawn(page, {
    refused: (source) => notWidget(source, say),
    lent: (held, source) => lend(held, source, lender),
  });
};
