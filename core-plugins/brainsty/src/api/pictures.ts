import { call } from "../../sdk/bridge.ts";

// Reads take turns two at a time, so one is always left for the card of what the person picks.
const PICTURES_AT_ONCE = 1;

const made = new Map<string, Promise<string>>();
const waiting: (() => void)[] = [];
let asking = 0;

function askLatest() {
  while (asking < PICTURES_AT_ONCE) {
    const ask = waiting.pop();
    if (!ask) return;
    asking += 1;
    ask();
  }
}

const inTurn = <T>(ask: () => Promise<T>): Promise<T> =>
  new Promise((done, refuse) => {
    waiting.push(() => {
      ask()
        .then(done, refuse)
        .finally(() => {
          asking -= 1;
          askLatest();
        });
    });
    askLatest();
  });

// A picture is asked of Tisty once, as a picture made anew from the file's own pixels.
export function pictureOf(reference: string): Promise<string> {
  const had = made.get(reference);
  if (had) return had;
  const asked = inTurn(() => call("links.getPreview", { id: reference })).then((said) => {
    if (!said) throw new Error("no picture");
    return said.image;
  });
  asked.catch(() => made.delete(reference));
  made.set(reference, asked);
  return asked;
}
