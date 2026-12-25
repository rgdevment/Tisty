import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import { atItsEnd } from "../ui/pageClash";
import type { Act } from "../ui/pageMoving";
import { type PageWriting, turnsAnew, writtenOn } from "../ui/pageWriting";
import { laidOver } from "../ui/tableMeanwhile";

vi.setConfig({ testTimeout: 180_000 });

type Asked = Record<string, unknown>;
type Block = {
  readonly at: number;
  readonly end: number;
  readonly from: number;
  readonly to: number;
  readonly body: string;
};

const core = vi.hoisted(() => ({
  slow: false,
  waiting: [] as (() => void)[],
  answers: (_cmd: string, _args: Record<string, unknown>): unknown => null,
}));
const later = <T>(made: () => T): Promise<T> =>
  new Promise((done) => {
    const tell = () => done(made());
    if (core.slow) core.waiting.push(tell);
    else tell();
  });

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Asked = {}) => later(() => core.answers(cmd, args)),
  convertFileSrc: (path: string) => path,
}));

// Every fence of the language, as the core reads them: closed by as many ticks as it was opened with, or more.
const blocksIn = (text: string): Block[] => {
  const found: Block[] = [];
  let opened: { at: number; from: number; ticks: number } | null = null;
  let at = 0;
  for (const line of text.split("\n")) {
    const past = at + line.length + 1;
    const ticks = /^`{3,}/.exec(line)?.[0].length ?? 0;
    if (opened && ticks >= opened.ticks && /^`+\s*$/.test(line)) {
      const { at: start, from } = opened;
      found.push({ at: start, end: past - 1, from, to: at, body: text.slice(from, at) });
      opened = null;
    } else if (!opened && ticks) opened = { at, from: past, ticks };
    at = past;
  }
  return found;
};
const asRead = (said: string) => (said ? `${said}\n` : "");

// As `still_sought` and `at_place_sought` answer: what was opened is written over only where it still says so.
core.answers = (cmd, args) => {
  const text = String(args.text ?? "");
  const all = blocksIn(text);
  const nth = all[Number(args.nth)];
  if (cmd === "piece_in_place") return (all.find((one) => one.at === args.at) ?? nth)?.body ?? null;
  if (cmd !== "piece_put_back") return null;
  const alike = all.filter((one) => one.body === args.was);
  const inTurn = alike.length === 1 && nth?.body === args.was ? nth : undefined;
  const one = alike.find((it) => it.at === args.at) ?? inTurn;
  if (!one) return null;
  const now = asRead(String(args.now));
  const next = `${text.slice(0, one.from)}${now}${text.slice(one.to)}`;
  return blocksIn(next).find((it) => it.at === one.at)?.body === now ? next : null;
};

const drawnFrom = (text: string) => {
  const blocks = blocksIn(text);
  let at = 0;
  let html = "";
  for (const line of text.split("\n")) {
    const from = at;
    at += line.length + 1;
    const block = blocks.find((one) => one.at === from);
    if (block)
      html += `<figure class="plugin-block shows drawn" data-at="${block.at}-${block.end}" data-language="chart"></figure>`;
    if (!line || blocks.some((one) => from >= one.at && from < one.end)) continue;
    const span = `${from}-${from + line.length}`;
    const title = line.startsWith("# ");
    const words = title ? `${from + 2}-${from + line.length}` : span;
    const tag = title ? "h1" : "p";
    html += `<${tag} data-at="${span}"><span data-src="${words}">${line.replace("# ", "")}</span></${tag}>`;
  }
  return html;
};

const nameOf = (body: string) => /^id:(\w+)/.exec(body)?.[1] ?? "?";
const fenced = (body: string) => `\`\`\`chart\n${body}\n\`\`\`\n`;
const pageOf = (title: string, bodies: readonly string[]) =>
  `# ${title}\n\n${bodies.map((one) => `${fenced(one)}\n`).join("")}Fin\n`;

type Doc = { text: string; locked: boolean; readonly aside: string[] };

