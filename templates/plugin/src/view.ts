import type { TaskCard } from "tisty-api";
import { ready } from "./bridge.ts";
import { openOf } from "./open.ts";
import { everyTask } from "./tasks.ts";
import { wordsOf } from "./words.ts";

// As text and never as HTML: a task may be called anything.
function said(tag: "li" | "p", text: string) {
  const one = document.createElement(tag);
  one.textContent = text;
  return one;
}

async function draw(into: HTMLElement) {
  await ready;
  const words = wordsOf(document.documentElement.lang);
  let open: TaskCard[];
  try {
    open = openOf(await everyTask());
  } catch {
    into.replaceChildren(said("p", words.refused));
    return;
  }
  const all = document.createElement("ul");
  all.append(...open.map(({ title }) => said("li", title)));
  into.replaceChildren(said("p", words.open(open.length)), ...(open.length > 0 ? [all] : []));
}

const into = document.getElementById("open");
if (into) void draw(into);
