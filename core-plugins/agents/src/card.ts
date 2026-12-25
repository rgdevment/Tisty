import type { AgentWhom, Answer, CardChangedArgs } from "tisty-api";
import { hello, onAsked, Refused, saidOf } from "../sdk/bridge.ts";
import * as agents from "./api/agents.ts";
import { copyPath, copyText, openMenu, readCard, resize } from "./api/card.ts";
import { asking } from "./core/asking.ts";
import { type CardRead, type Compared, type Plan, rightsOf } from "./core/card.ts";
import { latest } from "./core/latest.ts";
import { touched, whomOf } from "./core/places.ts";
import { folderOf } from "./core/skill-head.ts";
import { showTree } from "./handlers/show-tree.ts";
import type { Actions, Now } from "./ui/actions.ts";
import { openCard } from "./ui/card.ts";
import { wordsIn } from "./words/index.ts";

const TALLEST = 2400;
const PLAN = "plan";

interface Page {
  told: CardChangedArgs | undefined;
  granted: readonly string[];
  /** How many times Tisty has said the document changed. */
  turn: number;
  read: { readonly id: string; readonly card: CardRead | null } | null;
  refused: string | null;
  unread: string | null;
  busy: boolean;
  /** Whom they are thinking of giving the skill to. */
  to: AgentWhom | null;
  /** How many times what that would change has been asked again after it could not be known. */
  tries: number;
}

const words = () => wordsIn(document.documentElement.lang);
const said = (why: unknown): string =>
  saidOf(why, { timeout: words().t("whyLate") }) ?? words().t("whyLost");

const hidesSecret = (why: unknown): boolean =>
  why instanceof Refused &&
  why.data !== undefined &&
  "cause" in why.data &&
  why.data.cause === "secret";
const unreadSaid = (why: unknown): string =>
  hidesSecret(why) ? words().t("whySecret") : said(why);
const outsideSaid = (why: unknown): string =>
  hidesSecret(why) ? words().t("whySecretOutside") : said(why);

function partUnread({ bodyFailed, hookFailed }: CardRead): Now["partUnread"] {
  if (bodyFailed !== undefined) return { what: "agentWordsUnread", why: said(bodyFailed) };
  return hookFailed === undefined ? null : { what: "agentHookUnread", why: said(hookFailed) };
}

async function compare(id: string, path: string): Promise<Compared> {
  try {
    const { items, more } = await agents.diffOf(id, path);
    return { lines: items, cut: more, unseen: null };
  } catch (why) {
    return { lines: [], cut: false, unseen: outsideSaid(why) };
  }
}

