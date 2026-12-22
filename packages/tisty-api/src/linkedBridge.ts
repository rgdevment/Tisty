import type { Body } from "./contract";
import type { Listed } from "./plugins";

// What a plugin may read of the files outside Tisty the person approved on this computer, named from their base.
export interface LinkedFile {
  readonly path: string;
  readonly bytes: number;
}

export interface LinkedList {
  readonly items: readonly LinkedFile[];
  // Whether there are more than the 2,000 it goes through.
  readonly more: boolean;
  // The approved names the system keeps from Tisty, whole or in part: what they hold is missing from `items`. With
  // nothing left to list, the call is refused as "barred" instead.
  readonly barred?: readonly string[];
}

export interface LinkedText {
  readonly path: string;
  readonly body: Body;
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
  readonly savedAt: string | null;
}

export interface LinkedStatus {
  readonly path: string;
  readonly doc: string | null;
  readonly said: LinkedSaid;
  readonly kept: readonly LinkedBackup[];
}

// The names the plugin may use from now on, each as its manifest gives it. "declined" when the person said no to the
// question, now or before.
export interface LinkedApproved {
  readonly answer: "done" | "declined";
  readonly approved: readonly string[];
}

// "done" also when a file the plugin wrote already says so. "changed" when the file or its document moved while the
// person looked, "failed" when it could not be written. The others are why the person was never asked for that one.
export type LinkedAnswer =
  | "done"
  | "declined"
  | "changed"
  | "failed"
  | "unfit"
  | "too-big"
  | "missing"
  | "barred"
  | "denied";

// How each file ended. "done" when at least one was.
export interface LinkedChanged {
  readonly answer: "done" | "declined";
  readonly items: readonly { readonly path: string; readonly answer: LinkedAnswer }[];
}

// "write" takes the document whose words go there; "delete" takes away a file the plugin wrote.
export interface LinkedWrite {
  readonly path: string;
  readonly do: "write" | "delete";
  readonly doc?: string;
}

// "file" brings what the file says now into its document, which "docs.write" must reach; "copy" puts back the copy with
// that number in "linked.check"; "neither" leaves the file as it is and forgets the plugin wrote it, with nothing to ask.
export interface LinkedMove {
  readonly path: string;
  readonly keep: "file" | "copy" | "neither";
  readonly copy?: number;
}

// Up to 50 files, each named once, in one question: the person may leave out any of them, and one that cannot be
// written stops no other. A no to the question counts as one. A change alone is refused as a call when it cannot be asked
// for. With more than one, past 4 MB of documents in all the rest are "too-big", and a file of more than 256 KB is
// "unfit": each of those may still be asked for alone.
export interface LinkedMethods {
  // Asks the person for these names of the manifest, or for all of them, and waits for their answer.
  // Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
  // otherwise. Each click or key brings one question, and a yes makes room for one more. A no stands until Tisty
  // opens again.
  "linked.ask": { args: { patterns?: readonly string[] }; value: LinkedApproved };
  // Asks the person to write a document's words into a file, or to take away one the plugin wrote. Tisty
  // works out the bytes and shows what changes; the plugin learns only how it ended. "unfit" when
  // the document may not go there or something is wrong with the file there, without saying what. It asks under
  // the same conditions as "linked.ask", and after three noes in a row it stops until Tisty opens again.
  "linked.propose": { args: { changes: readonly LinkedWrite[] }; value: LinkedChanged };
  // For a file the plugin wrote that moved outside, asked as "linked.propose" is. To write the document over it again,
  // propose it.
  "linked.resolve": { args: { changes: readonly LinkedMove[] }; value: LinkedChanged };
  "linked.list": { args: Record<string, never>; value: LinkedList };
  "linked.get": { args: { path: string }; value: LinkedText };
  // Every file the plugin wrote, or the one it names, under any of the linked permissions.
  "linked.check": { args: { path?: string }; value: Listed<LinkedStatus> };
}
