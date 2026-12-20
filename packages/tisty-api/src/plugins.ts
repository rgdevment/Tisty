// Why a call was refused. Tisty's own refusals (unknown, denied, invalid, busy, full, closed, unapproved, missing,
// too-big) never count against the plugin's health; closed: the person turned assistants off in Settings › Agents, so
// no plugin writes tasks either; full: its own store is at its limit; unapproved, missing and too-big: a file outside
// Tisty not approved, not there, or over what is read; timeout and stopped: the call ended unanswered.
export type Refusal =
  | "unknown"
  | "denied"
  | "invalid"
  | "timeout"
  | "busy"
  | "full"
  | "closed"
  | "failed"
  | "stopped"
  | "unapproved"
  | "missing"
  | "too-big";

// What a plugin's reads give back: only what its approved reach lets it see.
export interface Body {
  readonly text: string;
  readonly cut: boolean;
}

export interface TaskCard {
  readonly id: string;
  readonly title: string;
  readonly done: boolean;
  readonly list: string | null;
}

export interface StepCard {
  readonly id: string;
  readonly text: string;
  readonly done: boolean;
}

export interface TaskRead extends TaskCard {
  readonly description: string | null;
  readonly steps: readonly StepCard[];
  readonly page: Body | null;
}

export interface DocCard {
  readonly id: string;
  readonly title: string | null;
  readonly folder: string | null;
}

export interface DocRead extends DocCard {
  readonly body: Body;
}

// Up to 500 at a time, oldest first. While `next` is not null there are more: send it back as `after` for those that follow.
export interface Listed<Card> {
  readonly items: readonly Card[];
  readonly next: string | null;
}

export interface ReadMethods {
  "tasks.list": { args: { list?: string; after?: string }; value: Listed<TaskCard> };
  "tasks.get": { args: { id: string }; value: TaskRead };
  "docs.list": { args: { folder?: string; after?: string }; value: Listed<DocCard> };
  "docs.read": { args: { id: string }; value: DocRead };
}

// Writes on tasks, under tasks.write and within its lists, held to the same door as an assistant over MCP.
// On a task of the person's it may only leave a note; never tick, close or delete. Each returns the task's id;
// "closed" means the person turned assistants off in Settings › Agents, so no plugin writes either.
// A title or step is up to 500 characters, 50 steps a call, a note 10,000; a day is YYYY-MM-DD, or null to clear it.
export interface WriteMethods {
  "tasks.create": {
    args: { title: string; list?: string; steps?: string[] };
    value: { id: string };
  };
  "tasks.update": {
    args: {
      id: string;
      title?: string;
      day?: string | null;
      deadline?: string | null;
      list?: string;
    };
    value: { id: string };
  };
  "tasks.steps": {
    args: { id: string; add?: string[]; tick?: string[]; untick?: string[] };
    value: { id: string };
  };
  "tasks.note": { args: { id: string; body: string }; value: { id: string } };
}

// The plugin's own keys and values, kept by Tisty under store.own: a key is up to 128 characters,
// a value any JSON up to 64 KB, and the store up to 1 MB and 1000 keys; past that a set is refused as "full".
export interface StoreMethods {
  "store.get": { args: { key: string }; value: unknown };
  "store.set": { args: { key: string; value: unknown }; value: null };
  "store.delete": { args: { key: string }; value: boolean };
  "store.keys": { args: Record<string, never>; value: string[] };
}
