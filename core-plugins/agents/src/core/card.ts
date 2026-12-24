import type {
  AgentDoc,
  AgentLine,
  AgentWhom,
  CardChangedArgs,
  HookLook,
  HookMeter,
  SkillFolder,
  SkillMeter,
} from "tisty-api";

/** How a hook stands and how it has run. */
export interface Hooked {
  readonly look: HookLook;
  readonly meter?: HookMeter;
  readonly measured: boolean;
}

/** All a card reads of its document. */
export interface CardRead {
  readonly doc: AgentDoc;
  readonly body: string;
  readonly meter?: SkillMeter;
  readonly hook?: Hooked;
  /** What came instead of how the hook stands, when it could not be read. */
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
  /** Whom it would be for. */
  readonly to: AgentWhom;
  readonly folders: readonly SkillFolder[];
  /** Why it could not be known, or null. */
  readonly unseen: string | null;
}

/** What the person let the plugin do, on a document that may be locked. */
export interface Rights {
  readonly write: boolean;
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
  hooks: !locked && granted.includes("agents.hooks"),
  choose: !locked && granted.includes("agents.resolve"),
  see: granted.includes("agents.resolve"),
  copy: granted.includes("ui.copy"),
});
