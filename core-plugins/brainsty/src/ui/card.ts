import { each, made, name, place, say } from "../../sdk/draw.ts";
import { pictured } from "../core/files.ts";
import { type Alike, wordsSaid } from "../core/guessing.ts";
import type { Card, FileFacts, Near, Neuron, Tie } from "../core/network.ts";
import { remembered } from "../core/remembered.ts";
import { counted, numbered, TIES, wordFor } from "../words/format.ts";
import { fill, hole, t } from "../words/index.ts";
import { CARDED, type Fact, factsOf } from "./facts.ts";
import { fileActions, fileFactsOf, fileLooks } from "./file-card.ts";
import type { Hands } from "./hands.ts";

const POINTING_SHOWN = 6;

export interface Guessed extends Alike {
  readonly neuron: Neuron;
}

/** What the network knows of the node picked; the rest is read as its card opens. */
export interface Picked {
  readonly neuron: Neuron;
  readonly ties: number;
  readonly tied: readonly (readonly [Tie, number])[];
  readonly zone: string | undefined;
  readonly alike: readonly Guessed[];
  readonly users: readonly Neuron[];
  nodeOf(id: string): number | undefined;
}

interface Actions {
  pick(node: number): void;
  close(): void;
}

// All that is read or pressed while one node is picked: another one starts anew.
interface Seen {
  readonly neuron: Neuron;
  card: Card | null;
  file: FileFacts | null;
  picture: string | null;
  trouble: string | null;
  isCopied: boolean;
  isTold: boolean;
}

const named = (one: { readonly kind: string; readonly title: string }): string =>
  one.kind === "tag" ? `#${one.title}` : one.title;

function part(className: string, beside?: HTMLElement) {
  const title = made("h3");
  const head = made("div", { className: "head" }, title, ...(beside ? [beside] : []));
  const one = made("section", { className: `part ${className}` });
  return (words: string, inside: readonly (Element | null)[]): HTMLElement => {
    say(title, words);
    one.ariaLabel = words;
    place(one, [head, ...inside]);
    return one;
  };
}

const factList = (facts: readonly Fact[]): HTMLElement =>
  made(
    "dl",
    {},
    ...facts.map(([label, value]) => made("div", {}, made("dt", {}, label), made("dd", {}, value))),
  );

const tagList = (tags: readonly string[]): HTMLElement =>
  made("p", { className: "tags" }, ...tags.map((tag) => made("span", {}, "#", tag)));

const tieList = (tied: Picked["tied"]): HTMLElement =>
  made(
    "p",
    { className: "ties" },
    ...tied.map(([tie, many]) =>
      made(
        "span",
        {},
        made("span", {}, numbered(many)),
        " ",
        t(wordFor(many, [`brainstyTied_${tie}`, `brainstyTies_${tie}`])),
      ),
    ),
  );

const whyAlike = (words: readonly string[]): HTMLElement => {
  const [before, after = ""] = t("brainstyAlikeWords").split(hole("name"));
  const said = wordsSaid(words, t("brainstyAnd"), t("brainstyAndBeforeI"));
  return made(
    "p",
    {},
    before,
    ...said.map((one) => (one.word ? made("em", {}, one.text) : one.text)),
    after,
  );
};

interface Pointer {
  readonly at: number;
  readonly one: Near;
  readonly node: number | undefined;
}

// One in the network is pressed to go to it; the rest are only named.
function pointers(pick: Actions["pick"]) {
  const list = made("ul", { className: "pointers" });
  const more = made("li", { className: "more" });
  const rows = each(
    ({ at, one }: Pointer) => `${at} ${one.id}`,
    ({ node }) => {
      const name =
        node === undefined
          ? made("span")
          : made("button", { type: "button", onclick: () => pick(node) });
      const row = made("li", {}, name);
      return ({ one }) => {
        say(name, named(one));
        return row;
      };
    },
  );
  return (all: readonly Near[], nodeOf: Picked["nodeOf"]): HTMLElement => {
    const shown = all
      .slice(0, POINTING_SHOWN)
      .map((one, at) => ({ at, one, node: nodeOf(one.id) }));
    const left = all.length - shown.length;
    say(more, fill("brainstyLegendMore", numbered(left)));
    place(list, [...rows(shown), left > 0 ? more : null]);
    return list;
  };
}

function guesses(pick: Actions["pick"]) {
  const list = made("ul");
  const drawPart = part("alike");
  const rows = each(
    ({ node }: Guessed) => String(node),
    ({ node }) => {
      const name = made("button", { type: "button", onclick: () => pick(node) });
      const row = made("li");
      return ({ neuron, words }) => {
        say(name, named(neuron));
        place(row, [name, words.length > 0 ? whyAlike(words) : null]);
        return row;
      };
    },
  );
  return (alike: readonly Guessed[]): HTMLElement => {
    place(list, rows(alike));
    return drawPart(t("brainstyAlike"), [list]);
  };
}

function addressPart(tell: () => void, copy: () => void) {
  // The pointer reads it on hovering; a press shows it for the keys and for a screen reader.
  const ask = made("button", { type: "button", className: "ask", onclick: tell }, "?");
  const what = made("p", { className: "what" });
  const code = made("code");
  const press = made("button", { type: "button", onclick: copy });
  const line = made("p", { className: "address" }, code, press);
  const drawPart = part("link", ask);
  return (address: string, isTold: boolean, isCopied: boolean): HTMLElement => {
    ask.ariaLabel = t("brainstyLinkAsk");
    ask.ariaExpanded = String(isTold);
    ask.title = t("brainstyLinkWhat");
    say(what, t("brainstyLinkWhat"));
    say(code, address);
    code.title = address;
    say(press, isCopied ? t("linkCopied") : t("copyLink"));
    return drawPart(t("brainstyFactLink"), [isTold ? what : null, line]);
  };
}