/** A window with two documents, whose core answers when it is told to, and that knows whose each word is. */
const windowOf = (first: string, second: string) => {
  const docs: Record<string, Doc> = {
    one: { text: first, locked: false, aside: [] },
    two: { text: second, locked: false, aside: [] },
  };
  const owners = new Map<string, { readonly doc: string; readonly name: string }>();
  const free = new Set<string>();
  const troubles: string[] = [];
  let here = "one";
  let text = first;
  let drawn = "";
  let writing: PageWriting | null = null;
  let many = 0;
  let doubled = false;
  let stops = () => {};

  const field = () => document.querySelector<HTMLTextAreaElement>(".in-place textarea");
  const figures = () => Array.from(document.querySelectorAll("figure.plugin-block"));
  const upToDate = () => drawn === text;
  const freed = (words: string, but = "") => {
    for (const token of owners.keys())
      if (words.includes(token) && !but.includes(token)) free.add(token);
  };
  const minted = (kind: "mine" | "theirs", name: string) => {
    many += 1;
    const token = `${kind}${many}.`;
    owners.set(token, { doc: here, name });
    return token;
  };

  const draws = () => {
    const sheet = document.querySelector(".page");
    if (!sheet || !writing) return;
    drawn = text;
    sheet.innerHTML = drawnFrom(text);
    writing.drawn();
  };

  // What goes aside is the whole document as its writer left it: every other block in it, and mine in its own or at the end.
  const keptAside = (name: string, words: string, asLeft: string) => {
    docs[name].aside.push(words);
    const left = blocksIn(words).map((one) => one.body);
    const missing = blocksIn(asLeft).filter(({ body }) => {
      const at = left.indexOf(body);
      if (at >= 0) left.splice(at, 1);
      return at < 0;
    });
    const mine = left.map(nameOf);
    for (const { body } of missing)
      if (!mine.includes(nameOf(body)))
        troubles.push(`what went aside is written over ${nameOf(body)}`);
  };

  const written = () => {
    const name = here;
    const doc = docs[name];
    const turns = turnsAnew();
    let asLeft: string | null = null;
    stops = () => {
      asLeft ??= text;
      writing?.stop();
    };
    writing = writtenOn(document, {
      turns,
      text: () => text,
      write: (next) => {
        text = next;
        if (!doc.locked) doc.text = next;
      },
      late: (was, next) => {
        const laid = doc.locked ? null : laidOver(was, next, doc.text);
        if (laid === null) return keptAside(name, next, was);
        doc.text = laid;
        if (here === name) text = laid;
      },
      aside: () => (words) => keptAside(name, words, asLeft ?? text),
      shown: () => {},
      redraw: (now) => {
        const own = writing;
        void later(() => {
          if (own === writing && now === text) draws();
        });
      },
      near: () => Promise.reject(new Error("no core here")),
      dressed: () => {},
      translator: { fromHtml: async () => "", fromText: async () => null },
      ask: () => {},
      blocks: () => {},
      acts: () => {},
    });
  };
  const shows = (name: string) => {
    here = name;
    text = docs[name].text;
    document.body.innerHTML = '<article class="page" tabindex="0"></article>';
    written();
    draws();
  };

  const outside = (next: string) => {
    if (docs[here].locked) return;
    const was = text;
    text = next;
    docs[here].text = next;
    writing?.outside(was, next);
  };
  const said = (name: string, line: string) => {
    const one = blocksIn(text).find(({ body }) => nameOf(body) === name);
    if (one) outside(`${text.slice(0, one.to)}${line}\n${text.slice(one.to)}`);
  };
  const names = () => blocksIn(text).map(({ body }) => nameOf(body));
  const pressed = (on: Element | null | undefined) =>
    on?.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 }));
  const key = (name: string, more: KeyboardEventInit = {}) =>
    field()?.dispatchEvent(
      new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true, ...more }),
    );
  const typedLine = (line: string) => {
    const area = field();
    if (!area) return;
    area.value += `\n${line}`;
    area.dispatchEvent(new Event("input", { bubbles: true }));
  };
  const choice = (label: string) =>
    Array.from(document.querySelectorAll<HTMLElement>(".in-place-clash button")).find(
      (one) => one.textContent === label,
    );

  const does = {
    opens: (nth: number) => {
      if (!docs[here].locked) pressed(figures()[nth % Math.max(1, figures().length)]);
    },
    types: () => {
      const area = field();
      if (area) typedLine(minted("mine", nameOf(area.value)));
    },
    typesWrong: () => typedLine("```"),
    escapes: () => void key("Escape"),
    saves: () => void key("s", { ctrlKey: true }),
    keepsMine: () => {
      const area = field();
      const asked = choice(t("inPlaceMine"));
      if (!area || !asked) return;
      const own = blocksIn(text).filter(({ body }) => nameOf(body) === nameOf(area.value));
      freed(own.map((one) => one.body).join(""), area.value);
      asked.click();
    },
    takesTheirs: () => {
      const area = field();
      const asked = choice(t("inPlaceTheirs"));
      if (!area || !asked) return;
      const mine = area.value;
      asked.click();
      freed(mine, text);
    },
    writtenOutside: (name: string) => {
      if (!docs[here].locked && names().includes(name)) said(name, minted("theirs", name));
    },
    addedAbove: (body: string) => outside(text.replace("\n\n", `\n\n${fenced(body)}\n`)),
    emptied: () => {
      freed(text);
      outside("# T\n\nFin\n");
    },
    paragraph: () =>
      !docs[here].locked && outside(text.replace("Fin\n", `Fin\n\n${minted("theirs", "")}\n`)),
    acts: (nth: number, act: Act) => {
      if (!upToDate() || docs[here].locked) return;
      const top = figures()[nth % Math.max(1, figures().length)];
      if (!top) return;
      if (act === "double") doubled = true;
      if (act === "drop") freed(blocksIn(text)[figures().indexOf(top)].body);
      writing?.unitActed(top, act);
    },
    goes: () => {
      stops();
      shows(here === "one" ? "two" : "one");
    },
    locks: () => {
      stops();
      writing = null;
      docs[here].locked = true;
    },
  };

  const answered = async (nth = 0) => {
    core.waiting.splice(nth % Math.max(1, core.waiting.length), 1)[0]?.();
    await vi.advanceTimersByTimeAsync(0);
  };
  const settled = async () => {
    for (let quiet = 0; quiet < 3; quiet += 1) {
      while (core.waiting.length) {
        await answered();
        quiet = 0;
      }
      await vi.advanceTimersByTimeAsync(250);
    }
  };

  /** Every word that nobody let go is once in its own block, in the open field or among those kept aside, and nowhere else. */
  const trouble = (): string | null => {
    for (const [name, doc] of Object.entries(docs))
      for (const words of [doc.text, ...doc.aside])
        for (const { body } of blocksIn(words))
          for (const [token, own] of owners)
            if (body.includes(token) && (own.name !== nameOf(body) || own.doc !== name))
              troubles.push(`${token} of ${own.name} is in ${nameOf(body)} of ${name}`);
    const area = field();
    for (const [token, { doc }] of owners) {
      const places = [docs[doc].text, ...docs[doc].aside, doc === here ? (area?.value ?? "") : ""];
      if (!free.has(token) && !places.some((one) => one.includes(token)))
        troubles.push(`${token} is lost`);
    }
    if (!doubled)
      for (const { text: words } of Object.values(docs))
        for (const token of owners.keys())
          if (words.split(token).length > 2) troubles.push(`${token} is there twice`);
    return troubles[0] ?? null;
  };

  shows("one");
  return {
    ...{ does, answered, settled, trouble, field, names, docs },
    opened: () => nameOf(field()?.value ?? ""),
    writing: () => writing as PageWriting,
    text: () => text,
    outside,
    ends: () => stops(),
  };
};
type Window = ReturnType<typeof windowOf>;

