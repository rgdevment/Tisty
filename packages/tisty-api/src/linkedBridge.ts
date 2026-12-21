import type { Backup, Said } from "./linkedFiles";

// What a plugin may read of the files outside Tisty the person approved on this computer, named from their base.
export interface LinkedFile {
  readonly path: string;
  readonly size: number;
}

export interface LinkedList {
  readonly files: LinkedFile[];
  readonly crowded: boolean;
}

export interface LinkedText {
  readonly path: string;
  readonly text: string;
}

// Where a file stands against what Tisty last wrote there for the plugin. A file it never wrote is
// "unwritten", whether or not there is one on disk.
export type LinkedSaid =
  | { state: "unwritten" }
  | Extract<Said, { state: "synced" | "pending" | "outside" | "both" | "linked" | "unreadable" }>;

export interface LinkedBackup extends Backup {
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
// Of several files, "written" when at least one was, and `files` says how each ended.
export interface LinkedProposed {
  readonly answer: "written" | "declined";
  readonly files?: readonly LinkedEnded<"written">[];
}

export interface LinkedResolved {
  readonly answer: "done" | "declined";
  readonly files?: readonly LinkedEnded<"done">[];
}

// "changed" when the file or its document moved while the person looked, "failed" when it could not be written. The
// others are why the person was never asked for that one, as a call for it alone would be refused.
export interface LinkedEnded<Done> {
  readonly path: string;
  readonly answer:
    | Done
    | "declined"
    | "changed"
    | "failed"
    | "unfit"
    | "too-big"
    | "missing"
    | "denied";
}

export type LinkedWrite =
  | { readonly path: string; readonly doc: string }
  | { readonly path: string; readonly remove: true };

export type LinkedMove =
  | { readonly path: string; readonly do: "take" | "loose" }
  | { readonly path: string; readonly do: "restore"; readonly n: number };

// Up to 50 files, each named once, in one question: the person may leave out any of them, and one that cannot be
// written stops no other. A no to the question counts as one. Past 4 MB of documents in all the rest are "too-big", and
// a file of more than 256 KB is "unfit" here: each of those may still be asked for alone.
export interface Together<One> {
  readonly changes: readonly One[];
}

export interface LinkedMethods {
  // Asks the person for these names of the manifest, or for all of them, and waits for their answer.
  // Only right after they pressed something while its view is open, or while one of its commands runs, and
  // "denied" otherwise. A no stands until Tisty opens again.
  "linked.ask": { args: { patterns?: readonly string[] }; value: LinkedApproved };
  // Asks the person to write a document's words into that file, or to take away a file the plugin wrote. Tisty
  // works out the bytes and shows what changes; the plugin learns only how it ended. Refused as "unfit" when
  // the document may not go there or something is wrong with the file there, without saying what. It asks under
  // the same conditions as "linked.ask", and after three noes in a row it stops until Tisty opens again.
  "linked.propose": {
    args: LinkedWrite | Together<LinkedWrite>;
    value: LinkedProposed;
  };
  // For a file the plugin wrote that moved outside, asked as "linked.propose" is. "take" brings what it says now into
  // its document, which "docs.write" must reach; "restore" puts back the copy numbered `n` in "linked.status"; "loose" leaves the file as it is
  // and forgets the plugin wrote it, with nothing to ask. To write the document over it again, propose it.
  "linked.resolve": {
    args: LinkedMove | Together<LinkedMove>;
    value: LinkedResolved;
  };
  "linked.list": { args: Record<string, never>; value: LinkedList };
  "linked.read": { args: { path: string }; value: LinkedText };
  // Every file the plugin wrote, or the one it names.
  "linked.status": { args: { path?: string }; value: LinkedStatus[] };
}
