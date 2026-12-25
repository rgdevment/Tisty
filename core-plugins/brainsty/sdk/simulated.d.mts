import type { TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { Hello, Look, PluginMethods, Refusal, TistyMethods } from "tisty-api";

type Refuses = () => never;
type Answer<M extends keyof TistyMethods> =
  | TistyMethods[M]["value"]
  | Refuses
  | ((
      args: TistyMethods[M]["args"],
    ) => TistyMethods[M]["value"] | Promise<TistyMethods[M]["value"]>);

/** What Tisty answers to each call; one left out gets the answer of a Tisty with nothing written yet. */
export type Answers = { readonly [M in keyof TistyMethods]?: Answer<M> };

export interface Asked {
  readonly method: string;
  readonly args: unknown;
  readonly refused: Refusal | null;
}

export interface Told {
  readonly ok: boolean;
  readonly value: unknown;
  readonly refused: { readonly message: string; readonly data: unknown } | null;
}

export interface Mine {
  /** What the plugin asked Tisty, in order. */
  readonly calls: readonly Asked[];
  /** What it asked of one call, in order. */
  asked(method: keyof TistyMethods): readonly Asked[];
  /**
   * Opens a page of the package. `index.html` is the one that runs the commands. A file that is two
   * pages, as a block and its window, says which: `{ page: "block-window" }`. A sheet may show
   * another document, or none yet: `{ sheet: { doc: null } }`. A view may be opened beside a task or
   * a document: `{ near: "2026-01-01-trip.md" }`, told only if the plugin may read it.
   */
  open(
    entry: string,
    how?: { page?: Hello["page"]; sheet?: Partial<NonNullable<Hello["sheet"]>>; near?: string },
  ): Promise<Frame>;
  /** Asks a page what Tisty would. */
  ask<M extends keyof PluginMethods>(
    page: Frame,
    method: M,
    args: PluginMethods[M]["args"],
  ): Promise<Told>;
  /** Runs a command of the manifest, on what the person ran it, and tells whether it was done. */
  command(id: string, on?: Omit<PluginMethods["command.run"]["args"], "command">): Promise<boolean>;
}

/** Opens the package your build left in a Tisty that is not the app, without the permissions you name. */
export function tisty(
  t: TestContext,
  how?: {
    without?: readonly string[];
    answers?: Answers;
    language?: string;
    /** The file of each library Tisty lends, by its name in `uses`. Without it the page gets one that draws a square. */
    uses?: Readonly<Record<string, string>>;
  },
): Promise<Mine>;

/** Waits until it is so, for five seconds at most: what a page asks or draws comes a moment after what set it off. */
export function eventually(isSo: () => boolean | Promise<boolean>, what: string): Promise<void>;

/** An answer that refuses the call. */
export function refuses(why: Refusal, data?: object): Refuses;

/** What Tisty wears, in a language of its own. */
export function lookIn(language: string): Look;
