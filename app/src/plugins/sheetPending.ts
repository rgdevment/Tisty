import type { DocRead, DocWritten } from "tisty-api";
import { setAside } from "../keptAside";
import { holds, queued } from "../saving";
import { BridgeRefusal, type Method } from "./bridge";
import { called } from "./methods";

const READ = "docs.read";
const WRITE = "docs.write";
const TEXT_AT_MOST = 500_000;

interface Shown {
  readonly plugin: string;
  readonly doc: string;
  readonly file: string;
  readonly writable: () => boolean;
}

interface Pending {
  readonly say: Method["run"];
  readonly close: () => void;
}

const told = (args: unknown): string | null => {
  const text = (args as { text?: unknown } | null)?.text;
  if (text === null) return null;
  if (typeof text !== "string" || text.length > TEXT_AT_MOST) throw new BridgeRefusal("invalid");
  return text;
};

// What a sheet has typed and not written yet is held here too, so a page that goes takes no words with it: they are
// written as the plugin's own docs.write, judged by Rust like any other, and set aside for the person if that is refused.
export function pendingOn(shown: Shown, methods: Record<string, Method>): Pending {
  const { plugin, doc, file, writable } = shown;
  let text: string | null = null;
  let print: string | undefined;
  let over: string | undefined;
  let landed: string | undefined;
  let writing: Promise<unknown> = Promise.resolve();
  let sent = 0;
  let closed = false;

  const { [READ]: read, [WRITE]: write } = methods;
  methods[READ] = {
    ...read,
    run: async (args, ...rest) => {
      const said = (await read.run(args, ...rest)) as DocRead;
      if (said.id === doc) print = said.print;
      return said;
    },
  };
  methods[WRITE] = {
    ...write,
    run: (args, ...rest) => {
      const asked = args as { id?: unknown; print?: unknown; text?: unknown } | null;
      if (asked?.id !== doc) return write.run(args, ...rest);
      // Tisty wrote over the words this one was typed on: the page has yet to hear of the new print.
      const behind = over !== undefined && asked.print === over;
      if (behind && asked.text === landed) return Promise.resolve({ id: doc, print });
      sent += 1;
      const made = write.run(behind ? { ...asked, print } : args, ...rest).then((said) => {
        print = (said as DocWritten).print;
        landed = asked.text as string;
        if (text === landed) text = null;
        return said;
      });
      const work = made.finally(() => {
        sent -= 1;
      });
      writing = work.catch(() => undefined);
      return work;
    },
  };

  const flush = () => {
    if (text === null) return;
    const words = text;
    text = null;
    void queued(file, async () => {
      await writing;
      if (landed === words) return;
      try {
        const said = (await called(plugin, WRITE, { id: doc, print, text: words })) as DocWritten;
        over = print;
        print = said.print;
        landed = words;
      } catch {
        if (closed) setAside(file, words);
        else text ??= words;
      }
    });
  };
  const gone = holds(flush, { holding: () => text !== null });

  return {
    say: async (args) => {
      if (!writable()) throw new BridgeRefusal("denied");
      const said = told(args);
      text = said === landed && sent === 0 ? null : said;
      return null;
    },
    close: () => {
      closed = true;
      flush();
      gone();
    },
  };
}