let shown: Window | null = null;
beforeEach(() => {
  vi.useFakeTimers();
  core.slow = false;
  core.waiting.length = 0;
});
afterEach(() => {
  shown?.ends();
  shown = null;
  document.body.innerHTML = "";
  vi.useRealTimers();
});

const NEIGHBOURS = {
  alone: ["id:A"],
  "with a twin": ["id:A", "id:A"],
  "with another as long": ["id:A", "id:B"],
} as const;

const STATES: Record<string, (one: Window) => Promise<void>> = {
  untouched: async () => {},
  "just written": async (one) => one.does.types(),
  "written and ready to go in": async (one) => {
    one.does.types();
    await vi.advanceTimersByTimeAsync(300);
  },
  "told that both changed": async (one) => {
    one.does.types();
    one.does.writtenOutside("A");
    await one.settled();
  },
  "given back once to be mended": async (one) => {
    one.does.types();
    one.does.typesWrong();
    one.does.escapes();
    await one.settled();
  },
};

type Door = Readonly<Record<string, (one: Window) => unknown>> | string;

const AS_MOVED =
  "it writes through the same hand as `unitActed`, and the open words hold the caret";
const DOORS: Record<keyof PageWriting, Door> = {
  unitActed: {
    "moved down": (one) => one.does.acts(0, "down"),
    "moved up": (one) => one.does.acts(1, "up"),
    doubled: (one) => one.does.acts(0, "double"),
    "taken out": (one) => one.does.acts(0, "drop"),
    "taken out, and another put there": (one) => {
      one.does.acts(0, "drop");
      one.does.addedAbove("id:C");
    },
    "its neighbour taken out": (one) => one.names().length > 1 && one.does.acts(1, "drop"),
  },
  rewrite: {
    "words above": (one) => one.writing().rewrite(one.text().replace("\n\n", "\n\nAntes\n\n")),
    "undone after": (one) => {
      one.writing().rewrite(one.text().replace("\n\n", "\n\nAntes\n\n"));
      one.writing().undo();
    },
  },
  undo: "a row of `rewrite` takes back what it wrote",
  redo: "it goes the way of `undo`",
  outside: {
    "its own block": (one) => one.does.writtenOutside("A"),
    "its own block twice": (one) => {
      one.does.writtenOutside("A");
      one.does.writtenOutside("A");
    },
    "its own block and the words below": (one) => {
      const [own] = one.docs.one.text.match(/id:A\n/) ?? [];
      one.outside(
        one
          .text()
          .replace(own ?? "", "id:A\nmore\n")
          .replace("Fin\n", "Fin, y más\n"),
      );
    },
    "a block above": (one) => one.does.addedAbove("id:C"),
    "one more like it above": (one) => one.does.addedAbove("id:A"),
    "its own block and one more above, at once": (one) => {
      const [own] = one.text().match(/id:A\n/) ?? [];
      one.outside(one.text().replace(own ?? "", "id:C\n```\n\n```chart\nid:A\nmore\n"));
    },
    "words below": (one) => one.does.paragraph(),
    "all of it gone": (one) => one.does.emptied(),
  },
  heldAcross: "it only measures; the words it is told of are drawn next, and heard then",
  stop: {
    "another document": (one) => one.does.goes(),
    "locked meanwhile": (one) => one.does.locks(),
  },
  fieldHanded: { "Tisty closing": (one) => one.writing().fieldHanded() },
  slashed: AS_MOVED,
  begin: AS_MOVED,
  hintWords: AS_MOVED,
  format: AS_MOVED,
  typed: AS_MOVED,
  held: AS_MOVED,
  plainNext: "it writes nothing",
  drawn: "every redrawing of the bench goes through it",
  fieldOpen: "it only answers",
  formattable: "it only answers",
  caretAt: "it only answers",
  placeAt: "it moves the caret alone",
  choiceHeld: "it only answers; what it cuts goes the way of `format`",
  choseAll: "it only chooses",
  text: "it only answers",
};

