// The real Docs around the real Sheet: what the window does while the words rest, saves them and reads them back.
import "tisty-editor/tokens.css";
import "/src/index.css";
import { createElement, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

const BRIDGED = new Set(["doc_placed", "doc_drawn", "doc_placed_near", "piece_in_place", "piece_put_back", "table_edit", "table_written", "table_canon"]);
const DRAWN = new Set(["doc_placed", "doc_drawn"]);

const errors: string[] = [];
const told: string[] = [];
const noted = (where: string) => (event: ErrorEvent | PromiseRejectionEvent) => {
  const why = "reason" in event ? event.reason : (event.error ?? event.message);
  errors.push(`${where}: ${why?.stack ?? why}`);
};
window.addEventListener("error", noted("window"));
window.addEventListener("unhandledrejection", noted("window"));

const SAVE_MS = 60;
const disk = new Map<string, string>();
const printed = new Map<string, string>();
let prints = 0;
const titleOf = (body: string) => /^# (.*)$/m.exec(body)?.[1]?.trim() ?? "";
const settled = (body: string) => (body === "" || body.endsWith("\n") ? body : `${body}\n`);
const kept = (id: string, body: string) => {
  disk.set(id, settled(body));
  prints += 1;
  printed.set(id, `print-${prints}`);
  return { id, title: titleOf(body), print: printed.get(id) };
};
const later = () => new Promise((done) => setTimeout(done, SAVE_MS));
let refusing: string | null = null;
const landing = new Set<() => void>();
const landed = <T,>(saved: T) => {
  setTimeout(() => {
    for (const told of landing) told();
  }, SAVE_MS);
  return saved;
};

const answered = async (cmd: string, args: Record<string, unknown>) => {
  const id = String(args?.id ?? "");
  if (cmd === "doc_read") return disk.get(id) ?? "";
  if (cmd === "doc_opened") return { body: disk.get(id) ?? "", print: printed.get(id) ?? "" };
  if (cmd === "doc_write" && refusing) return later().then(() => Promise.reject({ code: refusing }));
  if (cmd === "doc_write") return later().then(() => landed(kept(id, String(args.body))));
  if (cmd === "doc_merge")
    return later().then(() => ({ ...kept(id, String(args.mine)), body: String(args.mine) }));
  return null;
};

let awaited = 0;

Object.assign(window, {
  __TAURI_INTERNALS__: {
    invoke: async (cmd: string, args: Record<string, unknown>) => {
      if (!BRIDGED.has(cmd)) return answered(cmd, args);
      awaited += 1;
      try {
        const answer = await fetch("/bridge", { method: "POST", body: JSON.stringify({ cmd, args }) });
        const said = await answer.json();
        if (said && typeof said === "object" && "refused" in said)
          throw new Error(`the core refused ${cmd}: ${said.refused}`);
        return DRAWN.has(cmd) ? new TextEncoder().encode(said).buffer : said;
      } finally {
        awaited -= 1;
      }
    },
    transformCallback: () => 0,
    convertFileSrc: (path: string) => path,
    metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main" } },
  },
  __TAURI_EVENT_PLUGIN_INTERNALS__: { unregisterListener: () => {} },
});

const { drawnBy, pictured } = await import("./drawing.ts");
const { default: Docs } = await import("/src/ui/Docs.tsx");
const { DeskProvider } = await import("/src/desk.tsx");
const { t } = await import("/src/locales.ts");
const { unnavigated } = await import("/src/unnavigated.ts");
const { leftUnsaved } = await import("/src/saving.ts");
const { asideWords } = await import("/src/keptAside.ts");
window.addEventListener("keydown", unnavigated);

const desk = new Proxy({}, { get: () => () => {} });

let count = 0;
let root: ReturnType<typeof createRoot> | null = null;
let file = "";
// The other document of the window, for what a case leaves half done as it goes there.
const OTHER = "other-0002";
const OTHER_WORDS = "# Otro\n\nLo del otro.\n";
let goTo: (id: string) => void = () => {};

type Filed = { id: string; file: string; title: string; folder: null; archived: false; away: false };

const Held = ({ first }: { readonly first: Filed }) => {
  const [known, setKnown] = useState<Filed[]>([first, { ...first, id: OTHER, file: OTHER, title: titleOf(OTHER_WORDS) }]);
  const [shown, setShown] = useState(first.file);
  goTo = setShown;
  const [rounds, setRounds] = useState(0);
  useEffect(() => {
    const round = () => setRounds((many) => many + 1);
    landing.add(round);
    return () => {
      landing.delete(round);
    };
  }, []);
  const renamed = ({ id, title }: { id: string; title: string }) =>
    setKnown((all) => all.map((one) => (one.file === id ? { ...one, title } : one)));
  const failed = (problem: unknown) => {
    // Told on purpose, and no error: the cell's words are kept aside for the document they were typed in.
    if (problem === t("tableKept")) return;
    errors.push(`docs: ${problem instanceof Error ? problem.message : JSON.stringify(problem)}`);
  };
  return createElement(
    DeskProvider,
    { value: desk as never },
    createElement(Docs, { open: shown, known, fresh: rounds, onKept: renamed, onError: failed }),
  );
};

const open = async (doc: string) => {
  root?.unmount();
  document.getElementById("root")?.replaceChildren();
  errors.length = 0;
  told.length = 0;
  refusing = null;
  count += 1;
  file = `case${count}-0001`;
  kept(file, doc);
  kept(OTHER, OTHER_WORDS);
  const holder = document.createElement("div");
  holder.style.cssText = "display:flex;flex-direction:column;width:900px;height:760px";
  document.getElementById("root")?.append(holder);
  root = createRoot(holder);
  const first: Filed = { id: file, file, title: titleOf(doc), folder: null, archived: false, away: false };
  root.render(createElement(Held, { key: count, first }));
  const shownPage = () =>
    holder.querySelector("iframe")?.contentDocument?.querySelector(".page[contenteditable='true']");
  const until = Date.now() + 20_000;
  while (!shownPage()) {
    if (Date.now() > until) throw new Error("the document never opened a page to write on");
    await new Promise((done) => setTimeout(done, 20));
  }
  await pictured(() => holder.querySelector("iframe")?.contentDocument);
};

Object.assign(window, {
  engines: {
    open,
    drawnBy,
    drawn: () => awaited === 0,
    text: () => disk.get(file) ?? "",
    leave: () => goTo(OTHER),
    shut: () => root?.unmount(),
    close: async () => {
      const unsaved = await leftUnsaved();
      root?.unmount();
      return unsaved;
    },
    aside: () => asideWords(file) ?? "",
    fromOutside: (words: string) => {
      landed(kept(file, words));
    },
    otherKept: () => disk.get(OTHER) === OTHER_WORDS,
    shown: () =>
      document.querySelector("iframe")?.contentDocument?.querySelector<HTMLElement>(".page")?.innerText ?? "",
    errors: () => [...errors],
    consistent: async () => "ok",
    heard: () => [],
    refuse: (code: string | null) => {
      refusing = code;
    },
    tell: (said: string) => {
      told.push(said);
    },
    told: () => [...told],
    hear: () => {},
  },
  enginesReady: true,
});
