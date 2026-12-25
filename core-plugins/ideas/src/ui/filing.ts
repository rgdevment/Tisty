import type { DocCard } from "tisty-api";
import { each, made, place, say, searchField } from "../../sdk/draw.ts";
import { isComposed } from "../../sdk/keys.ts";
import { docsFound, folded } from "../core/finding.ts";
import type { Words } from "../words/index.ts";
import { dialog } from "./dialog.ts";
import { button } from "./dom.ts";

/** The documents there are. Null until they come, and `docsFailed` when they did not. */
export interface Docs {
  readonly docs: readonly DocCard[] | null;
  readonly docsFailed: boolean;
}

interface Actions {
  toDoc(doc: DocCard, title: string): void;
  toToday(): void;
  toDay(day: string): void;
  close(): void;
}

interface Place {
  readonly id: string;
  readonly title: string;
  readonly under: string;
  press(): void;
}

function row() {
  const button = made("button", { type: "button" });
  const item = made("li", {}, button);
  return ({ title, under, press }: Place) => {
    button.replaceChildren(title, " ", ...(under ? [made("small", {}, under)] : []));
    button.onclick = press;
    return item;
  };
}

/** Asks which day of the diary, up to today. */
function dayAsked(today: string, answer: (day: string) => void) {
  const day = made("input", { type: "date", max: today, value: today, required: true });
  const send = button("", () => day.reportValidity() && answer(day.value));
  const line = made("div", { className: "day" }, day, send);
  return { line, day, send };
}

export function filing(idea: string, sheet: string, today: string, actions: Actions) {
  const { box, title } = dialog(actions.close);
  // Of kind text: in one of kind search, Escape empties it before it closes the question.
  const query = searchField({ type: "text" });
  const list = made("ul", { className: "found" });
  const none = made("li", { className: "none" });
  const asked = dayAsked(today, actions.toDay);
  const cancel = button("", actions.close);
  box.append(
    made("p", { className: "idea" }, idea),
    query,
    asked.line,
    list,
    made("div", { className: "answers" }, cancel),
  );
  let known: Docs | null = null;
  let words: Words | null = null;
  let places: readonly Place[] = [];
  const rows = each((one: Place) => one.id, row);

  const askDay = () => {
    asked.line.hidden = false;
    asked.day.focus();
  };
  const search = () => {
    if (!words || !known) return;
    const { docs, docsFailed } = known;
    const wanted = folded(query.value.trim());
    const others = (docs ?? []).filter((one) => one.id !== sheet);
    const found = docsFound(others, wanted, words.untitled).map(({ doc, title, under }) => ({
      id: doc.id,
      title,
      under,
      press: () => actions.toDoc(doc, title),
    }));
    const { today, otherDay, diary } = words;
    const days: readonly Place[] = [
      { id: "today", title: today, under: diary, press: actions.toToday },
      { id: "day", title: otherDay, under: diary, press: askDay },
    ];
    places = [...days.filter(({ title }) => folded(title).includes(wanted)), ...found];
    if (docs) say(none, words.noDoc);
    else say(none, docsFailed ? words.docsUnread : words.docsLoading);
    place(list, [...rows(places), found.length === 0 ? none : null]);
  };
  asked.line.hidden = true;
  query.addEventListener("input", search);
  query.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || isComposed(event) || !query.value.trim()) return;
    // The focus goes back to the button that opened this, which the same key would press again.
    event.preventDefault();
    places[0]?.press();
  });

  return {
    box,
    update({ docs, docsFailed }: Docs, said: Words) {
      if (docs === known?.docs && docsFailed === known.docsFailed && said === words) return;
      known = { docs, docsFailed };
      words = said;
      say(title, said.fileTitle);
      say(cancel, said.cancel);
      query.placeholder = said.find;
      query.setAttribute("aria-label", said.find);
      asked.day.setAttribute("aria-label", said.whichDay);
      say(asked.send, said.fileThere);
      search();
    },
  };
}