/** The card of the node picked: what it is, what points at it and the way to it. */
export function cardPanel(hands: Hands, { pick, close }: Actions) {
  let picked: Picked | null = null;
  let seen: Seen | null = null;

  const redraw = () => {
    if (picked) draw(picked);
  };
  // What arrives for a node the person already left is not drawn.
  const learned = (mine: Seen, what: Partial<Seen>) => {
    if (seen !== mine) return;
    Object.assign(mine, what);
    redraw();
  };
  const failed = (mine: Seen) => (error: unknown) => learned(mine, { trouble: hands.why(error) });
  const readFile = async (mine: Seen, id: string) => {
    const file = await hands.fileOf(id);
    learned(mine, { file });
    if (!file || !pictured(id)) return;
    // Without its picture, the drawing of its kind stands in for it.
    hands.pictureOf(id).then(
      (picture) => learned(mine, { picture }),
      () => undefined,
    );
  };
  const meet = (neuron: Neuron): Seen => {
    const mine: Seen = {
      neuron,
      card: null,
      file: null,
      picture: null,
      trouble: null,
      isCopied: false,
      isTold: false,
    };
    const { id, kind } = neuron;
    if (CARDED.has(kind)) hands.cardOf(id).then((card) => learned(mine, { card }), failed(mine));
    if (kind === "file") readFile(mine, id).catch(failed(mine));
    return mine;
  };
  const doing = (act: (id: string) => Promise<void>) => () => {
    const mine = seen;
    if (!mine) return;
    learned(mine, { trouble: null });
    act(mine.neuron.id).catch(failed(mine));
  };
  const tell = () => seen && learned(seen, { isTold: !seen.isTold });
  const copy = () => {
    const mine = seen;
    if (!mine) return;
    learned(mine, { trouble: null, isCopied: false });
    hands.copyLink(mine.neuron).then(() => learned(mine, { isCopied: true }), failed(mine));
  };

  const title = made("h2");
  const shut = made("button", { type: "button", className: "shut", onclick: close }, "✕");
  const about = made("p", { className: "about" });
  const head = made("div", { className: "top" }, made("div", {}, title, shut), about);
  const scroller = made("div", { className: "scroller" });
  const open = made("button", {
    type: "button",
    className: "open",
    onclick: () => picked && hands.open(picked.neuron),
  });
  const [tagsPart, usersPart, tiesPart, herePart] = [part(""), part(""), part(""), part("")];
  const [drawUsers, drawPointing] = [pointers(pick), pointers(pick)];
  const drawAlike = guesses(pick);
  // Made again, a picture would blink each time the view is drawn.
  const drawLooks = remembered(fileLooks);
  const drawAddress = addressPart(tell, copy);
  const drawActions = fileActions(doing(hands.openFile), doing(hands.showInFolder));
  const why = made("p", { className: "why", role: "alert" });
  const element = made("aside", { className: "card" });

  const factsNow = ({ neuron, card, file }: Seen): Fact[] => {
    if (card) return factsOf(neuron, card);
    return file ? fileFactsOf(neuron.id, file) : [];
  };
  const insideOf = (now: Picked, mine: Seen): (Element | null)[] => {
    const { neuron, tied, users, alike, nodeOf } = now;
    const { card, file, picture, isTold, isCopied } = mine;
    const isFile = neuron.kind === "file";
    const facts = factsNow(mine);
    const pointing = [...(card?.citedBy ?? []), ...(card?.mentionedBy ?? [])];
    return [
      file && drawLooks(neuron.id, picture),
      facts.length > 0 ? factList(facts) : null,
      card?.tags.length ? tagsPart(t("brainstyFactTags"), [tagList(card.tags)]) : null,
      isFile && users.length > 0
        ? usersPart(t("brainstyUsedIn"), [drawUsers(users, nodeOf)])
        : null,
      !isFile && tied.length > 0 ? tiesPart(t("brainstyTiesTitle"), [tieList(tied)]) : null,
      pointing.length > 0
        ? herePart(t("brainstyPointedHere"), [drawPointing(pointing, nodeOf)])
        : null,
      alike.length > 0 ? drawAlike(alike) : null,
      card?.address ? drawAddress(card.address, isTold, isCopied) : null,
    ];
  };

  function draw(now: Picked): HTMLElement {
    const { neuron, ties, zone } = now;
    picked = now;
    if (seen?.neuron !== neuron) seen = meet(neuron);
    element.ariaLabel = neuron.title;
    say(title, named(neuron));
    name(shut, t("brainstyClosePreview"));
    const kind = t(`brainstyOne_${neuron.kind}`);
    say(about, [kind, zone, counted(ties, TIES)].filter(Boolean).join(" · "));
    say(open, t("brainstyOpen"));
    place(scroller, insideOf(now, seen));
    say(why, seen.trouble ?? "");
    place(element, [
      head,
      scroller,
      seen.trouble === null ? null : why,
      seen.file && drawActions(),
      neuron.kind === "file" ? null : open,
    ]);
    return element;
  }
  return {
    draw,
    /** Nothing is picked now, so whatever is picked next starts anew. */
    forget() {
      picked = null;
      seen = null;
    },
  };
}
