import { hello, onAsked } from "../sdk/bridge.ts";
import { addToToday } from "./api/diary.ts";
import { fitHeight, openPage } from "./api/sheet.ts";
import type { Entry } from "./core/entry.ts";
import { whyNot } from "./handlers/why-not.ts";
import { composer } from "./ui/composer.ts";
import { wordsIn } from "./words/index.ts";

let shown: string | null | undefined;

const words = () => wordsIn(document.documentElement.lang);

async function keep(entry: Entry): Promise<string | null> {
  try {
    const { id } = await addToToday(entry);
    if (id !== shown) openPage(id);
    return null;
  } catch (problem) {
    return whyNot(problem, entry, words());
  }
}

onAsked("sheet.changed", ({ doc }) => {
  shown = doc;
});
const { sheet } = await hello;
shown = sheet?.doc;
const { box, setWords } = composer(words(), { keep });
onAsked("look.changed", () => setWords(words()));
document.body.append(box);
new ResizeObserver(() => fitHeight(Math.ceil(box.getBoundingClientRect().height))).observe(box);
