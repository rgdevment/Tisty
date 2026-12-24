import type { AgentDoc, CardChangedArgs, HookLook, HookMeter, SkillMeter } from "tisty-api";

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
