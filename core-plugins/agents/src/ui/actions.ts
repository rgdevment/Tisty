import type { AgentLine, AgentWhom, HookEntry, HookLook, HookTried, SkillFolder } from "tisty-api";
import type { CardRead, Rights } from "../core/card.ts";
import type { Distro } from "../core/hook-rules.ts";
import type { Words } from "../words/index.ts";
import type { Folding } from "./folding.ts";

export interface Compared {
  readonly lines: readonly AgentLine[];
  /** Whether there are more lines than the ones compared. */
  readonly cut: boolean;
  /** Why it could not be compared, or null. */
  readonly unseen: string | null;
}

/**
 * What a person can do on the card of one document. What asks them says whether it was done; what reads gives null once it
 * has told them why it could not.
 */
export interface Actions {
  addLead(): Promise<boolean>;
  bringIn(path: string): Promise<boolean>;
  overwrite(path: string): Promise<boolean>;
  putBack(path: string, copy: number): Promise<boolean>;
  copyRule(to: string): Promise<boolean>;
  moveSkill(to: AgentWhom): Promise<boolean>;
  takeOutHere(): Promise<boolean>;
  setHook(on: boolean, distro?: Distro): Promise<boolean>;
  setEntry(one: HookEntry, what: "take" | "return" | "forget"): Promise<boolean>;
  tryHook(distro?: Distro): Promise<HookTried | null>;
  compare(path: string): Promise<Compared>;
  fileOf(path: string, copy?: number): Promise<string | null>;
  hookIn(distro: Distro): Promise<HookLook | null>;
  planOf(name: string, to: AgentWhom, from: AgentWhom): Promise<readonly SkillFolder[] | null>;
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
  /** Whether something asked is still on its way. */
  readonly busy: boolean;
  /** How many times Tisty has said the document changed. */
  readonly turn: number;
  readonly words: Words;
}