const LEAVES: Record<string, (one: Window) => Promise<void>> = {
  "with Escape": async (one) => {
    for (let times = 0; times < 2; times += 1) {
      one.does.escapes();
      await one.settled();
    }
  },
  "saving its own": async (one) => {
    one.does.keepsMine();
    await one.settled();
    one.does.escapes();
  },
  "for another document": async (one) => one.does.goes(),
};

const rows = Object.values(DOORS).flatMap((door) =>
  typeof door === "string" ? [] : Object.entries(door),
);

describe.each(Object.keys(NEIGHBOURS) as (keyof typeof NEIGHBOURS)[])(
  "a block open %s, whatever door its document changes through",
  (beside) => {
    describe.each(Object.keys(STATES))("%s", (state) => {
      it.each(rows)("%s", async (_, door) => {
        for (const leave of Object.values(LEAVES))
          for (const slow of [false, true]) {
            const one = windowOf(pageOf("T", NEIGHBOURS[beside]), pageOf("Otra", ["id:Z"]));
            shown = one;
            one.does.opens(0);
            await one.settled();
            expect(one.field()?.value).toBe("id:A");
            await STATES[state](one);

            core.slow = slow;
            void door(one);
            if (!slow) await one.settled();
            await leave(one);
            await one.settled();
            one.ends();
            await one.settled();
            core.slow = false;
            expect(one.trouble()).toBeNull();
          }
      });
    });
  },
);

