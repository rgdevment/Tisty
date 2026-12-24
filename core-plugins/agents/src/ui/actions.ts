import type { AgentWhom, HookEntry, HookLook, HookTried } from "tisty-api";
import type { Asked } from "../core/asking.ts";
import type { CardRead, Compared, Plan, Rights } from "../core/card.ts";
import type { Distro } from "../core/hook-rules.ts";
import type { Words } from "../words/index.ts";
import type { Folding } from "./folding.ts";

/**
 * What a person can do on the card of one document. What asks them says whether it was done; what reads gives null once it
 * has told them why it could not.
 */
export interface Actions {
  /** Reads again what could not be read. */
  retry(): void;
  addLead(): Promise<boolean>;
  bringIn(path: string): Promise<boolean>;
  overwrite(path: string): Promise<boolean>;
  putBack(path: string, copy: number): Promise<boolean>;
  copyRule(to: string): Promise<boolean>;
  moveSkill(to: AgentWhom): Promise<boolean>;
  takeOutHere(): Promise<boolean>;
  setHook(on: boolean, distro?: Distro): Promise<boolean>;
  setEntry(one: HookEntry, what: "take" | "return" | "forget"): Promise<boolean>;
  /** Runs a hook once. `ended` hears how, as soon as it does. */
  tryHook(ended: (tried: HookTried) => void, distro?: Distro): void;
  fileOf(path: string, copy?: number): Promise<string | null>;
  hookIn(distro: Distro): Promise<HookLook | null>;
  /** Thinks of giving the skill to someone else, or null once they no longer do. */
  choose(to: AgentWhom | null): void;
  copyText(text: string): Promise<boolean>;
  copyPath(path: string): void;
  openMenu(path: string, x: number, y: number): void;
}

/** What each part of a card is made with. */
export interface With {
  readonly act: Actions;
  readonly fold: Folding;
  /** Draws the card again, after something only its parts know has changed. */
  redraw(): void;
}

/** What each part of a card draws. */
export interface Now {
  readonly read: CardRead;
  readonly rights: Rights;
  /** Why it is not known how the hook stands, or null. */
  readonly hookUnread: string | null;
  /** Whether something asked is still on its way. */
  readonly busy: boolean;
  /** How each file that moved outside differs, by its path, once it is compared. */
  compared(path: string): Asked<Compared> | null;
  /** What the choice they are thinking of would change. */
  readonly plan: Asked<Plan> | null;
  readonly words: Words;
}
