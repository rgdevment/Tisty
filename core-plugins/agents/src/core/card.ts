import type {
  AgentDoc,
  AgentLine,
  CardChangedArgs,
  HookLook,
  HookMeter,
  SkillFolder,
  SkillMeter,
} from "tisty-api";

export interface Hooked {
  readonly look: HookLook;
  readonly meter?: HookMeter;
  readonly measured: boolean;
}

export interface CardRead {
  readonly doc: AgentDoc;
  /** Null when it could not be read, and why in `bodyFailed`: the rest of the card stands without it. */
  readonly body: string | null;
  readonly bodyFailed?: unknown;
  readonly meter?: SkillMeter;
  readonly hook?: Hooked;
  readonly hookFailed?: unknown;
}

/** How a file differs from what Tisty has of it. */
export interface Compared {
  readonly lines: readonly AgentLine[];
  /** Whether there are more lines than the ones compared. */
  readonly cut: boolean;
  /** Why it could not be compared, or null. */
  readonly unseen: string | null;
}

/** What would change in each folder if a skill were for someone else. */
export interface Plan {
  readonly folders: readonly SkillFolder[];
  /** Why it could not be known, or null. */
  readonly unseen: string | null;
}

/** What the person let the plugin do, on a document that may be locked: a lock keeps its words, and only them. */
export interface Rights {
  /** Whether it may change this document or whom it is for. */
  readonly write: boolean;
  /** Whether it may write in other documents and files on its account. */
  readonly spread: boolean;
  readonly hooks: boolean;
  readonly choose: boolean;
  readonly see: boolean;
  readonly copy: boolean;
}

export const rightsOf = (
  { locked }: Pick<CardChangedArgs, "locked">,
  granted: readonly string[],
): Rights => ({
  write: !locked && granted.includes("agents.write"),
  spread: granted.includes("agents.write"),
  hooks: granted.includes("agents.hooks"),
  choose: !locked && granted.includes("agents.resolve"),
  see: granted.includes("agents.resolve"),
  copy: granted.includes("ui.copy"),
});
