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

/** Where to file an idea: today's diary, or a document looked for by its name. */
export function filing(idea: string, sheet: string, actions: Actions) {
  const { box, title } = dialog(actions.close);
  // Of kind text: in one of kind search, Escape empties it before it closes the question.
  const query = searchField({ type: "text" });
  const list = made("ul", { className: "found" });
  const none = made("li", { className: "none" });
  const cancel = button("", actions.close);
  box.append(
    made("p", { className: "idea" }, idea),
    query,
    list,
    made("div", { className: "answers" }, cancel),
  );
  let known: Docs | null = null;
  let words: Words | null = null;
  let places: readonly Place[] = [];
  const rows = each((one: Place) => one.id, row);

  const search = () => {
    if (!words || !known) return;
    const { docs, docsFailed } = known;
    const asked = folded(query.value.trim());
    const others = (docs ?? []).filter((one) => one.id !== sheet);
    const found = docsFound(others, asked, words.untitled).map(({ doc, title, under }) => ({
      id: doc.id,
      title,
      under,
      press: () => actions.toDoc(doc, title),
    }));
    const { today, diary } = words;
    const day = { id: "today", title: today, under: diary, press: actions.toToday };
    places = folded(today).includes(asked) ? [day, ...found] : found;
    if (docs) say(none, words.noDoc);
    else say(none, docsFailed ? words.docsUnread : words.docsLoading);
    place(list, [...rows(places), found.length === 0 ? none : null]);
  };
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
      search();
    },
  };
}
