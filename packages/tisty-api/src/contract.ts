// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
/** Words that may be cut. */
export interface Body {
  /** Whether there was more than fits. */
  readonly cut: boolean;
  /** The words, up to 200,000 characters. */
  readonly text: string;
}

/** A document with its words. */
export interface DocRead {
  /** What the document says, in Markdown. */
  readonly body: Body;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document. */
  readonly id: string;
  /** Its title, or null when it has none. */
  readonly title: string | null;
}

export interface DocsReadArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
}

/** Why a call was refused. None of them counts against the plugin. */
export type Refusal =
  /** Tisty has no such method. */
  | "unknown"
  /** The arguments are not what the method takes. */
  | "invalid"
  /** Tisty could not do it. */
  | "failed"
  /** The plugin lacks the permission, or what it asks for is out of its reach. */
  | "denied"
  /** Too many calls of the plugin are running, or it asks again too soon. */
  | "busy"
  /** The call took longer than its limit. */
  | "timeout"
  /** The person turned assistants off in Settings, Agents, so no plugin writes tasks either. */
  | "closed"
  /** What the plugin may keep, or do in a day, is at its limit. */
  | "full"
  /** The person has not approved that file outside Tisty. */
  | "unapproved"
  /** What it names is not there. */
  | "missing"
  /** It is larger than Tisty takes. */
  | "too-big"
  /** What it names may not take that change. */
  | "unfit"
  /** It changed meanwhile, so nothing was written over it. */
  | "changed"
  /** The page that called was let go before the answer came. */
  | "stopped";

/** The task that was written. */
export interface TaskWritten {
  /** The id of the task. */
  readonly id: string;
}

export interface TasksCreateArgs {
  /** What the task says, with no control characters. */
  readonly title: string;
  /** The id of the list it goes in. Left out, the task goes in no list. */
  readonly list?: string;
  /** Its first steps, in order. */
  readonly steps?: readonly string[];
}

export type UiOpenArgs =
  | {
      /** The id of the task. */
      readonly task: string;
      readonly doc?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id of the document, as docs.list or the links give it. */
      readonly doc: string;
      readonly task?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The name of the tag, without its #. */
      readonly tag: string;
      readonly task?: never;
      readonly doc?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id the links give the file. */
      readonly file: string;
      /** Whether to open the folder that holds the file instead of the file. */
      readonly folder?: boolean;
      readonly task?: never;
      readonly doc?: never;
      readonly tag?: never;
    };

export interface TistyMethods {
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal). Since 1.0.
   */
  "docs.read": { args: DocsReadArgs; value: DocRead };
  /**
   * Creates a task in a list the plugin reaches. Tisty writes it as this computer's agent and tells
   * the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
  /**
   * Opens a task, a document, a tag or a file in Tisty. It answers the same whether or not there is
   * such a thing, so a plugin learns nothing it could not read. Permission `ui.open` (minimal).
   * Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
}