async function planOf(name: string, to: AgentWhom, from: AgentWhom): Promise<Plan> {
  try {
    return { folders: await agents.planOf(name, to, from), unseen: null };
  } catch (why) {
    return { folders: [], unseen: said(why) };
  }
}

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
    to: null,
    tries: 0,
  };
  const size = measuring(into);
  const now = () => (page.read?.id === page.told?.doc ? page.read : null);
  const trouble = () => page.refused ?? page.unread;
  const drawn = () => {
    if (now() || trouble()) size.measure();
  };
  const act = (id: string) => actionsOf(id, page, { draw, reread, retry, choose });
  const show = openCard(into, act, () => void retry(), drawn);
  const draw = () => {
    const { told, granted, busy } = page;
    if (!told) return;
    const read = now()?.card ?? null;
    const rights = rightsOf(told, granted);
    const plan = plans.of(PLAN);
    const compared = compares.of;
    const why = { trouble: trouble(), partUnread: read && partUnread(read) };
    show({ told, read, ...why, rights, busy, compared, plan, words: words() });
  };
  let further = Promise.resolve();
  const compares = asking(compare, draw);
  const plans = asking(planOf, draw);
  const lookFurther = async () => {
    const read = now();
    if (!read?.card || !page.told) return;
    const { doc } = read.card;
    const differ = rightsOf(page.told, page.granted).see ? doc.places.filter(touched) : [];
    compares.keep(differ.map(({ path }) => path));
    for (const { path, state, changedAt } of differ) {
      const isGone = state.kind === "outside" && state.gone;
      const since = JSON.stringify([isGone, page.turn, changedAt, doc.print]);
      void compares.want(path, since, read.id, path);
    }
    if (!page.to) return plans.keep([]);
    const about = [folderOf(doc), page.to, whomOf(doc.level)] as const;
    await plans.want(PLAN, String([...about, page.tries]), ...about);
  };
  const choose = (to: AgentWhom | null) => {
    page.to = to;
    further = lookFurther();
    draw();
  };
  const reads = latest(
    async (id: string) => {
      const { permissions } = await hello;
      return { id, card: await readCard(id, permissions.includes("agents.hooks")) };
    },
    (read) => {
      const was = page.read?.id === read.id ? page.read.card?.hook?.look.state : undefined;
      const state = read.card?.hook?.look.state;
      page.read = read;
      // Registered or taken out from a window of Tisty's own, no document changed and the rows still say it as it was.
      if (was !== undefined && state !== undefined && was !== state) showTree();
      page.unread = null;
      further = lookFurther();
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
  const retry = async () => {
    page.refused = null;
    page.busy = true;
    if (plans.of(PLAN)?.answer?.unseen) page.tries += 1;
    draw();
    await reread();
    await further;
    page.busy = false;
    draw();
  };
  const look = (told: CardChangedArgs) => {
    if (told.doc !== page.told?.doc) {
      page.refused = null;
      page.to = null;
      compares.keep([]);
      plans.keep([]);
    }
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
  if (page.told) {
    further = lookFurther();
    draw();
  } else if (card) look(card);
}

interface Drawing {
  draw(): void;
  reread(): Promise<void>;
  retry(): Promise<void>;
  choose(to: AgentWhom | null): void;
}

function actionsOf(id: string, page: Page, { draw, reread, retry, choose }: Drawing): Actions {
  const refuse = (why: string) => {
    page.refused = why;
    draw();
  };
  // What was refused before says nothing of what they ask now.
  const afresh = <T>(doing: Promise<T>): Promise<T> => {
    if (page.refused !== null) {
      page.refused = null;
      draw();
    }
    return doing;
  };
  // Tisty takes what asks the person only within a second of their click, so it is asked before anything is awaited.
  const ask = async <T extends { readonly answer: Answer }>(
    question: Promise<T>,
    refusedSaid = said,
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
      page.refused = refusedSaid(why);
      return null;
    } finally {
      page.busy = false;
      draw();
    }
  };
  const done = async (question: Promise<{ readonly answer: Answer }>, refusedSaid = said) =>
    (await ask(question, refusedSaid)) !== null;
  const shown = async <T>(reading: Promise<T>): Promise<T | null> => {
    try {
      return await afresh(reading);
    } catch (why) {
      refuse(unreadSaid(why));
      return null;
    }
  };

  return {
    choose,
    retry: () => void retry(),
    addLead: () => done(agents.addLead()),
    bringIn: (path) => done(agents.keep(id, path, "file"), outsideSaid),
    overwrite: (path) => done(agents.keep(id, path, "tisty")),
    putBack: (path, copy) => done(agents.putBack(id, path, copy)),
    copyRule: (to) => done(agents.copyRule(id, to)),
    moveSkill: (to) => done(agents.moveSkill(id, to)),
    takeOutHere: () => done(agents.setHere(id, false)),
    setHook: (on, distro) => done(agents.setHook(id, on, distro?.id)),
    setEntry: (one, what) => done(agents.setHookEntry(id, one, what)),
    tryHook(ended, distro) {
      const question = agents.runHook(id, distro?.id);
      question.then((tried) => tried.answer === "done" && ended(tried)).catch(() => undefined);
      void ask(question);
    },
    fileOf: (path, copy) => shown(agents.fileOf(id, path, copy)),
    async hookIn(distro) {
      try {
        return await afresh(agents.hookOf(id, distro.id));
      } catch (why) {
        refuse(said(why));
        return null;
      }
    },
    async copyText(text) {
      try {
        await afresh(copyText(text));
        return true;
      } catch (why) {
        refuse(said(why));
        return false;
      }
    },
    copyPath: (path) => void afresh(copyPath(path)).catch((why) => refuse(said(why))),
    openMenu: (path, x, y) => void afresh(openMenu(path, x, y)).catch((why) => refuse(said(why))),
  };
}

const into = document.getElementById("root");
if (into) void start(into);
