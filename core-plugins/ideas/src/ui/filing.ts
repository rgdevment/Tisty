import type { DocCard } from "tisty-api";
import { each, made, place, say } from "../../sdk/draw.ts";
import { docsFound, type Found, folded } from "../core/finding.ts";
import type { Words } from "../words/index.ts";
import { dialog } from "./dialog.ts";
import { button } from "./dom.ts";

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
  const query = made("input");
  const list = made("ul", { className: "found" });
  const none = made("li", { className: "none" });
  const cancel = button("", actions.close);
  box.append(
    made("p", { className: "idea" }, idea),
    query,
    list,
    made("div", { className: "answers" }, cancel),
  );
  let docs: readonly DocCard[] | null = null;
  let others: readonly DocCard[] = [];
  let words: Words | null = null;
  let found: readonly Found[] = [];
  const rows = each((one: Place) => one.id, row);

  const search = () => {
    if (!words) return;
    const asked = folded(query.value.trim());
    found = docsFound(others, asked, words.untitled);
    const { today, diary, noDoc } = words;
    say(none, noDoc);
    const places = found.map(({ doc, title, above }) => ({
      id: doc.id,
      title,
      under: above,
      press: () => actions.toDoc(doc, title),
    }));
    if (folded(today).includes(asked))
      places.unshift({ id: "today", title: today, under: diary, press: actions.toToday });
    place(list, [...rows(places), found.length === 0 ? none : null]);
  };
  query.addEventListener("input", search);
  query.addEventListener("keydown", ({ key }) => {
    const [first] = found;
    if (key === "Enter" && query.value.trim() && first) actions.toDoc(first.doc, first.title);
  });

  return {
    box,
    update(next: readonly DocCard[], said: Words) {
      if (next === docs && said === words) return;
      docs = next;
      others = next.filter((one) => one.id !== sheet);
      words = said;
      say(title, said.fileTitle);
      say(cancel, said.cancel);
      query.placeholder = said.find;
      query.setAttribute("aria-label", said.find);
      search();
    },
  };
}
