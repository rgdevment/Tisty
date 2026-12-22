// What a plugin may read of the files outside Tisty the person approved on this computer, named from their base.
export interface LinkedFile {
  readonly path: string;
  readonly size: number;
}

export interface LinkedList {
  readonly files: LinkedFile[];
  readonly crowded: boolean;
  // The approved names the system keeps from Tisty, whole or in part: what they hold is missing from `files`. With
  // nothing left to list, the call is refused as "barred" instead.
  readonly barred?: readonly string[];
}

export interface LinkedText {
  readonly path: string;
  readonly text: string;
}

// Where a file stands against what Tisty last wrote there for the plugin. A file it never wrote is
// "unwritten", whether or not there is one on disk. One the system keeps from Tisty is "unreadable" with "barred" for why.
export type LinkedSaid =
  | { state: "unwritten" }
  | { state: "synced" }
  | { state: "pending" }
  | { state: "outside"; mine: boolean; gone: boolean }
  | { state: "both" }
  | { state: "linked" }
  | { state: "unreadable"; why: string };

export interface LinkedBackup {
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
  readonly when?: string;
}

export interface LinkedStatus {
  readonly path: string;
  readonly doc: string | null;
  readonly said: LinkedSaid;
  readonly kept: readonly LinkedBackup[];
}

// The names the plugin may use from now on, each as its manifest gives it.
export interface LinkedApproved {
  readonly approved: readonly string[];
}

// "written" also when a file the plugin wrote already says so; "declined" when the person said no.
export interface LinkedProposed {
  readonly answer: "written" | "declined";
}

export interface LinkedResolved {
  readonly answer: "done" | "declined";
}

export interface LinkedMethods {
  // Asks the person for these names of the manifest, or for all of them, and waits for their answer.
  // Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
  // otherwise. Each click or key brings one question, and a yes makes room for one more. A no stands until Tisty
  // opens again.
  "linked.ask": { args: { patterns?: readonly string[] }; value: LinkedApproved };
  // Asks the person to write a document's words into that file, or to take away a file the plugin wrote. Tisty
  // works out the bytes and shows what changes; the plugin learns only how it ended. Refused as "unfit" when
  // the document may not go there or something is wrong with the file there, without saying what. It asks under
  // the same conditions as "linked.ask", and after three noes in a row it stops until Tisty opens again.
  "linked.propose": {
    args: { path: string; doc: string } | { path: string; remove: true };
    value: LinkedProposed;
  };
  // For a file the plugin wrote that moved outside, asked as "linked.propose" is. "take" brings what it says now into
  // its document, which "docs.write" must reach; "restore" puts back the copy numbered `n` in "linked.status"; "loose" leaves the file as it is
  // and forgets the plugin wrote it, with nothing to ask. To write the document over it again, propose it.
  "linked.resolve": {
    args: { path: string; do: "take" | "loose" } | { path: string; do: "restore"; n: number };
    value: LinkedResolved;
  };
  "linked.list": { args: Record<string, never>; value: LinkedList };
  "linked.read": { args: { path: string }; value: LinkedText };
  // Every file the plugin wrote, or the one it names.
  "linked.status": { args: { path?: string }; value: LinkedStatus[] };
}
