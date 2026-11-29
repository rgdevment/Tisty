import { attachPasted } from "./core";
import { saidPlainly } from "./refusal";

export const keptAll = async (tries: Promise<string>[], onError: (said: string) => void) => {
  const done = await Promise.allSettled(tries);
  const failed = done.find((one) => one.status === "rejected");
  if (failed) onError(saidPlainly(failed.reason));
  return done.flatMap((one) => (one.status === "fulfilled" ? [one.value] : [])).join("\n\n");
};

export const keptInTurn = async (
  tries: readonly (() => Promise<string>)[],
  onError: (said: string) => void,
) => {
  const done: Promise<string>[] = [];
  for (const next of tries) {
    const one = Promise.resolve().then(next);
    done.push(one);
    await one.catch(() => undefined);
  }
  return keptAll(done, onError);
};

// What fits in a document; a bigger one is refused before the window reads it into memory.
export const PASTED_UP_TO = 650 * 1024 * 1024;

const pastedOne = (one: File) => () =>
  one.size > PASTED_UP_TO
    ? Promise.reject({ code: "attachmentTooBig", name: "650 MB" })
    : one.arrayBuffer().then((bytes) => attachPasted(one.name, one.type, new Uint8Array(bytes)));

export const pastedKept = (files: readonly File[], onError: (said: string) => void) =>
  keptInTurn(files.map(pastedOne), onError);
