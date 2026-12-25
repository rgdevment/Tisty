import type { SheetChangedArgs } from "tisty-api";
import { hello, onAsked, Refused, saidOf } from "../sdk/bridge.ts";
import { letterOf, modKey } from "../sdk/keys.ts";
import type { To } from "./api/ideas.ts";
import { dropMarked, unmarkAll } from "./api/marked.ts";
import { openThere } from "./api/places.ts";
import { pointed } from "./api/pointed.ts";
import { type Keeper, keeping, type Sheet } from "./api/unsaved.ts";
import { type Among, type Change, dropped, type Note, rewritten } from "./core/board.ts";
import { born, carried, left, type Wall, wallOf } from "./core/wall.ts";
import { asFiled, asTask, KEPT_FOR_MS, notice } from "./ui/notice.ts";
import { type Actions, openSheet, type Trouble } from "./ui/wall.ts";
import { wordsIn } from "./words/index.ts";

interface Page {
  sheet: SheetChangedArgs | undefined;
  read: (Sheet & { readonly wall: Wall }) | null;
  trouble: Trouble | null;
  /** The key of the idea just added. */
  fresh: string | null;
  readsTasks: boolean;
}

const words = () => wordsIn(document.documentElement.lang);

const dayNamed = (day: string): string =>
  new Date(`${day}T12:00`).toLocaleDateString(document.documentElement.lang, { dateStyle: "long" });

export async function start(into: HTMLElement): Promise<void> {
  const page: Page = {
    sheet: undefined,
    read: null,
    trouble: null,
    fresh: null,
    readsTasks: false,
  };
  const draw = () => {
    if (!page.sheet?.doc) return;
    const { writable, today } = page.sheet;
    const isWhole = page.read === null || page.read.doc.print !== null;
    show({
      ...page,
      ...points.known(),
      sent: sent.now(),
      reading: !writable || !isWhole,
      isTooLong: writable && !isWhole,
      today,
      words: words(),
      language: document.documentElement.lang,
    });
  };
  const points = pointed(draw);
  const sent = notice(draw);
  const keep = keeping(
    (next, isFirst) => {
      if (isFirst) page.trouble = null;
      const wall = next.body === page.read?.body ? page.read.wall : wallOf(next.body);
      page.read = { ...next, wall };
      points.follow(next.doc.ideasFlagged, page.readsTasks);
      draw();
    },
    (doing, why) => {
      if (why !== null) {
        // First what became of the person's words, whatever the reason.
        const { unread, unkept, reasons } = words();
        const [first, own] = doing === "read" ? [unread, {}] : [unkept, reasons];
        const reason = saidOf(why, own);
        page.trouble = { of: doing, said: reason ? `${first}. ${reason}` : first };
      } else if (page.trouble?.of === doing) page.trouble = null;
      else return;
      draw();
    },
  );
  const show = openSheet(into, {
    ...actionsOf({ page, draw, points, sent, keep }),
    retry: () => void keep.now()?.look(),
  });
  const look = () => {
    if (!page.sheet?.doc) return;
    const mine = keep.of(page.sheet.doc);
    draw();
    void mine.look();
  };

  // Heard before waiting for anything, since Tisty tells each change once.
  onAsked("look.changed", draw);
  onAsked("sheet.changed", (next) => {
    page.sheet = next;
    look();
  });
  window.addEventListener("blur", () => void keep.now()?.flush());
  window.addEventListener("keydown", (event) => {
    if (!modKey(event) || event.shiftKey || event.altKey || letterOf(event) !== "s") return;
    event.preventDefault();
    if (!page.sheet?.writable) return;
    void keep
      .now()
      ?.flush()
      .then((isKept) => isKept && sent.tell({ text: words().kept }, KEPT_FOR_MS));
  });
  const met = await hello;
  page.readsTasks = met.permissions.includes("tasks.read");
  page.sheet ??= met.sheet;
  look();
}

interface With {
  readonly page: Page;
  readonly draw: () => void;
  readonly points: ReturnType<typeof pointed>;
  readonly sent: ReturnType<typeof notice>;
  readonly keep: ReturnType<typeof keeping>;
}

function actionsOf({ page, draw, points, sent, keep }: With): Omit<Actions, "retry"> {
  const change = (made: Change | null) => {
    if (!made) return;
    page.trouble = null;
    keep.now()?.change(made);
  };
  const run = async (work: (mine: Keeper) => Promise<void>) => {
    const mine = keep.now();
    if (!mine) return;
    // What is still not written is said until it is.
    if (page.trouble?.of !== "write") page.trouble = null;
    draw();
    await work(mine).catch((why: unknown) => {
      page.trouble = { of: "ask", said: saidOf(why, words().reasons) ?? words().lost };
      draw();
    });
  };
  const drop = (notes: readonly Note[], among?: Among) =>
    void run((mine) => dropMarked(mine, notes, among));
  const carry = (note: Note, to: To, where = "") =>
    void run(async (mine) => {
      const made = await mine.move(note, to).catch((why: unknown) => {
        const isDay = to.kind === "diary" && to.to !== undefined;
        if (!isDay || !(why instanceof Refused) || why.why !== "missing") throw why;
        page.trouble = { of: "ask", said: words().noDay };
        draw();
      });
      if (!made) return;
      if (!made.removed) page.trouble = { of: "ask", said: words().stayed };
      sent.tell(to.kind === "task" ? asTask(words(), made, note) : asFiled(words(), made, where));
    });

  return {
    add() {
      if (!page.read) return;
      const { key, change: made } = born(page.read.body, page.read.wall.notes);
      page.fresh = key;
      change(made);
    },
    move: (from, to) => change(page.read && carried(page.read.wall.hung, from, to)),
    write: ({ note, among }, text) => change(rewritten(note, text, among)),
    leave(one, text) {
      const isNew = page.fresh === one.key;
      page.fresh = null;
      change(left(one, text, isNew));
    },
    drop: ({ note, among }) => change(dropped(note, among)),
    toTask: (note) => carry(note, { kind: "task" }),
    toToday: (note) => carry(note, { kind: "diary" }, words().today),
    toDay: (note, day) => carry(note, { kind: "diary", to: day }, dayNamed(day)),
    toDoc: (note, { id }, title) => carry(note, { kind: "doc", to: id }, title),
    dropMarked: ({ note, among }) => drop([note], among),
    dropAllMarked: (notes) => drop(notes),
    unmark: (notes) => void run((mine) => unmarkAll(mine, notes)),
    wantsDocs: points.wantDocs,
    open: openThere,
  };
}

const into = document.getElementById("root");
if (into) void start(into);
