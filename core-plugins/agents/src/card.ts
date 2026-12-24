import type { CardChangedArgs } from "tisty-api";
import { hello, onAsked, Refused, saidOf } from "../sdk/bridge.ts";
import * as agents from "./api/agents.ts";
import { copyPath, copyText, openMenu, readCard, resize } from "./api/card.ts";
import { type CardRead, rightsOf } from "./core/card.ts";
import { latest } from "./core/latest.ts";
import { showTree } from "./handlers/show-tree.ts";
import type { Actions } from "./ui/actions.ts";
import { openCard } from "./ui/card.ts";
import { wordsIn } from "./words/index.ts";
import { whyNot } from "./words/refusals.ts";

const TALLEST = 2400;

/** What the page knows now. */
interface Page {
  told: CardChangedArgs | undefined;
  granted: readonly string[];
  /** How many times Tisty has said the document changed. */
  turn: number;
  read: { readonly id: string; readonly card: CardRead | null } | null;
  /** Why the last thing asked was not done, and why the last reading failed. */
  refused: string | null;
  unread: string | null;
  busy: boolean;
}

const words = () => wordsIn(document.documentElement.lang);
const said = (why: unknown): string => saidOf(why) ?? whyNot(words(), why);

const hidesSecret = (why: unknown): boolean =>
  why instanceof Refused &&
  why.data !== undefined &&
  "cause" in why.data &&
  why.data.cause === "secret";
const unreadSaid = (why: unknown): string =>
  hidesSecret(why) ? words().t("whySecret") : said(why);

/** Tells Tisty how tall the card is, once and each time that changes. */
function measuring(into: Element) {
  let height: number | null = null;
  const measure = () => {
    const whole = Math.ceil(into.getBoundingClientRect().height);
    const now = Math.min(whole, TALLEST);
    document.body.classList.toggle("taller", whole > TALLEST);
    if (now === height) return;
    height = now;
    resize(now).catch(() => {
      if (height === now) height = null;
    });
  };
  // A page with no height is slowed down, so its first size is measured as it is drawn and not told by this.
  new ResizeObserver(() => height !== null && measure()).observe(into);
  const forget = () => {
    height = null;
  };
  return { measure, forget };
}

export async function start(into: HTMLElement): Promise<void> {
  const page: Page = {
    told: undefined,
    granted: [],
    turn: 0,
    read: null,
    refused: null,
    unread: null,
    busy: false,
  };
  const size = measuring(into);
  const now = () => (page.read?.id === page.told?.doc ? page.read : null);
  const trouble = () => page.refused ?? page.unread;
  const drawn = () => {
    if (now() || trouble()) size.measure();
  };
  const show = openCard(into, (id) => actionsOf(id, page, { draw, reread }), drawn);
  const draw = () => {
    const { told, granted, turn, busy } = page;
    if (!told) return;
    const read = now()?.card ?? null;
    const rights = rightsOf(told, granted);
    show({ told, read, trouble: trouble(), rights, busy, turn, words: words() });
  };
  const reads = latest(
    async (id: string) => ({ id, card: await readCard(id) }),
    (read) => {
      page.read = read;
      page.unread = null;
      draw();
    },
    (why) => {
      page.unread = said(why);
      draw();
    },
  );
  const reread = async () => {
    if (page.told) await reads(page.told.doc);
  };
  const look = (told: CardChangedArgs) => {
    if (told.doc !== page.told?.doc) page.refused = null;
    page.told = told;
    draw();
    void reread();
  };

  // Heard before waiting for anything, since Tisty tells each change once.
  onAsked("look.changed", draw);
  onAsked("card.changed", (told) => {
    page.turn += 1;
    size.forget();
    look(told);
  });
  const { permissions, card } = await hello;
  page.granted = permissions;
  if (page.told) draw();
  else if (card) look(card);
}

interface Drawing {
  draw(): void;
  reread(): Promise<void>;
}

/** What a person can do on the card of this document. */
function actionsOf(id: string, page: Page, { draw, reread }: Drawing): Actions {
  const refuse = (why: string) => {
    page.refused = why;
    draw();
  };
  // Tisty takes what asks the person only within a second of their click, so it is asked before anything is awaited.
  const ask = async <T extends { readonly answer: "done" | "declined" }>(
    question: Promise<T>,
  ): Promise<T | null> => {
    page.refused = null;
    page.busy = true;
    draw();
    try {
      const answered = await question;
      await reread();
      showTree();
      return answered.answer === "done" ? answered : null;
    } catch (why) {
      page.refused = said(why);
      return null;
    } finally {
      page.busy = false;
      draw();
    }
  };
  const done = async (question: Promise<{ readonly answer: "done" | "declined" }>) =>
    (await ask(question)) !== null;
  const shown = async <T>(reading: Promise<T>): Promise<T | null> => {
    try {
      return await reading;
    } catch (why) {
      refuse(unreadSaid(why));
      return null;
    }
  };

  return {
    addLead: () => done(agents.addLead()),
    bringIn: (path) => done(agents.keep(id, path, "file")),
    overwrite: (path) => done(agents.keep(id, path, "tisty")),
    putBack: (path, copy) => done(agents.putBack(id, path, copy)),
    copyRule: (to) => done(agents.copyRule(id, to)),
    moveSkill: (to) => done(agents.moveSkill(id, to)),
    takeOutHere: () => done(agents.setHere(id, false)),
    setHook: (on, distro) => done(agents.setHook(id, on, distro?.id)),
    setEntry: (one, what) => done(agents.setHookEntry(id, one, what)),
    tryHook: (distro) => ask(agents.runHook(id, distro?.id)),
    async compare(path) {
      try {
        const { items, more } = await agents.diffOf(id, path);
        return { lines: items, cut: more, unseen: null };
      } catch (why) {
        return { lines: [], cut: false, unseen: unreadSaid(why) };
      }
    },
    fileOf: (path, copy) => shown(agents.fileOf(id, path, copy)),
    async hookIn(distro) {
      try {
        return await agents.hookOf(id, distro.id);
      } catch (why) {
        refuse(said(why));
        return null;
      }
    },
    planOf: (name, to, from) => agents.planOf(name, to, from).catch(() => null),
    async copyText(text) {
      try {
        await copyText(text);
        return true;
      } catch (why) {
        refuse(said(why));
        return false;
      }
    },
    copyPath: (path) => void copyPath(path).catch((why) => refuse(said(why))),
    openMenu: (path, x, y) => void openMenu(path, x, y).catch((why) => refuse(said(why))),
  };
}

const into = document.getElementById("root");
if (into) void start(into);