describe("words still on their way as their document is opened again", () => {
  it.each([
    [1, "up"],
    [0, "down"],
  ] as const)("land in their own block when block %i is moved %s", async (nth, way) => {
    const one = windowOf(pageOf("T", ["id:A", "id:B"]), pageOf("Otra", ["id:Z"]));
    shown = one;
    one.does.opens(1);
    await one.settled();
    core.slow = true;
    one.does.types();
    one.does.goes();
    one.does.goes();
    one.does.acts(nth, way);
    await one.settled();
    core.slow = false;
    expect(one.names()).toEqual(["B", "A"]);
    expect(one.trouble()).toBeNull();
    expect(blocksIn(one.text())[0].body).toBe("id:B\nmine1.\n");
  });
});

const mulberry32 = (seed: number) => {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let mixed = Math.imul(state ^ (state >>> 15), 1 | state);
    mixed = (mixed + Math.imul(mixed ^ (mixed >>> 7), 61 | mixed)) ^ mixed;
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
};

const SEEDS = 500;
const STEPS = 40;
const MOVES: Record<string, (one: Window, pick: (many: number) => number) => unknown> = {
  opens: (one, pick) => one.does.opens(pick(4)),
  types: (one) => one.does.types(),
  typesAgain: (one) => one.does.types(),
  typesWrong: (one, pick) => pick(4) === 0 && one.does.typesWrong(),
  escapes: (one) => one.does.escapes(),
  saves: (one) => one.does.saves(),
  keepsMine: (one) => one.does.keepsMine(),
  takesTheirs: (one) => one.does.takesTheirs(),
  writtenOutside: (one, pick) => one.does.writtenOutside(["A", "B", "Z"][pick(3)]),
  addedAbove: (one, pick) => pick(3) === 0 && one.does.addedAbove(["id:C", "id:A"][pick(2)]),
  paragraph: (one) => one.does.paragraph(),
  acts: (one, pick) =>
    one.does.acts(pick(4), (["down", "up", "double", "drop"] as const)[pick(4) || pick(3)]),
  closes: (one) => void one.writing()?.fieldHanded(),
  goes: (one, pick) => pick(3) === 0 && one.does.goes(),
  comesBack: (one, pick) => {
    if (pick(3) !== 0) return;
    one.does.goes();
    one.does.goes();
  },
  locks: (one, pick) => pick(12) === 0 && one.does.locks(),
  clashes: async (one) => {
    if (!one.field()) return;
    one.does.types();
    one.does.writtenOutside(one.opened());
    await one.settled();
  },
  rests: () => vi.advanceTimersByTimeAsync(250),
  answered: (one, pick) => one.answered(pick(5)),
  answeredAgain: (one, pick) => one.answered(pick(5)),
};

const walked = async (steps: readonly (readonly [string, number])[]): Promise<string | null> => {
  const one = windowOf(pageOf("T", ["id:A", "id:B"]), pageOf("Otra", ["id:Z", "id:A"]));
  shown = one;
  core.slow = true;
  for (const [move, seed] of steps) {
    const random = mulberry32(seed);
    await MOVES[move](one, (many) => Math.floor(random() * many));
    await vi.advanceTimersByTimeAsync(0);
  }
  await one.settled();
  one.ends();
  await one.settled();
  core.slow = false;
  return one.trouble();
};

const smallest = async (steps: readonly (readonly [string, number])[]) => {
  let small = steps;
  for (let at = 0; at < small.length; ) {
    const fewer = small.filter((_, nth) => nth !== at);
    if (await walked(fewer)) small = fewer;
    else at += 1;
  }
  return small;
};

describe("the words of open blocks, whatever happens and in whatever order the core answers", () => {
  it("are never lost, nor put over those of another", async () => {
    const moves = Object.keys(MOVES);
    for (let seed = 1; seed <= SEEDS; seed += 1) {
      const random = mulberry32(seed);
      const steps = Array.from(
        { length: STEPS },
        () => [moves[Math.floor(random() * moves.length)], Math.floor(random() * 2 ** 31)] as const,
      );
      if (!(await walked([["opens", 0], ["answered", 0], ...steps]))) continue;
      const small = await smallest([["opens", 0], ["answered", 0], ...steps]);
      expect.fail(`seed ${seed}, ${JSON.stringify(small)}: ${await walked(small)}`);
    }
  });
});

describe("words set at the end of a document", () => {
  it("stay in one fence, whatever ticks they carry", () => {
    const next = atItsEnd("# T\n", "block", "chart", "id:A\n````\nmine");
    expect(blocksIn(next).map((one) => one.body)).toEqual(["id:A\n````\nmine\n"]);
  });
});
