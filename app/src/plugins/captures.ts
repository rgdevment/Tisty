import type { PluginCapture, PluginCaptureWords } from "tisty-api";
import { brainstormOf } from "../api/documents";
import { chainOf, t, type Word } from "../locales";
import { stored } from "../stored";
import { BridgeRefusal } from "./bridge";
import type { Official } from "./went";

export const CAPTURE_METHOD = "capture.keep";

// What Rust says the open plugins add to the quick capture, with their words by language.
export interface CaptureModes {
  readonly plugin: string;
  readonly name: string;
  readonly official: boolean;
  readonly captures: readonly PluginCapture[];
  readonly locales: Readonly<
    Record<
      string,
      { readonly name?: string; readonly captures: Readonly<Record<string, PluginCaptureWords>> }
    >
  >;
}

export interface CaptureHanded {
  readonly ticket: string;
  readonly plugin: string;
  readonly mode: string;
  readonly text: string;
}

export type CaptureEnded =
  | { readonly how: "kept" }
  | { readonly how: "refused"; readonly said: string }
  | { readonly how: "off" }
  // No answer came: the words may be written or not.
  | { readonly how: "slow" }
  | { readonly how: "failed" };

export type ModeKey = `plugin:${string}/${string}`;

export interface CaptureMode extends PluginCapture {
  readonly key: ModeKey;
  readonly plugin: string;
  readonly name: string;
  readonly official: boolean;
}

export const IDEA_MODE = "plugin:ideas/idea" satisfies ModeKey;
export const DIARY_MODE = "plugin:diary/day" satisfies ModeKey;

const OFFICIAL: readonly {
  readonly key: ModeKey;
  readonly plugin: Official;
  readonly id: string;
  readonly icon: string;
  readonly name: Word;
  readonly title: Word;
  readonly hint: Word;
  readonly most?: number;
}[] = [
  {
    key: IDEA_MODE,
    plugin: "ideas",
    id: "idea",
    icon: "pencil",
    name: "welcomePluginIdeas",
    title: "modeIdea",
    hint: "jotIdea",
    most: 140,
  },
  {
    key: DIARY_MODE,
    plugin: "diary",
    id: "day",
    icon: "leaf",
    name: "welcomePluginDiary",
    title: "modeDiary",
    hint: "diaryWriting",
  },
];

/**
 * The modes of the capture, those of Ideas and the Diary first: each is there while the person wants its plugin,
 * open or not, so what they write in it is held until the plugin can take it, and never becomes something else.
 */
export const withOfficials = (
  added: readonly CaptureMode[],
  went: readonly Official[],
): CaptureMode[] => [
  ...OFFICIAL.filter((one) => !went.includes(one.plugin)).map(
    ({ name, title, hint, ...one }) =>
      added.find((mode) => mode.official && mode.key === one.key) ?? {
        ...one,
        name: t(name),
        title: t(title),
        hint: t(hint),
        to: t(name),
        official: true,
      },
  ),
  ...added.filter((mode) => !OFFICIAL.some((one) => one.key === mode.key)),
];

export const isPluginMode = (mode: string): mode is ModeKey => mode.startsWith("plugin:");

// In the spoken language, then in English, then the manifest's own words, as the rest of what a plugin shows.
export const modesOf = (
  open: readonly CaptureModes[],
  chain: readonly string[] = chainOf(),
): CaptureMode[] =>
  open.flatMap(({ plugin, name, official, captures, locales }) => {
    const said = chain.flatMap((tag) => locales[tag] ?? []);
    const called = said.find((one) => one.name !== undefined)?.name ?? name;
    return captures.map((one): CaptureMode => {
      const word = (key: keyof PluginCaptureWords): string =>
        said.map((words) => words.captures[one.id]?.[key]).find((w) => w !== undefined) ?? one[key];
      return {
        ...one,
        title: word("title"),
        hint: word("hint"),
        to: word("to"),
        key: `plugin:${plugin}/${one.id}`,
        plugin,
        name: called,
        official,
      };
    });
  });

// What was kept in a mode whose plugin has not said it wrote it, with the mode as it was: it outlives the capture
// being put away, Tisty closing, and the plugin itself.
export interface Unkept {
  readonly text: string;
  readonly mode: CaptureMode;
  /** Handed to its plugin with no word since, so it may be written already. */
  readonly sent?: boolean;
}

const sound = (key: string, one: unknown): one is Unkept => {
  const { text, mode } = (one ?? {}) as Partial<Unkept>;
  const words = [mode?.id, mode?.plugin, mode?.name, mode?.title, mode?.hint, mode?.to, mode?.icon];
  return (
    typeof text === "string" &&
    mode?.key === key &&
    words.every((word) => typeof word === "string") &&
    typeof mode.official === "boolean"
  );
};

export const unkept = stored<Readonly<Record<string, Unkept>>>("tisty.captures", (said) =>
  Object.fromEntries(
    Object.entries(said).filter((one): one is [string, Unkept] => sound(one[0], one[1])),
  ),
);

export const holdWords = (mode: CaptureMode, text: string, sent = false): void => {
  unkept.put({ ...unkept.current(), [mode.key]: { text, mode, sent } });
};

export const letWordsGo = (key: ModeKey): void => {
  const { [key]: _gone, ...rest } = unkept.current();
  unkept.put(rest);
};

// The words of an idea as the sheet reads them back once written.
const onSheet = (text: string): string =>
  text
    .trim()
    .split("\n")
    .map((line) => line.trimEnd())
    .join("\n");

// An idea may be written and Tisty close before hearing so: the newest on the sheet is not offered again.
export const letWrittenIdeasGo = async (): Promise<void> => {
  const held = Object.values(unkept.current()).filter(
    ({ mode }) => mode.official && mode.key === IDEA_MODE,
  );
  if (held.length === 0) return;
  const newest = (await brainstormOf())?.newest;
  for (const { text, mode } of held) {
    if (unkept.current()[mode.key]?.text !== text) continue;
    if (newest && onSheet(text) === onSheet(newest)) letWordsGo(mode.key);
  }
};

// Then any that still holds words though its plugin is gone.
export const withUnkept = (
  added: readonly CaptureMode[],
  held: Readonly<Record<string, Unkept>>,
): CaptureMode[] => [
  ...added,
  ...Object.values(held)
    .map((one) => one.mode)
    .filter((mode) => !added.some((one) => one.key === mode.key)),
];

const isRecord = (said: unknown): said is Readonly<Record<string, unknown>> =>
  typeof said === "object" && said !== null;

// Null alone says the words are kept: any other answer leaves them in the capture, since they may come twice but never be lost.
export const endedAs = (answer: unknown): CaptureEnded =>
  answer === null ? { how: "kept" } : { how: "failed" };

export const notKept = (error: unknown): CaptureEnded => {
  const theirs = error instanceof BridgeRefusal ? error.theirs : undefined;
  if (theirs?.message !== "unfit" || !isRecord(theirs.data)) return { how: "failed" };
  const { reason } = theirs.data;
  return typeof reason === "string" ? { how: "refused", said: reason } : { how: "failed" };
};
