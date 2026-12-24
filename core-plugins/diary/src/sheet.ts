import type { Refusal } from "tisty-api";
import { hello, onAsked, Refused, saidOf } from "../sdk/bridge.ts";
import { addToToday } from "./api/diary.ts";
import { fitHeight, openPage } from "./api/sheet.ts";
import { drafts } from "./api/unsaved.ts";
import type { Entry } from "./core/entry.ts";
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
    return saidOf(problem, words().reasons) ?? words().lost;
  }
}

function draftLost(problem: unknown): string {
  const reasons: Partial<Record<Refusal, string>> = words().draftReasons;
  // Never in Tisty's words, which would not say that it is to be sent.
  return (problem instanceof Refused ? reasons[problem.why] : undefined) ?? words().draftLost;
}

onAsked("sheet.changed", ({ doc }) => {
  shown = doc;
});
const { sheet } = await hello;
shown = sheet?.doc;
const writing = composer(words(), {
  keep,
  typed: () => draft.soon(),
  sent: () => void draft.now(),
});
const { box } = writing;
const draft = drafts({
  now: writing.draft,
  show: writing.show,
  isSending: writing.isSending,
  tell: (why) => writing.setNotKept(why === null ? "" : draftLost(why)),
});
onAsked("look.changed", () => writing.setWords(words()));
// Tisty asks it before it lets the page go, and waits for what the page asked by then.
onAsked("ping", draft.leave);
window.addEventListener("blur", () => void draft.now());
window.addEventListener("focus", () => void draft.look());
void draft.look();
document.body.append(box);
new ResizeObserver(() => fitHeight(Math.ceil(box.getBoundingClientRect().height))).observe(box);
