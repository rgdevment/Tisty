// What a plugin may know of Tisty, types alone. Written by scripts/plugin-kit.mjs from packages/tisty-api: do not edit.
// SPDX-License-Identifier: MIT
// An answer may bring more in a later version of the same major number, another field or another word: leave what you do not know.

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

/** What a proposal over a hook is compared with. */
export type AgentAgainst =
  /** The script registered here. */
  | "registered"
  /** The words approved. */
  | "approved";

/** Words that wait for the person to approve them. What they say only Tisty shows. */
export interface AgentAgreeing {
  /** What was approved before. */
  readonly approved: AgentApproved;
  /** Whose hand wrote them. */
  readonly hand: AgentHand;
}

/** What the person approved before. */
export type AgentApproved =
  /** Nothing of it. */
  | "never"
  /** Other words, which Tisty keeps. */
  | "kept"
  /** Something, on another computer. */
  | "elsewhere";

/** A copy Tisty kept of a file before it wrote over it. */
export interface AgentBackup {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** Its number, as agents.getCopy and agents.keep take it. */
  readonly copy: number;
  /** Whether it is kept for good. */
  readonly pinned: boolean;
}

/**
 * An assistant that worked on a task. Two sessions of one client on one computer are told as one.
 */
export interface AgentClient {
  /** When it first wrote there. */
  readonly firstAt: string;
  /** When it last did. */
  readonly lastAt: string;
  /** Its name, or null when it said none. */
  readonly name: string | null;
  /** How many notes it left. */
  readonly notes: number;
  /** How many records it filed. */
  readonly records: number;
}

/** What a file, or a copy kept of it, says. */
export interface AgentCopy {
  /** Its text. It always comes whole. */
  readonly body: Body;
}

/**
 * How a document of Agents stands on this computer. It never says what a file outside Tisty says.
 */
export interface AgentDoc {
  /** The names of the ones it is for that are not on this computer. */
  readonly absent: readonly string[];
  /** Words that wait for the person to approve them, or null. */
  readonly agreeing: AgentAgreeing | null;
  /** The document itself. */
  readonly called: AgentNamed;
  /** Whether an assistant takes the rule only copied by hand, as Tisty writes no file for it. */
  readonly clipboard: boolean;
  /** Whether it reads as code. */
  readonly code: boolean;
  /** The ids of the assistants a rule can be copied to with agents.copyRule. */
  readonly copyTo: readonly string[];
  /**
   * Whether the person turned Agents off as a whole here, so no assistant can be turned on alone.
   */
  readonly folderOff: boolean;
  /** Whether this computer writes it. */
  readonly here: AgentHere;
  /** What it carries. */
  readonly kind: AgentKind;
  /** The name to show for it. */
  readonly label: string;
  /**
   * Whom it is for: global for all of them, shared for a skill of the folder several read, or the
   * id of an assistant.
   */
  readonly level: string;
  /** The name of whom it is for, or null when its level is global or shared. */
  readonly levelName: string | null;
  /** The names of the assistants on this computer that do not get it. */
  readonly missed: readonly string[];
  /** The name its file has. */
  readonly name: string;
  /** The properties its file opens with. */
  readonly own: AgentFront;
  /** The files it is written to. */
  readonly places: readonly AgentPlace[];
  /** What names the words it was read from. */
  readonly print: string;
  /** A change of an assistant that waits, or null. */
  readonly proposal: AgentProposal | null;
  /** The documents that would write the same file here. */
  readonly rivals: readonly AgentNamed[];
  /** The names of the ones the person has not decided on. */
  readonly unasked: readonly string[];
  /** Who wrote its side when the file changed too, or null. */
  readonly wrote: AgentWrote | null;
}

/** A property a file of an assistant opens with. */
export interface AgentField {
  /** Its name. */
  readonly name: string;
  /** What it says. */
  readonly value: string;
}

/** An assistant found on this computer. */
export interface AgentFound {
  /** Its id. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
  /** Whether Tisty writes its files. */
  readonly on: boolean;
}

/** The properties a file of an assistant opens with. */
export interface AgentFront {
  /** What it is for, or null. */
  readonly about: string | null;
  /** The rest. */
  readonly fields: readonly AgentField[];
  /** The lines as they are when Tisty cannot tell them apart, or null. */
  readonly raw: string | null;
}

/** Whose hand wrote something. */
export type AgentHand =
  /** It was written on this computer. */
  | "here"
  /** It was written on another one. */
  | "elsewhere"
  /** An assistant or a plugin wrote it. */
  | "agent"
  /** An earlier version of it came back. */
  | "earlier"
  /** It changed outside Tisty. */
  | "outside";

/** Whether this computer writes a document of Agents, and if not, why. */
export type AgentHere =
  /** This computer writes it. */
  | "applied"
  /** It came from another computer and waits for the person. */
  | "waiting"
  /** They approved its words, and it still waits to apply here. */
  | "approved-waiting"
  /** They chose not to apply it here. */
  | "declined"
  /** It has words they have not approved. */
  | "not-agreed"
  /** An assistant put it there, so none reads it until the person moves it. */
  | "placed-by-agent"
  /** It is a memory of another computer. */
  | "other-memory"
  /** It belongs to another computer. */
  | "other-computer"
  /** It sits in the folder of one computer, and its text names another. */
  | "apart"
  /** What wrote its file here is gone or is another document, so they have to choose. */
  | "contested"
  /** Another document writes that file here. */
  | "aside"
  /** Agents does not carry it. */
  | "away"
  /** A hook that is not registered as it reads now. */
  | "hook-waiting"
  /** It is a hook registered here. */
  | "hook-registered"
  /** It is for an assistant this Tisty does not know. */
  | "newer";

/** Which side stays. */
export type AgentKeep =
  /** The document takes what the file says. */
  | "file"
  /** The file takes what the document says. */
  | "tisty"
  /** A copy kept of the file goes back over it. */
  | "copy";

/** What a document of Agents carries. */
export type AgentKind = "rule" | "skill" | "memory" | "hook";

/** The last session that led a task, known on this computer alone and for a week. */
export interface AgentLead {
  /** When it last wrote the state of the task. */
  readonly at: string;
  /** Whether it still counts as leading. */
  readonly leading: boolean;
  /** Whether it is still open. */
  readonly open: boolean;
}

/** A line of a file set beside its document. */
export interface AgentLine {
  /** Which side it is on. */
  readonly side: AgentSide;
  /** The line. */
  readonly text: string;
}

/** How making something of Agents ended. */
export interface AgentMade {
  /**
   * Done when the person said yes and it was made, declined when they said no, and failed when they
   * said yes and it could not be made.
   */
  readonly answer: Answer;
  /**
   * The id of the document it went into. Null when nothing was made, or when docs.read does not
   * reach it.
   */
  readonly id: string | null;
}

/** A document by its title and whose it is, so two of the same title still read apart. */
export interface AgentNamed {
  /** Whose it is. */
  readonly of: AgentOf;
  /** Its title. */
  readonly title: string;
}

/** Whose a document of Agents is. */
export type AgentOf =
  /** All the person's computers. */
  | {
      readonly kind: "everyone";
      readonly name?: never;
    }
  /** This computer. */
  | {
      readonly kind: "mine";
      readonly name?: never;
    }
  /** Another computer. */
  | {
      readonly kind: "other";
      /** Its name. */
      readonly name: string;
    };

/** A file a document is written to on this computer. */
export interface AgentPlace {
  /** The id of the assistant. */
  readonly agent: string;
  /** How many bytes it holds, or null when there is none. */
  readonly bytes: number | null;
  /** When the file last changed, or null when that is not known. */
  readonly changedAt: string | null;
  /** Whether it waits for the person to choose which document writes it. */
  readonly clash: boolean;
  /** The copies kept of it. */
  readonly copies: readonly AgentBackup[];
  /** The folder it is in, as it is shown. */
  readonly folder: string;
  /** The titles of the documents that hold it back. */
  readonly heldBy: readonly string[];
  /** Its name. */
  readonly name: string;
  /**
   * The file, from a folder with a name and with / between its parts, never its whole path: {home}/
   * for the person's own folder, {env:NAME}/ for the one that variable names, {wsl}/ for the one of
   * a Linux of WSL. When none holds it, {other}/, a mark that only tells its folder from another,
   * and its name.
   */
  readonly path: string;
  /** The names of the assistants that read it. */
  readonly readers: readonly string[];
  /** How many documents make up the file. */
  readonly shared: number;
  /** How it stands. */
  readonly state: AgentPlaceState;
  /** What the assistant had there of its own, or null. */
  readonly theirs: AgentTheirs | null;
}

/** How a file stands against the document it is written from. */
export type AgentPlaceState =
  /** The file says what its document says. */
  | {
      readonly kind: "synced";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Its document changed, and the file has not been written since. */
  | {
      readonly kind: "pending";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The line the assistant reads the shared rules through is missing. */
  | {
      readonly kind: "unled";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /**
   * A document in this file changed or left without the approval of the person, so the file stays
   * as it was.
   */
  | {
      readonly kind: "held";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /**
   * An earlier Tisty wrote the file without noting which documents it came from, so it stays as it
   * is until the person chooses.
   */
  | {
      readonly kind: "unproven";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file changed outside Tisty. */
  | {
      /** Whether the file is gone. */
      readonly gone: boolean;
      readonly kind: "outside";
      /** Whether its words can be taken into the document. */
      readonly mine: boolean;
      readonly why?: never;
    }
  /** The file and its document both changed. */
  | {
      readonly kind: "both";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The person turned the assistant off here. */
  | {
      readonly kind: "off";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The person has not said yes to Agents on this computer. */
  | {
      readonly kind: "no-consent";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The document says nothing yet, so there is no file. */
  | {
      readonly kind: "empty";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** It lies behind a link, and Tisty follows none. */
  | {
      readonly kind: "linked";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The document cannot be written as a file. */
  | {
      readonly kind: "broken";
      /** Why. */
      readonly why: AgentPlaceWhy;
      readonly gone?: never;
      readonly mine?: never;
    }
  /** The document opens with properties the file of this assistant cannot carry. */
  | {
      readonly kind: "fronted";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Tisty cannot read the file. */
  | {
      readonly kind: "unreadable";
      /** Why. */
      readonly why: AgentPlaceWhy;
      readonly gone?: never;
      readonly mine?: never;
    };

/** Why a file cannot be written or read. */
export type AgentPlaceWhy =
  /** Its name or its level cannot be written as an address of the assistant. */
  | "name"
  /** The document says nothing of an assistant any more. */
  | "no-card"
  /** The block of code that holds the file is no longer whole. */
  | "broken-fence"
  /** The file is not text. */
  | "not-text"
  /** It is larger than a document may be. */
  | "too-big"
  /** It reads as if it held a password or a key. */
  | "secret"
  /** It is a link, and Tisty follows none. */
  | "linked"
  /** Tisty did not write the file, so it leaves it as it is. */
  | "foreign"
  /** Any other reason, such as one of the disk. */
  | "failed";

/** A change of an assistant that waits for the person. What it says only Tisty shows. */
export interface AgentProposal {
  /** On a hook, what it would change. Null on any other document. */
  readonly against: AgentAgainst | null;
  /** When it was made. */
  readonly at: string;
  /** What names its words. */
  readonly print: string;
  /** On a hook whose trigger it changes, when it ran and when it would run. Null otherwise. */
  readonly retimed: AgentRetimed | null;
  /** Whether the document changed since. */
  readonly stale: boolean;
  /** Why it can no longer be approved, or null. */
  readonly unfit: AgentUnfit | null;
  /** The assistant by its name, or a plugin by its id. Null when it said none. */
  readonly via: string | null;
}

/** What a proposal changes of when a hook runs. */
export interface AgentRetimed {
  /** The lines that say it now, as approved. */
  readonly from: string;
  /** The lines the proposal says it with. */
  readonly to: string;
}

/**
 * A document of the AGENTS folder that carries something of an agent, read from its first lines.
 */
export interface AgentRow {
  /** Whether it is for all the person's computers: outside the folder of any one of them. */
  readonly everyone: boolean;
  /** The id of the document. */
  readonly id: string;
  /** What it carries. */
  readonly kind: AgentKind;
  /** The name to show for it. */
  readonly label: string;
  /**
   * Whom it is for: global for all of them, shared for a skill of the folder several read, or the
   * id of an assistant.
   */
  readonly level: string;
  /** The name its file has. */
  readonly name: string;
  /** The skill it is a file of, or null when it is not one. */
  readonly skill: string | null;
}

/** The assistants that worked on a task. Nothing names a session. */
export interface AgentSessions {
  /** The assistants. */
  readonly items: readonly AgentClient[];
  /** The last session that led it, or null when none is known. */
  readonly lead: AgentLead | null;
  /** Where to go on when there are more, or null. */
  readonly next: string | null;
}

/** Which side a line is on. */
export type AgentSide =
  /** Both say it. */
  | "same"
  /** Only the document does. */
  | "tisty"
  /** Only the file does. */
  | "file";

/** What the assistant already had where a skill would go. */
export interface AgentTheirs {
  /** Whether the person chose to keep it. */
  readonly kept: boolean;
  /** The file or the folder, named as path in AgentPlace. */
  readonly unit: string;
}

/** Why a proposal can no longer be approved. */
export type AgentUnfit =
  /** It was made when the document was for another assistant. */
  | "retargeted"
  /** It no longer fits what the document says. */
  | "unfit";

/** Whom a skill is for. */
export type AgentWhom =
  /** Every assistant. */
  | "global"
  /** Claude Code alone. */
  | "claude"
  /** The ones that read the folder skills are shared in. */
  | "shared";

/** Who wrote the side of the document when the file changed too. */
export interface AgentWrote {
  /** When, or null when that is not known. */
  readonly at: string | null;
  /** Whose hand it was. */
  readonly hand: AgentHand;
  /** The assistant by its name, or a plugin by its id. Null when it was neither. */
  readonly via: string | null;
}

/** How bringing in what the assistants already had ended. */
export interface AgentsImported {
  /**
   * Done when something came in, however the dialog was closed, and failed when they chose
   * something and none of it came in.
   */
  readonly answer: Answer;
  /** How many documents came in. */
  readonly brought: number;
}

/** How often each hook and each skill ran in the last month. */
export interface AgentsMeters {
  /** False when the person turned the count of skills off. */
  readonly countsSkills: boolean;
  /** The hooks. */
  readonly hooks: readonly HookMeter[];
  /** The skills. */
  readonly skills: readonly SkillMeter[];
}

/** Who reads the skills that are for all. */
export interface AgentsReaders {
  /** The assistants the person decides on. */
  readonly readers: readonly SkillReader[];
  /** The skills that fall short. */
  readonly short: readonly SkillShort[];
}

/** Whether Agents is on in this computer, and which assistants it found. */
export interface AgentsState {
  /** The assistants found. */
  readonly agents: readonly AgentFound[];
  /** Whether Agents is on for the assistants as a whole. */
  readonly allOn: boolean;
  /** Whether the person said yes to Agents on this computer. */
  readonly consented: boolean;
  /**
   * Whether the person lets AI assistants in Tisty. While it is false no hook runs, even a
   * registered one.
   */
  readonly doorOpen: boolean;
  /** The id of the AGENTS folder, or null when there is none. */
  readonly folder: string | null;
  /** How many documents that folder holds. */
  readonly held: number;
  /** The id of this computer's own folder in there, or null until something of its own is made. */
  readonly home: string | null;
}

/** What could still come into the AGENTS folder. */
export interface AgentsWaiting {
  /**
   * The files of the assistants that could be brought, each named as path in AgentPlace. Null until
   * they say yes to Agents on this computer.
   */
  readonly files: readonly string[] | null;
  /** The ids of the folders of AGENTS whose memories have not been brought. */
  readonly memories: readonly string[];
}

/** The proposal the words of a hook came from. */
export interface HookCame {
  /** When the person approved it. */
  readonly at: string;
  /** The assistant by its name, or a plugin by its id. Null when it said none. */
  readonly via: string | null;
}

/** A WSL distribution a hook can run in. */
export interface HookDistro {
  /** Its id, as platform.listWsl gives it. */
  readonly id: string;
  /** Whether the copy that runs is still there. */
  readonly kept: boolean;
  /** Its name. */
  readonly name: string;
  /** Whether it is registered there. */
  readonly state: HookDistroState;
}

/** Whether a hook is registered in a WSL distribution. */
export type HookDistroState = "registered" | "changed" | "waiting";

/** An entry of an assistant's own file that a hook was brought from. */
export interface HookEntry {
  /** The id of the assistant. */
  readonly agent: string;
  /** The file, named as path in AgentPlace. */
  readonly path: string;
  /** How it stands. */
  readonly state: HookEntryState;
}

/** What to do with the entry a hook was brought from. */
export type HookEntryDo =
  /** Takes it out. */
  | "take"
  /** Puts it back. */
  | "return"
  /** Leaves out for good one that is out with nothing in its place. */
  | "forget";

/** How an entry a hook was brought from stands. Only one on offer can be taken out. */
export type HookEntryState =
  /** The hook is not registered yet. */
  | "waiting"
  /** It can be taken out. */
  | "offer"
  /** It is out, and Tisty's runs in its place. */
  | "taken"
  /** It is out, with nothing of Tisty's running in its place. */
  | "left-out"
  /** It changed since. */
  | "changed"
  /** The file has it more than once. */
  | "twice"
  /** It runs at another moment, or for other tools, than the hook. */
  | "other-moment"
  /** Its script changed since. */
  | "script-changed"
  /** It answers its assistant by what it prints. */
  | "speaks"
  /** It looks for files beside it. */
  | "beside"
  /** The file lies behind a link. */
  | "link";

/** When a hook runs. */
export type HookEvent =
  /** When a session starts. */
  | "start"
  /** When the person sends something. */
  | "prompt"
  /** Before the assistant uses a tool. */
  | "before-tool"
  /** After it did. */
  | "after-tool"
  /** When it finishes its turn. */
  | "stop";

/** Which hooks to list. */
export type HookKind =
  /** The ones Tisty holds. */
  | "tisty"
  /** The ones already in the files of the assistants. */
  | "found";

/** A hook, of Tisty or found in a file of an assistant. */
export type HookListed =
  /** One Tisty holds, as a document of Agents. */
  | {
      /** The ids of the assistants it is for. */
      readonly agents: readonly string[];
      /** When it runs. */
      readonly event: HookEvent;
      /** Whether it is for all the person's computers. */
      readonly everyone: boolean;
      /** The id of its document. */
      readonly id: string;
      readonly kind: "tisty";
      /** Its name, as a file. */
      readonly name: string;
      /** Whether it is registered. */
      readonly state: HookState;
      /** How many seconds it may take. */
      readonly timeoutSeconds: number;
      /** Which tools it runs around. */
      readonly tools: HookTools;
      readonly command?: never;
      readonly fits?: never;
      readonly key?: never;
      readonly matcher?: never;
      readonly unfit?: never;
      readonly warns?: never;
    }
  /** One already in the files of the assistants. */
  | {
      /** The ids of the assistants that run it. */
      readonly agents: readonly string[];
      /**
       * The command it runs, as the person wrote it but with their folder as {home}. Null when
       * Tisty knows a secret in it.
       */
      readonly command: string | null;
      /** When it runs, or null when Tisty has no such moment. */
      readonly event: HookEvent | null;
      /** What the matcher could be changed to. */
      readonly fits: readonly string[];
      /** What names it, to bring it with agents.createHook. */
      readonly key: string;
      readonly kind: "found";
      /**
       * The words that pick its tools, or null when there are none or Tisty knows a secret in them.
       */
      readonly matcher: string | null;
      /** Its name, or null when it cannot be brought. */
      readonly name: string | null;
      /** How many seconds it may take. */
      readonly timeoutSeconds: number;
      /** Which tools it runs around, or null when Tisty cannot tell. */
      readonly tools: HookTools | null;
      /** Why it cannot be brought, or null when it can. */
      readonly unfit: HookUnfit | null;
      /** What the person should know first. */
      readonly warns: readonly HookWarning[];
      readonly everyone?: never;
      readonly id?: never;
      readonly state?: never;
    };

/** A hook of Tisty, whole. */
export interface HookLook {
  /** The ids of the assistants it is for. */
  readonly agents: readonly string[];
  /** The proposal its words came from, or null. */
  readonly came: HookCame | null;
  /** The WSL distributions. Empty without platform.wsl. */
  readonly distros: readonly HookDistro[];
  /**
   * Whether the person lets AI assistants in Tisty. While it is false no hook runs, even a
   * registered one: each lets its call through.
   */
  readonly doorOpen: boolean;
  /** When it runs. */
  readonly event: HookEvent;
  /** The id of its document. */
  readonly id: string;
  /** Whether the copy that runs is still in Tisty's folder. */
  readonly kept: boolean;
  /** Its name, as a file. */
  readonly name: string;
  /** The kind of script nothing on this computer runs, as py, or null. */
  readonly needs: string | null;
  /** The entries it was brought from. */
  readonly originals: readonly HookEntry[];
  /** How it stands in each assistant. */
  readonly places: readonly HookPlace[];
  /** What it runs, or null when Tisty knows a secret in it. */
  readonly script: string | null;
  /** Whether it is registered. */
  readonly state: HookState;
  /** How many seconds it may take. */
  readonly timeoutSeconds: number;
  /** Which tools it runs around. */
  readonly tools: HookTools;
  /**
   * What names what its document says now, as the version of a meter names what ran. Null when
   * there is none.
   */
  readonly version: string | null;
}

/** How often a hook ran in the last month, and how it went. */
export interface HookMeter {
  /** How many times it stopped a call or sent a turn back. */
  readonly acted: number;
  /** How many times it was called. */
  readonly calls: number;
  /** How the calls that did not just run ended. */
  readonly counts: MeterCounts;
  /** Each day it was called. */
  readonly days: readonly MeterDay[];
  /** The id of its document. */
  readonly doc: string | null;
  /** When the first call was. */
  readonly firstAt: string;
  /** When the last one was. */
  readonly lastAt: string;
  /** Its name. */
  readonly name: string;
  /** How many ran. */
  readonly ran: number;
  /** How good it is, or null when it has none. */
  readonly score: MeterScore | null;
  /** Its calls in each WSL distribution. Empty without platform.wsl. */
  readonly seats: readonly MeterPart[];
  /** How long the slow ones take, or null with none timed. */
  readonly slowMs: number | null;
  /** What part of its time limit the slow ones take, or null when that is not known. */
  readonly slowShare: number | null;
  /** Its slowest calls. */
  readonly slowest: readonly MeterSlow[];
  /** How many of them have a time. */
  readonly timed: number;
  /** How many seconds it may take, or null when that is not known. */
  readonly timeoutSeconds: number | null;
  /** Its calls around each tool. */
  readonly tools: readonly MeterTool[];
  /** The tools left out, or null. */
  readonly toolsRest: MeterRest | null;
  /** How long all of them took together. */
  readonly totalMs: number;
  /** How long half of them take at most, or null with none timed. */
  readonly typicalMs: number | null;
  /** How many went through unchecked. */
  readonly unchecked: number;
  /** What names the version the last call ran under, or null. */
  readonly version: string | null;
  /** Its calls under each version. Empty with one, or with none known. */
  readonly versions: readonly MeterPart[];
  /** What is amiss, or null. */
  readonly warning: MeterWarning | null;
}

/** What a hook of Tisty would override in an assistant. */
export interface HookOverride {
  /** The moment as the assistant names it, as PreToolUse, or null when it is the whole file. */
  readonly event: string | null;
  /** What it is. */
  readonly why: HookOverrideWhy;
}

/** What a hook of Tisty would override in an assistant. */
export type HookOverrideWhy =
  /**
   * The person has hooks for the same moment in the assistant's settings, which it stops reading
   * once its file of hooks has that moment.
   */
  | "settings"
  /**
   * The assistant still reads the person's hooks from its old file, and would stop once the new one
   * exists.
   */
  | "legacy"
  /** The person left that moment as an empty list. */
  | "emptied";

/** How a hook stands in the file of one assistant. */
export interface HookPlace {
  /** The id of the assistant. */
  readonly agent: string;
  /** Its name. */
  readonly name: string;
  /** The file, named as path in AgentPlace, or null when it has none here. */
  readonly path: string | null;
  /** The command Tisty looked for when the assistant is not installed, or null otherwise. */
  readonly sought: string | null;
  /** How it stands. */
  readonly state: HookPlaceState;
  /** Whether the assistant runs it only once the person approves it there too. */
  readonly trustedByHand: boolean;
  /** What it would override when state is would-override, or null. */
  readonly wouldOverride: HookOverride | null;
}

/** How a hook stands in the file of one assistant. */
export type HookPlaceState =
  /** It is registered in it. */
  | "there"
  /** It is not in it. */
  | "missing"
  /** It runs another Tisty. */
  | "astray"
  /** The person wrote it their own way, and Tisty leaves it as it is. */
  | "apart"
  /**
   * Tisty leaves it out, because it would override what the person has there.
   * HookPlace.wouldOverride says what.
   */
  | "would-override"
  /** Tisty could not read the file. */
  | "unread"
  /** The file is written in a way Tisty would spoil. */
  | "puzzling"
  /** The file lies behind a link, and Tisty follows none. */
  | "linked"
  /** The assistant has no such moment. */
  | "no-moment"
  /** The assistant is not on this computer. */
  | "not-installed";

/** Where a hook comes from. */
export type HookSource =
  /** It is made anew. */
  | "new"
  /** It is brought from a file of an assistant. */
  | "found";

/** Whether a hook is registered on this computer. */
export type HookState =
  /** What its document says runs here. */
  | "registered"
  /** It is not registered yet. */
  | "waiting"
  /** What was registered still runs, and its document says something newer. */
  | "changed"
  /** It has words the person has not approved, so it cannot be registered. */
  | "not-agreed"
  /** An assistant put it there, so it cannot be registered. */
  | "placed-by-agent"
  /** It is of another computer. */
  | "elsewhere"
  /** Agents does not carry it. */
  | "away";

/** Which tools a hook runs around. Other than any, only with the two moments around a tool. */
export type HookTools =
  /** Every tool, or a moment that is around none. */
  | "any"
  /** The ones that run commands. */
  | "shell"
  /** The ones that write files. */
  | "write"
  /** The ones of an MCP server. */
  | "mcp";

/** How a try of a hook ended. */
export interface HookTried {
  /** Declined when the person said no, and then the rest is null or false. */
  readonly answer: Answer;
  /** What it ended with, or null when it did not end by itself. */
  readonly code: number | null;
  /**
   * What it wrote as an error. Empty when Tisty knows a secret in it, and null when it did not run.
   */
  readonly error: Body | null;
  /** The kind of script nothing there runs, as py, and then it did not run. Null otherwise. */
  readonly needs: string | null;
  /** Whether it was stopped for taking too long. */
  readonly timedOut: boolean;
  /** How long it took, or null when it did not run. */
  readonly tookMs: number | null;
}

/** Why a hook found in a file of an assistant cannot be brought. */
export type HookUnfit =
  /** Tisty does not write that moment for this assistant. */
  | "moment"
  /** Tisty does not write that matcher at that moment. */
  | "matcher"
  /** Its matcher covers fewer tools than the one Tisty writes. */
  | "narrower"
  /** It runs a command, not a script file. */
  | "inline"
  /** The path of its script depends on a variable or is relative. */
  | "variable"
  /** It passes the script arguments Tisty would not. */
  | "arguments"
  /** Its kind of script is not one Tisty runs, or its program does not run that kind. */
  | "extension"
  /** Its script is not there. */
  | "missing"
  /** Its script is outside the person's own folder. */
  | "outside"
  /** Its script is too large. */
  | "too-big"
  /** Its script is not text. */
  | "not-text"
  /** Its script holds a password or a key Tisty knows. */
  | "secret"
  /** The name of its file cannot be the name of a hook. */
  | "name-bad"
  /** There is a hook with that name. */
  | "name-taken";

/** What the person should know before bringing a hook. */
export type HookWarning =
  /** Somebody else wrote it. */
  | "third-party"
  /** It answers its assistant by what it prints. */
  | "speaks"
  /** It looks for files beside it. */
  | "beside";

/** One page of a list that can be read to its end. */
export interface ListOfAgentRow {
  /** What this page holds. */
  readonly items: readonly AgentRow[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfHookListed {
  /** What this page holds. */
  readonly items: readonly HookListed[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfSkillFolder {
  /** What this page holds. */
  readonly items: readonly SkillFolder[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** What the person could do about it. */
export type MeterAdvice =
  /** See to an assistant that does not run it as it is registered. */
  | "verify"
  /** Have it run around fewer tools: to names which. */
  | "narrow"
  /** Make the script faster. */
  | "faster"
  /** Give it more seconds, or make the script faster. */
  | "deadline"
  /** Have it say why when it stops something. */
  | "reason"
  /** Take the hook out, if it guards nothing they need: it never did anything. */
  | "leave";

/** What keeps a grade down. */
export type MeterCap =
  /** It holds a password or a key Tisty knows. */
  | "secret"
  /** It runs what it downloads. */
  | "fetched"
  /** Its weakest part. */
  | "weakest";

/** How many calls of a hook ended in each way other than running. */
export interface MeterCounts {
  /** Found the script changed since it was registered. */
  readonly changed: number;
  /** Were stopped by the assistant. */
  readonly cutByAgent: number;
  /** Could not read the distribution. */
  readonly distroUnread: number;
  /** Failed. */
  readonly failed: number;
  /** Found nothing that runs its kind of script. */
  readonly noInterpreter: number;
  /** Came from an assistant without the yes of the person. */
  readonly notAllowed: number;
  /** Did not start. */
  readonly notStarted: number;
  /** Went through unchecked and published something. */
  readonly published: number;
  /** Took too long. */
  readonly timedOut: number;
  /** Came with assistants off. */
  readonly turnedOff: number;
  /** Found the hook unregistered. */
  readonly unregistered: number;
}

/** The calls of a hook in one day. */
export interface MeterDay {
  /** How many times it stopped a call or sent a turn back. */
  readonly acted: number;
  /** How many. */
  readonly calls: number;
  /** The day, as 2026-12-21. */
  readonly day: string;
  /** How many went through unchecked. */
  readonly unchecked: number;
}

/** The grade of one version of a hook. */
export interface MeterGraded {
  /** From 1 to 5, or null when it cannot be told. */
  readonly grade: number | null;
  /** What names the version. */
  readonly version: string;
}

/** How much it matters. */
export type MeterLevel = "critical" | "high" | "medium";

/** How a call of a hook ended. */
export type MeterOutcome =
  /** It ran to its end. */
  | "ran"
  /** It ended with an error. */
  | "failed"
  /** It passed its time, and Tisty ended it. */
  | "timed-out"
  /** The assistant stopped it. */
  | "cut-by-agent"
  /** Its script changed since it was registered. */
  | "changed"
  /** It is no longer registered. */
  | "unregistered"
  /** It came from an assistant without the yes of the person. */
  | "not-allowed"
  /** Nothing there runs its kind of script. */
  | "no-interpreter"
  /** It could not be started. */
  | "not-started"
  /** Tisty could not read the distribution. */
  | "distro-unread"
  /** The person had assistants off. */
  | "turned-off";

/** The calls of a hook in one distribution or under one version. */
export interface MeterPart {
  /** How many times it was called. */
  readonly calls: number;
  /** Its name, or null when that is not known. */
  readonly name: string | null;
  /** How long the slow ones take, or null with none timed. */
  readonly slowMs: number | null;
  /** What part of its time limit the slow ones take, or null when that is not known. */
  readonly slowShare: number | null;
  /** How many of them have a time. */
  readonly timed: number;
  /** How many seconds it may take, or null when that is not known. */
  readonly timeoutSeconds: number | null;
  /** How long half of them take at most, or null with none timed. */
  readonly typicalMs: number | null;
  /** How many went through unchecked. */
  readonly unchecked: number;
}

/** What a part of the grade looks at. */
export type MeterPartKind =
  /** Whether it runs to its end. */
  | "reliable"
  /** Whether it does something. */
  | "effect"
  /** Whether it is quick. */
  | "fast"
  /** Whether it runs only where it is needed. */
  | "fits";

/** The calls around the tools left out of the list. */
export interface MeterRest {
  /** How many calls. */
  readonly calls: number;
  /** How many tools. */
  readonly tools: number;
  /** How long all of them took together. */
  readonly totalMs: number;
}

/** How good a hook is. */
export interface MeterScore {
  /** The grade of the version before, or null. */
  readonly before: number | null;
  /** What keeps the grade down, or null. */
  readonly cap: MeterCap | null;
  /** From 1 to 5, or null while it waits. */
  readonly grade: number | null;
  /** The parts of the grade. */
  readonly parts: readonly MeterScorePart[];
  /** What its script does that is worth a look, or null when nobody looked. */
  readonly signals: readonly MeterSignal[] | null;
  /** When the calls it looks at start, or null when it looks at all. */
  readonly sinceAt: string | null;
  /** Each version, the latest called first. Empty with fewer than two. */
  readonly versions: readonly MeterGraded[];
  /** What it still lacks, or null when it has a grade. */
  readonly wait: MeterWait | null;
}

/** A part of the grade of a hook. */
export interface MeterScorePart {
  /** What the person could do, or null. */
  readonly advice: MeterAdvice | null;
  /** From 1 to 5, or null when it cannot be told. */
  readonly grade: number | null;
  /** What it looks at. */
  readonly kind: MeterPartKind;
  /** Why. */
  readonly why: MeterWhy;
  /** How many calls it is about. It comes only when the reason counts them. */
  readonly count?: number;
  /** The tool or the assistant it is about. It comes only when there is one. */
  readonly name?: string;
  /** Out of how many. It comes only with count. */
  readonly of?: number;
  /** What part of the time limit it takes. It comes only when the reason is about that. */
  readonly share?: number;
  /** The tools it could be narrowed to. It comes only with that advice. */
  readonly to?: string;
}

/** Something a script does that is worth a look. */
export interface MeterSignal {
  /** What it does. */
  readonly kind: MeterSignalKind;
  /** How much it matters. */
  readonly level: MeterLevel;
}

/** What a script does that is worth a look. */
export type MeterSignalKind =
  /** It holds a password or a key Tisty knows. */
  | "secret"
  /** It runs what it downloads. */
  | "fetched"
  /** It reaches the network. */
  | "network"
  /** It reads credentials. */
  | "credentials"
  /** Somebody else wrote it. */
  | "third-party";

/** One of the slowest calls of a hook. */
export interface MeterSlow {
  /** Whether it stopped the call or sent the turn back. */
  readonly acted: boolean;
  /** When it was. */
  readonly at: string;
  /** How long it took. */
  readonly tookMs: number;
  /** The tool it ran around, or null. */
  readonly tool: string | null;
}

/** The calls of a hook around one tool. */
export interface MeterTool {
  /** How many times it stopped a call or sent a turn back. */
  readonly acted: number;
  /** How many times it was called. */
  readonly calls: number;
  /** Its name, or null when that is not known. */
  readonly name: string | null;
  /** How many ran. */
  readonly ran: number;
  /** How long the slow ones take, or null with none timed. */
  readonly slowMs: number | null;
  /** What part of its time limit the slow ones take, or null when that is not known. */
  readonly slowShare: number | null;
  /** How many of them have a time. */
  readonly timed: number;
  /** How many seconds it may take, or null when that is not known. */
  readonly timeoutSeconds: number | null;
  /** How long all of them took together. */
  readonly totalMs: number;
  /** How long half of them take at most, or null with none timed. */
  readonly typicalMs: number | null;
  /** How many went through unchecked. */
  readonly unchecked: number;
}

/** What a hook still lacks before it has a grade. */
export interface MeterWait {
  /** The calls it has. */
  readonly calls: number;
  /** The hours it has been in use. */
  readonly hours: number;
  /** The calls it takes. */
  readonly ofCalls: number;
  /** The hours it takes. */
  readonly ofHours: number;
}

/** What is amiss with a hook. */
export interface MeterWarning {
  /** When the last of them was, or null. */
  readonly lastAt: string | null;
  /** How most of those ended, or null. */
  readonly most: MeterOutcome | null;
  /** Whether it is slow. */
  readonly slow: boolean;
  /** How many calls went through unchecked. */
  readonly unchecked: number;
}

/** Why a part of the grade is what it is. */
export type MeterWhy =
  /** Nothing is wrong: every call was checked, or it runs as it declares. */
  | "all"
  /** Some calls went through unchecked. count and of say how many. */
  | "some"
  /** Some unchecked calls published to a remote. count says how many. */
  | "published"
  /**
   * It stopped calls or sent turns back. count says how many, name on what tool when all were on
   * one, and share what part of its calls are on tools where it never acted.
   */
  | "on"
  /** It acted, but part of its calls are on tools where it never did. share says what part. */
  | "spread"
  /** It ran and never changed anything. count says how many times. */
  | "never"
  /** It has not stopped anything yet, and it is too soon to tell. */
  | "early"
  /** At that moment Tisty sees that it runs, and not what it does. */
  | "unseen"
  /** It is about its times, which the meter tells. */
  | "said"
  /** There are too few calls to tell. */
  | "few"
  /** It declares any tool and has only acted on one kind. name says which. */
  | "narrow"
  /** An assistant on its list never called it. name says which. */
  | "silent"
  /** An assistant calls it without the person's yes. name says which. */
  | "unasked"
  /** It ended with 2 where that changes nothing. count says how many times. */
  | "deaf"
  /** It stopped calls and gave no reason. count says how many. */
  | "mute"
  /** It seems to answer with what it prints, which Tisty does not read. */
  | "speaks"
  /** It looks for files next to it, and Tisty runs a copy kept in another folder. */
  | "beside";

/** What happens to a folder of a skill. */
export type SkillChange =
  /** It gets a new copy. */
  | "add"
  /** The copy there stays. */
  | "keep"
  /** It is no longer written, and its files stay. */
  | "leave";

/** A folder a skill is written to. */
export interface SkillFolder {
  /** What happens to it. */
  readonly change: SkillChange;
  /** The folder, named as path in AgentPlace. */
  readonly folder: string;
  /** The names of the assistants that read it. */
  readonly readers: readonly string[];
}

/** How often a skill was used in the last month. */
export interface SkillMeter {
  /** About how many tokens it takes in every session. */
  readonly alwaysTokens: number;
  /** How many the assistant chose it. */
  readonly byAgent: number;
  /** How many the person asked for it. */
  readonly byPerson: number;
  /** When the last use was, or null. */
  readonly lastAt: string | null;
  /** Its name. */
  readonly name: string;
  /** About how many more when it is used. */
  readonly onUseTokens: number;
  /** The ids of the assistants whose use Tisty cannot see. */
  readonly unseenIn: readonly string[];
  /** On how many days. */
  readonly usedDays: number;
  /** How many times. */
  readonly uses: number;
}

/**
 * An assistant with a folder of skills of its own, which takes the skills of all only if the person
 * says so.
 */
export interface SkillReader {
  /** The skills it has there by the name of one of Tisty's, which Tisty does not write over. */
  readonly clashes: readonly string[];
  /** Its folder of skills, named as path in AgentPlace. */
  readonly folder: string;
  /** Its id. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
  /** What the person said. */
  readonly said: SkillReaderSaid;
}

/** What the person said about an assistant reading the skills of all. */
export type SkillReaderSaid =
  /** Nobody asked them yet. */
  | "unasked"
  /** It reads them. */
  | "yes"
  /** They left it for later. */
  | "not-now";

/** A skill for every assistant that only some of those found here read. */
export interface SkillShort {
  /** The id of its document. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
  /** The names of the ones that read it. */
  readonly readers: readonly string[];
}

/** What fits of a list that is not read to its end. */
export interface SomeOfAgentLine {
  /** What fits. */
  readonly items: readonly AgentLine[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

export type AgentsAddLeadArgs = Record<string, never>;

export type AgentsCheckArgs = Record<string, never>;

export interface AgentsCopyRuleArgs {
  /** The id of the shared rule, as agents.list gives it. */
  readonly id: string;
  /** The id of the assistant, one of those copyTo tells in agents.get. */
  readonly to: string;
}

export interface AgentsCreateHookArgs {
  /** Whether it is made anew or brought. */
  readonly kind: HookSource;
  /** The ids of the assistants it is for. */
  readonly agents?: readonly string[];
  /** When it runs. */
  readonly event?: HookEvent;
  /** Whether it is for all the person's computers. */
  readonly everyone?: boolean;
  /**
   * What names the one to bring, as agents.listHooks gives it. Only with found, and then it is
   * needed.
   */
  readonly key?: string;
  /** Its name, as a file. Only with new, as every other but kind and key. */
  readonly name?: string;
  /** How many seconds it may take. */
  readonly timeoutSeconds?: number;
  /** Which tools it runs around. */
  readonly tools?: HookTools;
}

export interface AgentsCreateRuleArgs {
  /** The id of an assistant, or global for all of them. */
  readonly to: string;
}

export interface AgentsCreateSkillArgs {
  /** What it does, on one line. */
  readonly about?: string;
  /** Whether it is for all the person's computers. Left out, it is. */
  readonly everyone?: boolean;
  /** Its name: lowercase letters, digits and dashes. */
  readonly name?: string;
  /** Whom it is for. */
  readonly to?: AgentWhom;
}

export interface AgentsGetArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
}

export interface AgentsGetCopyArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
  /** The number of a copy kept of it, as agents.get tells it. Left out, the file as it is now. */
  readonly copy?: number;
}

export interface AgentsGetDiffArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
}

export interface AgentsGetHookArgs {
  /** The id of its document. */
  readonly id: string;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export type AgentsGetMetersArgs = Record<string, never>;

export type AgentsGetReadersArgs = Record<string, never>;

export type AgentsGetWaitingArgs = Record<string, never>;

export interface AgentsKeepArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** Which side stays. */
  readonly keep: AgentKeep;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
  /**
   * The number of the copy, as agents.get tells it. Only to put one back, and then it is needed.
   */
  readonly copy?: number;
}

export interface AgentsListArgs {
  /** The ids of the documents to tell. Left out, all of them. */
  readonly only?: readonly string[];
}

export interface AgentsListHooksArgs {
  /** Which hooks to list. */
  readonly kind: HookKind;
}

export interface AgentsListSessionsArgs {
  /** The id of the task. */
  readonly task: string;
}

export interface AgentsMoveSkillArgs {
  /** The id of one document of the skill. One skill for each call. */
  readonly id: string;
  /** Whom it is for from now on. */
  readonly to: AgentWhom;
}

export type AgentsOpenImportArgs = Record<string, never>;

export interface AgentsPlanSkillArgs {
  /** The name of the skill. */
  readonly name: string;
  /** Whom it would be for. */
  readonly to: AgentWhom;
  /** Whom it is for now. Left out, it is a new one. */
  readonly from?: AgentWhom;
}

export interface AgentsRunHookArgs {
  /** The id of its document. */
  readonly id: string;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export interface AgentsSetHereArgs {
  /** Whether it applies on this computer. */
  readonly here: boolean;
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
}

export interface AgentsSetHookArgs {
  /** The id of its document. */
  readonly id: string;
  /** Whether it is registered. */
  readonly on: boolean;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export interface AgentsSetHookEntryArgs {
  /** The id of the assistant, as agents.getHook tells it. */
  readonly agent: string;
  /** What to do with the entry. */
  readonly do: HookEntryDo;
  /** The id of the document of the hook. */
  readonly id: string;
  /** The file, as agents.getHook tells it. */
  readonly path: string;
}

export interface BlockChangedArgs {
  /** What the block would say, not saved yet. */
  readonly source: string;
}

export interface BlockDecidedArgs {
  /** How it ended. */
  readonly answer: BlockAnswer;
  /** What the fence says from now on. */
  readonly source: string;
}

export interface BlockDrawArgs {
  /** Whether it is drawn for a dark page. */
  readonly dark: boolean;
  /** The language its fence is written in. */
  readonly language: string;
  /** What the fence says. */
  readonly source: string;
  /** The room it has across, in pixels. */
  readonly width: number;
}

export type BlockGetArgs = Record<string, never>;

export interface BlockHoldArgs {
  /** What the window holds and has not saved, or null once nothing is left. */
  readonly source: string | null;
}

export interface BlockOpenArgs {
  /**
   * How many times the person pressed the block, when Tisty is to do what it does with its own
   * drawings: one looks at it large, or opens its words in place while the document is written; two
   * open its window. Without it, the window opens.
   */
  readonly clicks?: number;
}

export interface BlockProposeArgs {
  /** What the fence would say. */
  readonly source: string;
}

export interface BlockResizeArgs {
  /** How tall the block is, in pixels. */
  readonly height: number;
}

export interface BlockSetDrawingArgs {
  /** How the block looks now, as an SVG with its size, or null for nothing to look at. */
  readonly svg: string | null;
}

export interface BlockUpdateArgs {
  /** What the fence says from now on. */
  readonly source: string;
}

export interface CaptureKeepArgs {
  /** The id of the mode, as captures names it in the manifest. */
  readonly capture: string;
  /** What the person wrote. */
  readonly text: string;
}

export interface CardChangedArgs {
  /** The id of the document the card is over. */
  readonly doc: string;
  /** Whether the person is writing in it now. */
  readonly editing: boolean;
  /** Whether the document is locked or archived, so nothing the card asks to write will be. */
  readonly locked: boolean;
  /**
   * Whether Tisty drew rows of its own right above the card, in a box left open below. The card
   * closes that box: its first box goes with no gap above, nor round corners at its top. Left out,
   * there are none.
   */
  readonly rowsAbove?: boolean;
}

export interface CardCopyPathArgs {
  /** What the path is of. */
  readonly kind: CardThing;
  /** The place of the document whose path is copied, as agents.get tells it in path. */
  readonly path: string;
}

export interface CardOpenMenuArgs {
  /** What the menu is of. */
  readonly kind: CardThing;
  /** The place of the document the menu is of, as agents.get tells it in path. */
  readonly path: string;
  /** How far from the left of the page it opens, in pixels, such as where the button pressed is. */
  readonly x: number;
  /** How far from the top of the page it opens, in pixels. */
  readonly y: number;
}

export interface CardResizeArgs {
  /**
   * How tall what the card says is, in pixels. With 0 it takes no room, as when it has nothing to
   * say.
   */
  readonly height: number;
}

export interface CommandRunArgs {
  /** The id of the command, as the manifest names it. */
  readonly command: string;
  /** The value of the option the person took in the + of a section of tree.show. */
  readonly choice?: string;
  /**
   * The id of the document it was run on, or of the one the person was reading when they chose it
   * in the palette. It comes only when the plugin may read it.
   */
  readonly doc?: string;
  /** The id of the folder it was run on. It comes only when the plugin may read it. */
  readonly folder?: string;
  /**
   * How many pixels in from the left edge of the page its button lies. It comes only to the window
   * of a block, for a button that opens a menu.
   */
  readonly left?: number;
  /** The id of the list it was run on. It comes only when the plugin may read it. */
  readonly list?: string;
  /** The id of the task it was run on. It comes only when the plugin may read it. */
  readonly task?: string;
  /** The id of the plugin's own view, when it was run on that entry of the sidebar. */
  readonly view?: string;
}

export interface DocsAddEntryArgs {
  /** The type that takes the entry, such as diary or ideas. */
  readonly kind: string;
  /** What the entry says. */
  readonly text: string;
  /**
   * In a type written by days, whether it is a short note stuck beside the day and not words of the
   * day.
   */
  readonly note?: boolean;
  /**
   * How to name the document of a type written by entries, if there is none yet. Such a type always
   * asks for it.
   */
  readonly title?: string;
}

export interface DocsAppendArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What to add at its end, in Markdown. */
  readonly text: string;
}

export interface DocsCreateArgs {
  /** What the document says, in Markdown. Its first heading is its title. */
  readonly text: string;
  /** The id of the folder it goes in. Left out, it is loose. */
  readonly folder?: string;
}

export interface DocsGetArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What next said, to go on from where the last answer was cut. */
  readonly after?: string;
}

export interface DocsListArgs {
  /** What next said, for the page that follows. */
  readonly after?: string;
  /** The id of a folder, for the documents in it and in those below it. */
  readonly folder?: string;
}

export interface DocsListBlocksArgs {
  /** One of the plugin's own languages. Left out, all those its manifest declares. */
  readonly language?: string;
}

export type DocsListFoldersArgs = Record<string, never>;

export interface DocsMoveEntryArgs {
  /** The id of the document the entry is on, as docs.list gives it. */
  readonly doc: string;
  /** The heading of the entry, as the document writes it. */
  readonly heading: string;
  /** What it becomes. */
  readonly kind: EntryGoes;
  /**
   * The print docs.get or the last write gave: the entry goes only while it still names what the
   * document says.
   */
  readonly print: string;
  /**
   * What the entry says, to tell which one when several have that heading. Not needed when it is
   * the only one.
   */
  readonly text?: string;
  /**
   * The id of the document it goes to, which kind doc always asks for, or of the list a task goes
   * in. For the diary, the day it goes to, as 2026-12-21, or nothing for today.
   */
  readonly to?: string;
}

export interface DocsSearchArgs {
  /**
   * The words to find, every one of them, with a "quoted phrase" whole. Blank, it finds nothing.
   */
  readonly query: string;
  /** How many to tell at most. Left out, 20. */
  readonly limit?: number;
}

export interface DocsUnflagArgs {
  /** The id of the document, as docs.list gives it. */
  readonly doc: string;
  /** The heading of the idea, as ideasFlagged gives it. */
  readonly heading: string;
  /** What the idea says, as ideasFlagged gives it. */
  readonly text: string;
}

export interface DocsUpdateArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /**
   * The print docs.get or the last write gave: the text goes in only while it still names what the
   * document says.
   */
  readonly print: string;
  /** What the whole document is to say, in Markdown. */
  readonly text: string;
}

export interface EventsChangedArgs {
  /**
   * What changed, of what the plugin may read. With kind tasks they are tasks; with any other kind
   * it comes empty, and a later version may name there what changed of that kind.
   */
  readonly items: readonly TaskChange[];
  /** What kind of thing changed. */
  readonly kind: EventKind;
  /** Whether more changed than is named: read again what you show. */
  readonly more: boolean;
}

/**
 * What Tisty says once to a page as it loads, by postMessage, with the only port it ever gives.
 * Every call goes through that port, as a text in JSON-RPC 2.0.
 */
export interface Hello {
  /** The version of the API Tisty serves, as major.minor. */
  readonly api: string;
  /** It is always hello. */
  readonly kind: "hello";
  /** How Tisty looks now. look.changed tells the next one. */
  readonly look: LookChangedArgs;
  /** Which page of the plugin this is. */
  readonly page: PageKind;
  /** The permissions the person gave the plugin. */
  readonly permissions: readonly string[];
  /** The document a card is over. Only in a card. */
  readonly card?: CardChangedArgs;
  /**
   * The task or the document the person had open, named as links.getCard takes it. Only in a view,
   * and only when the plugin may read it.
   */
  readonly near?: string;
  /** The document a sheet shows. Only in a sheet. */
  readonly sheet?: SheetChangedArgs;
}

export interface LinkedAskArgs {
  /** The names to ask for, each as the manifest gives it. Left out, all of them. */
  readonly patterns?: readonly string[];
}

export interface LinkedCheckArgs {
  /** The one file to look at. Left out, every file the plugin wrote. */
  readonly path?: string;
}

export interface LinkedGetArgs {
  /** The file, as linked.list names it. */
  readonly path: string;
}

export type LinkedListArgs = Record<string, never>;

export interface LinkedProposeArgs {
  /** The files, each named once. */
  readonly changes: readonly LinkedWrite[];
}

export interface LinkedResolveArgs {
  /** The files, each named once. */
  readonly changes: readonly LinkedMove[];
}

export interface LinksGetCardArgs {
  /** The id of a task or a document, as the network gives it. */
  readonly id: string;
}

export interface LinksGetFileArgs {
  /** The id of the file, as the network gives it. */
  readonly id: string;
}

export interface LinksGetNetworkArgs {
  /** The id of the node to start beside. Left out, it is what was touched last. */
  readonly near?: string;
}

export interface LinksGetPreviewArgs {
  /** The id of the file, as the network gives it. */
  readonly id: string;
}

export interface LookChangedArgs {
  /** Behind a block at the side. It may let what is under it show. No theme sets it. */
  readonly block: string;
  /**
   * Whether it is dark. The frame wears that color scheme: a page that wears it too shows what is
   * behind it, and one that names none is given a white ground in the dark.
   */
  readonly dark: boolean;
  /** The colors a folder or a list can wear. */
  readonly hues: Hues;
  /** The language Tisty speaks: en, es or fr. */
  readonly language: string;
  /** The shadow of what floats, as CSS writes it. */
  readonly lift: string;
  /** The words written over the accent. No theme sets it. */
  readonly onAccent: string;
  /** The shadow of what rests on the page, as CSS writes it. */
  readonly shade: string;
  /** The colors Tisty wears now. */
  readonly theme: Theme;
  /** The color of what is late. */
  readonly urgent: string;
  /**
   * How large the words around the page are, in pixels: those of its document for a block, those of
   * the window for any other page.
   */
  readonly size?: number;
}

export interface NetworkFetchArgs {
  /** An https address, on its own port and with no user in it, of a host the person approved. */
  readonly url: string;
  /** What to send, up to 500 KB of text. GET and HEAD take none. */
  readonly body?: string;
  /**
   * Up to 32 headers. Cookies, the host, the origin, the user agent and how the body travels are
   * Tisty's to say, never the plugin's. Beside a secret, neither are Range and If-Range.
   */
  readonly headers?: Readonly<Record<string, string>>;
  /** What the request does. Left out, it is GET. */
  readonly method?: Verb;
  /**
   * A secret of the plugin's settings to send with it. Only to the host that setting names, and a
   * redirect to another is not followed. Where the answer repeats one of 20 characters or more,
   * Tisty puts [secret] in its place.
   */
  readonly secret?: SecretSent;
}

export interface NoticesShowArgs {
  /**
   * What it says, up to 120 characters and shown on one line. The heading is the plugin's name,
   * which Tisty writes.
   */
  readonly text: string;
  /** Where it takes the person when it is pressed. Left out, it brings Tisty to the front. */
  readonly open?: NoticeOpens;
}

export interface PermissionsAskArgs {
  /** The method the plugin wants to call. */
  readonly method: string;
  /**
   * For a linked method: a file as linked.list names it, or a name as it says it is barred. Left
   * out, it is enough that any approved place is within reach.
   */
  readonly path?: string;
}

export type PermissionsChangedArgs = Record<string, never>;

export interface PermissionsCheckArgs {
  /** The method to look at. */
  readonly method: string;
  /**
   * For a linked method: a file as linked.list names it, or a name as it says it is barred. Left
   * out, it is enough that any approved place is within reach.
   */
  readonly path?: string;
}

export type PingArgs = Record<string, never>;

export type PlatformListWslArgs = Record<string, never>;

export interface ProcessesRunArgs {
  /** The name of the script. It ends in .ps1, .sh, .py or .js, and that says what runs it. */
  readonly name: string;
  /** The script, whole, up to 64 KB of UTF-8. The person reads all of it before they say yes. */
  readonly script: string;
  /** How long it may run, from 1,000 to 600,000 milliseconds. Left out, it is 60,000. */
  readonly timeoutMs?: number;
}

export type SettingsChangedArgs = Record<string, never>;

export type SettingsGetArgs = Record<string, never>;

export interface ShareCheckArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

export interface ShareCreateArgs {
  /** The id of the document, as docs.list gives it. */
  readonly doc: string;
  /** The document as Markdown, not encrypted by Tisty. */
  readonly text: string;
  /** What the document is called. */
  readonly title: string;
  /** The share the plugin already holds of this document, which this one takes the place of. */
  readonly share?: string;
  /** How many days the person wants it to last. Left out, the plugin decides. */
  readonly ttlDays?: number;
}

export interface ShareDeleteArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

export interface ShareRenewArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

export interface SheetChangedArgs {
  /**
   * The id of the document, or null for a day the person closed: Tisty shows it under the page,
   * which only takes today's words.
   */
  readonly doc: string | null;
  /** The title of the document it is a page of, or null when it is of none the plugin reads. */
  readonly pageOfTitle: string | null;
  /** Its title, or null when it has none or doc is null. */
  readonly title: string | null;
  /** Today, as the person's computer has it, such as 2026-10-04. */
  readonly today: string;
  /**
   * Whether the plugin may write in it now. For a sheet laid out by days, whether today takes an
   * entry, whatever page is on the screen.
   */
  readonly writable: boolean;
}

export interface SheetHoldArgs {
  /** The whole text as the plugin would write it, or null once nothing is left. */
  readonly text: string | null;
}

export interface SheetResizeArgs {
  /** How tall the sheet is, in pixels. */
  readonly height: number;
}

export interface StoreDeleteArgs {
  /** The name it was kept under. */
  readonly key: string;
}

export interface StoreGetArgs {
  /** The name it was kept under. */
  readonly key: string;
}

export type StoreListArgs = Record<string, never>;

export interface StoreSetArgs {
  /** A name the plugin chooses, with no control characters. It is never a path. */
  readonly key: string;
  /** Any JSON, up to 64 KB once written. */
  readonly value: unknown;
}

export type SyncCheckArgs = Record<string, never>;

export type SyncRunArgs = Record<string, never>;

export interface TasksAddNoteArgs {
  /** The id of the task. */
  readonly task: string;
  /** What the note says. */
  readonly text: string;
}

export interface TasksCreateArgs {
  /** What the task says, in one line of up to 500 characters. */
  readonly title: string;
  /** The day it is for, as 2026-12-21, or 2026-12-21T09:30 with an hour in this computer's zone. */
  readonly day?: string;
  /** The day it is due by, written as day is. */
  readonly deadline?: string;
  /** The id of the list it goes in. Left out, the task goes in no list. */
  readonly list?: string;
  /**
   * The https:// page the task comes from, up to 2000 characters, with its host in ASCII as `new
   * URL()` writes it. A page makes one task: with one already, nothing is written and created is
   * false. Tisty takes away only what tracks, and takes GitHub's ways to write a page as one. The
   * rest is kept whole in the task, where the person reads it, so never send a page with a key in
   * it or a link that works once: one where Tisty sees a password or a key is refused.
   */
  readonly source?: string;
  /** Its first steps, in order: up to 50, each one line of up to 500 characters. */
  readonly steps?: readonly string[];
}

export interface TasksGetArgs {
  /** The id of the task. */
  readonly id: string;
}

export interface TasksListArgs {
  /** What next said, for the page that follows. */
  readonly after?: string;
  /** With status closed, the first day they were done on, that day too. */
  readonly from?: string;
  /** The id of a list, for the tasks in it alone. */
  readonly list?: string;
  /** Which ones to list. Left out, the open ones. */
  readonly status?: TaskStatus;
  /** With status closed, the last day they were done on, that day too. */
  readonly to?: string;
}

export type TasksListListsArgs = Record<string, never>;

export interface TasksListNotesArgs {
  /** The id of the task. */
  readonly task: string;
  /** What next said, for the notes before those. */
  readonly after?: string;
}

export interface TasksListRecordsArgs {
  /** The id of the task. */
  readonly task: string;
}

export interface TasksSearchArgs {
  /**
   * The words to find, every one of them, with a "quoted phrase" whole. Blank, it finds nothing.
   */
  readonly query: string;
  /** How many to tell at most. Left out, 20. */
  readonly limit?: number;
}

export interface TreeShowArgs {
  /** The whole tree, every time: what the last call said and this one does not is gone. */
  readonly rows: readonly TreeRow[];
  /** The id of the tree in the manifest. */
  readonly tree: string;
}

export type UiCopyArgs =
  | {
      /** The id of a task the plugin reads, to copy its link. */
      readonly task: string;
      readonly doc?: never;
      readonly text?: never;
      readonly png?: never;
    }
  | {
      /** The id of a document the plugin reads, to copy its link. */
      readonly doc: string;
      readonly task?: never;
      readonly text?: never;
      readonly png?: never;
    }
  | {
      /** Words to copy as plain text, never as HTML and without control characters. */
      readonly text: string;
      readonly task?: never;
      readonly doc?: never;
      readonly png?: never;
    }
  | {
      /** One SVG that says its size, which Tisty paints and copies as a PNG image. */
      readonly png: string;
      readonly task?: never;
      readonly doc?: never;
      readonly text?: never;
    };

export type UiLeaveArgs = Record<string, never>;

export interface UiOpenArgs {
  /** What to open. */
  readonly kind: OpenKind;
  /**
   * The id of the task, of the document or of the file, as Tisty gives it, or the name of the tag
   * without its #. Every kind needs it but settings, which takes none.
   */
  readonly id?: string;
  /** Whether to open the folder that holds the file instead of the file. Only for a file. */
  readonly inFolder?: boolean;
}

export interface UiSaveArgs {
  /** What kind of file it is, which is also its ending. */
  readonly kind: SaveKind;
  /** What the file says. For a png, a jpg or an svg, one SVG that says its size. */
  readonly text: string;
  /**
   * The name the dialog comes up with, without its ending. Without it, the title of the document
   * the block is in and its order there, or the plugin's own name in a view.
   */
  readonly name?: string;
}

export interface UiSetItemsArgs {
  /** The entries that change, each named once. All of them change, or none. */
  readonly items: readonly ItemChange[];
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

/** Who wrote something. Never the computer it came from. */
export type Author =
  /** The person. */
  | "person"
  /** An assistant. */
  | "agent"
  /** A plugin. */
  | "plugin";

/** One block of the plugin's own in a document it reads. */
export interface BlockFound {
  /** Whether its source was longer than fits. */
  readonly cut: boolean;
  /** The document it is in. */
  readonly doc: DocCard;
  /** The language it is written with, which may be mmd for mermaid. */
  readonly language: string;
  /** Its place among the document's blocks of that language, from 0. */
  readonly nth: number;
  /** The heading it sits under, or null when there is none but the document's own title. */
  readonly section: string | null;
  /** What the block holds. */
  readonly source: string;
}

/** A line that says something was decided. */
export interface Decision {
  /** The line, from 1. */
  readonly line: number;
  /** Whether it is struck out. */
  readonly replaced: boolean;
  /** What it says. Past 100 characters it is cut and ends in … */
  readonly said: string;
}

/** A document, without its words. */
export interface DocCard {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** When it was last written, or null when that is not known. */
  readonly changedAt: string | null;
  /** When it was made, or null when that is not known. */
  readonly createdAt: string | null;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly language: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
}

/** A document that holds the words. */
export interface DocFound {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** When it was last written, or null when that is not known. */
  readonly changedAt: string | null;
  /** When it was made, or null when that is not known. */
  readonly createdAt: string | null;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly language: string | null;
  /**
   * A line that holds at least one of the words, or null when there is none to show, as when the
   * title holds them all.
   */
  readonly line: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
}

/** A document with its words. */
export interface DocRead {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** What the document says, in Markdown. */
  readonly body: Body;
  /** When it was last written, or null when that is not known. */
  readonly changedAt: string | null;
  /** When it was made, or null when that is not known. */
  readonly createdAt: string | null;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /** The ideas on it an assistant left a mark on, waiting for the person. */
  readonly ideasFlagged: readonly MarkedIdea[];
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly language: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /** What to send as after for the words that follow, or null when there are no more. */
  readonly next: string | null;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /**
   * Names these exact words, for docs.update to change them only while they stand. Null when they
   * are not the whole document.
   */
  readonly print: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
}

/** A document that was written. */
export interface DocWritten {
  /** The id of the document. */
  readonly id: string;
  /** Names what it says now, to send to docs.update. */
  readonly print: string;
}

/** How the days of an open task stand today. */
export type Due =
  /** They are still to come. */
  | "ahead"
  /** It is for today. */
  | "today"
  /** Its day passed and it has no deadline. */
  | "late"
  /** Its day came and its deadline is still far. */
  | "underway"
  /** Its deadline is near. */
  | "due-soon"
  /** Its deadline passed. */
  | "overdue";

/** What an entry becomes when it is moved. */
export type EntryGoes =
  /** A task. */
  | "task"
  /** A note at the end of another document. */
  | "doc"
  /** A note under today in the diary. */
  | "diary";

/** Where an entry went. */
export interface EntryMoved {
  /** The id of the task or of the document that has it now. */
  readonly id: string;
  /**
   * Whether it was taken off where it was. When false, that document changed or was being written
   * meanwhile, and the entry is in both: do not move it again.
   */
  readonly removed: boolean;
  /**
   * The title of the task it became, once Tisty read the days and tags in its words, or null when
   * it went elsewhere.
   */
  readonly title: string | null;
}

/** What Tisty knows of a file. */
export interface FileFacts {
  /** How many bytes it has. */
  readonly bytes: number;
  /** When it last changed, or null when it is not on this computer. */
  readonly changedAt: string | null;
}

/** A folder of documents. */
export interface FolderCard {
  /** The name of its colour, or null. */
  readonly color: string | null;
  /** The name of its icon, or null. */
  readonly icon: string | null;
  /** The id of the folder. */
  readonly id: string;
  /** Its name, as the person sees it. */
  readonly name: string;
  /** The id of the folder it is in, or null: it is in none, or in one out of reach. */
  readonly parent: string | null;
}

/** Two nodes Tisty guesses go together, though nobody linked them. */
export interface Guess {
  /** The place of one of them in nodes. */
  readonly from: number;
  /** How sure the guess is, from 0 to 1. */
  readonly score: number;
  /** The words they share. */
  readonly shared: readonly string[];
  /** The place of the other in nodes. */
  readonly to: number;
}

/** Something Tisty guesses goes with it. */
export interface Guessed {
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** What made Tisty guess it. */
  readonly method: GuessedBy;
  /** How sure the guess is, from 0 to 1. */
  readonly score: number;
  /** The words they share. */
  readonly shared: readonly string[];
  /** How it stands, or null. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** What made Tisty guess that two things go together. */
export type GuessedBy =
  /** Words they share. */
  | "words"
  /** Words they share, one of them misspelt. */
  | "typo"
  /** Words that mean the same. */
  | "dictionary";

/** What holds now what an idea said. */
export interface IdeaInstead {
  /** The heading of the idea in that document, or null for all of it. */
  readonly heading: string | null;
  /** Its id, as tasks.get or docs.get takes it. It may be gone, or out of reach. */
  readonly id: string;
  /** What it is. */
  readonly kind: InsteadKind;
}

/** Why an assistant left a mark, waiting for the person. */
export interface IdeaMark {
  /** When it was left. */
  readonly at: string;
  /** What holds it now, for one that is duplicate, moved or superseded, or null. */
  readonly instead: IdeaInstead | null;
  /** Why it should go, or null when the assistant did not say. */
  readonly reason: IdeaReason | null;
  /** What the assistant said. */
  readonly said: string;
  /** The name of the assistant that left it, as the person reads it, or null. */
  readonly via: string | null;
}

/** Why an idea should go. */
export type IdeaReason =
  /** It says the same as another. */
  | "duplicate"
  /** It is somewhere else now. */
  | "moved"
  /** Another took its place. */
  | "superseded"
  /** What it says is not so. */
  | "wrong"
  /** Its time has passed. */
  | "obsolete"
  /** It was only a jotting. */
  | "scratch";

/** What a mark points to. */
export type InsteadKind =
  /** A task. */
  | "task"
  /** A document. */
  | "doc";

/** How much did not fit. */
export interface LeftOut {
  /** How many links. */
  readonly edges: number;
  /** How many nodes. */
  readonly nodes: number;
}

/** A task or a document with what is beside it, naming only what the plugin reaches. */
export interface LinkCard {
  /**
   * The tisty:// link of a task, a document or a page, as Tisty copies it for the person. Null for
   * a tag or a file, and when it could not be known.
   */
  readonly address: string | null;
  /** The tasks made from it. */
  readonly born: readonly Near[];
  /** How many bytes a document has, or null. */
  readonly bytes: number | null;
  /** When a document was last written, or null. */
  readonly changedAt: string | null;
  /** What cites it. */
  readonly citedBy: readonly Near[];
  /** What it cites. */
  readonly cites: readonly Near[];
  /** When a document was made, or null. */
  readonly createdAt: string | null;
  /** The day a task is for, as 2026-12-21, or null. */
  readonly day: string | null;
  /** The day a task is due by, as 2026-12-21, or null. */
  readonly deadline: string | null;
  /** The lines of a document that say something was decided, up to 60. */
  readonly decisions: readonly Decision[];
  /** How many more of them there are. */
  readonly decisionsMore: number;
  /** The files it uses. */
  readonly files: readonly UsedFile[];
  /** What Tisty guesses goes with it. */
  readonly guessed: readonly Guessed[];
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What came from its ideas. */
  readonly ideas: readonly Near[];
  /** The sheet of ideas it came from, or null. */
  readonly ideasFrom: Near | null;
  /** What it is. */
  readonly kind: NodeKind;
  /** The language a document is written in, or null. */
  readonly language: string | null;
  /** The same document in other languages. */
  readonly languages: readonly Tongue[];
  /** How many lines a document has, or null. */
  readonly lines: number | null;
  /** The addresses a task keeps. */
  readonly links: readonly string[];
  /** What mentions it. */
  readonly mentionedBy: readonly Near[];
  /** What it mentions. */
  readonly mentions: readonly Near[];
  /** What a task was made from, or null. */
  readonly origin: Near | null;
  /** The document it is a page of, or null. */
  readonly pageOf: Near | null;
  /** Its pages. */
  readonly pages: readonly Near[];
  /** The task it is part of, or null. */
  readonly partOf: Near | null;
  /** The tasks that are part of it. */
  readonly parts: readonly Near[];
  /** The name of the folder or the list it is in, or null. */
  readonly place: string | null;
  /** How much a task asks of the person, or null. */
  readonly priority: Priority | null;
  /** The headings of a document, in order. */
  readonly sections: readonly Section[];
  /** Where a task came from, or null. */
  readonly source: string | null;
  /**
   * How the days of a task stand today, or null for a document, a task with none and one that is
   * not open.
   */
  readonly standing: Due | null;
  /** How it stands. */
  readonly state: NodeState;
  /** How many steps a task has, or null when it has none. */
  readonly steps: StepsCount | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
  /** How many words a document has, or null. */
  readonly words: number | null;
}

/** A folder or a list some node is in. */
export interface LinkGroup {
  /** Whether it holds what assistants read of themselves. */
  readonly agents: boolean;
  /** The name of its colour, or null. */
  readonly color: string | null;
  /** The id of the folder or the list. */
  readonly id: string;
  /** Its name, as the person sees it. */
  readonly name: string;
}

/** A list of tasks. */
export interface ListCard {
  /** Whether the person put it away. */
  readonly archived: boolean;
  /** Its color as Tisty names it, or null. */
  readonly color: string | null;
  /** The id of the list. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
}

/** One page of a list that can be read to its end. */
export interface ListOfDocCard {
  /** What this page holds. */
  readonly items: readonly DocCard[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfFolderCard {
  /** What this page holds. */
  readonly items: readonly FolderCard[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfListCard {
  /** What this page holds. */
  readonly items: readonly ListCard[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskCard {
  /** What this page holds. */
  readonly items: readonly TaskCard[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskNote {
  /** What this page holds. */
  readonly items: readonly TaskNote[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskRecord {
  /** What this page holds. */
  readonly items: readonly TaskRecord[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** An idea with a mark on it. */
export interface MarkedIdea {
  /** The heading of the idea. */
  readonly heading: string;
  /** The mark on it. */
  readonly mark: IdeaMark;
  /** What the idea says. */
  readonly text: string;
}

/** Something beside a task or a document. */
export interface Near {
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** How it stands, or null for a tag or a file. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** The links between what the plugin reaches. */
export interface Network {
  /**
   * The links, each as numbers. The first three are the places in nodes of what links and of what
   * is linked, and the kind, which is 0 for a citation, 1 for a mention, 2 for what holds what, 3
   * for a tag and 4 for a file it uses. More numbers may follow them in a later version, and a kind
   * you do not know may come: leave them.
   */
  readonly edges: readonly (readonly [number, number, number, ...number[]])[];
  /** The folders and the lists the nodes are in. */
  readonly groups: readonly LinkGroup[];
  /** What Tisty guesses goes together. */
  readonly guessed: readonly Guess[];
  /** How much did not fit, or null when all did. */
  readonly leftOut: LeftOut | null;
  /** The place in nodes of the one to start beside, or null. */
  readonly near: number | null;
  /** What is linked. */
  readonly nodes: readonly Node[];
}

/** A node of the links. */
export interface Node {
  /** The day it was last touched, as 2026-12-21, or null when that is not known. */
  readonly day: string | null;
  /** The id of the folder or the list it is in, or null. */
  readonly group: string | null;
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** How it stands, or null for a tag or a file. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** What a node of the links is. */
export type NodeKind =
  /** A document. */
  | "doc"
  /** A page of a document. */
  | "page"
  /** A task. */
  | "task"
  /** A tag. */
  | "tag"
  /** A file kept in Tisty. */
  | "file";

/** How a task or a document stands. */
export type NodeState =
  /** A task still to do, or a document in use. */
  | "open"
  /** A task an assistant says is done, waiting for the person. */
  | "said-done"
  /** A task an assistant says is not to be done, waiting for the person. */
  | "said-dropped"
  /** A task that was done. */
  | "done"
  /** A task that was dropped. */
  | "dropped"
  /** A document that was archived. */
  | "archived";

/** The note that was written. */
export interface NoteWritten {
  /** The id of the note. */
  readonly id: string;
}

/** Whose task it is. */
export type Owner =
  /** The person's. */
  | "person"
  /** An assistant's. */
  | "agent";

/** A small picture of a file. */
export interface Preview {
  /** The picture as a data: address, made anew and no wider than 640 pixels. */
  readonly image: string;
}

/** How much a task asks of the person. */
export type Priority =
  /** Do it first. */
  | "do"
  /** Plan when to do it. */
  | "decide"
  /** Let someone else do it. */
  | "delegate"
  /** It can wait. */
  | "minor";

/** What a record keeps. */
export type RecordKind =
  /** A pull request. With no url, a branch that has none yet. */
  | "pr"
  /** An issue. */
  | "issue"
  /** Something left to do. */
  | "pending";

/** Where a record stands. */
export type RecordStage =
  /** It is under way. */
  | "open"
  /** A check or a review failed. */
  | "failed"
  /** What failed was fixed. */
  | "fixed"
  /** It was merged. */
  | "merged"
  /** It was solved. */
  | "solved"
  /** It was given up. */
  | "discarded";

/** A heading and what is under it. */
export interface Section {
  /** Its first byte, and the one past its last. */
  readonly bytes: Span;
  /** How deep it is, from 1. */
  readonly level: number;
  /** Its first and its last line, from 1. */
  readonly lines: Span;
  /** What the heading says. */
  readonly title: string;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfBlockFound {
  /** What fits. */
  readonly items: readonly BlockFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfDocFound {
  /** What fits. */
  readonly items: readonly DocFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfTaskFound {
  /** What fits. */
  readonly items: readonly TaskFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** From one place to another. */
export interface Span {
  /** Where it begins. */
  readonly from: number;
  /** Where it ends. */
  readonly to: number;
}

/** A step of a task. */
export interface StepCard {
  /** Whether it is ticked. */
  readonly done: boolean;
  /** The id of the step. */
  readonly id: string;
  /** What the step says. */
  readonly text: string;
}

/** How many steps a task has. */
export interface StepsCount {
  /** How many are done. */
  readonly done: number;
  /** How many an assistant says are done, waiting for the person. */
  readonly saidDone: number;
  /** How many there are. */
  readonly total: number;
}

/** A task, without what it holds. */
export interface TaskCard {
  /** Whether it is done. */
  readonly closed: boolean;
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** The id of the task. */
  readonly id: string;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** A task that holds the words. */
export interface TaskFound {
  /** Whether it is done. */
  readonly closed: boolean;
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** The id of the task. */
  readonly id: string;
  /**
   * A line that holds at least one of the words, or null when there is none to show, as when the
   * title holds them all.
   */
  readonly line: string | null;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** A note in a task's journal. */
export interface TaskNote {
  /** When it was written. */
  readonly at: string;
  /** What the note says. A secret Tisty knows by its shape comes cut out. */
  readonly body: Body;
  /** Who wrote it. */
  readonly by: Author;
  /** The id of the note. */
  readonly id: string;
  /** The id of the note that took its place, or null. */
  readonly replacedBy: string | null;
  /** The id of the step it is about, or null when it is about the whole task. */
  readonly step: string | null;
  /**
   * The assistant's name or the plugin's id, or null when it is not known or the person wrote it.
   */
  readonly via: string | null;
}

/** A task with what it holds. */
export interface TaskRead {
  /** Whether it is done. */
  readonly closed: boolean;
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** What was written to describe it, or null. */
  readonly description: string | null;
  /** The id of the task. */
  readonly id: string;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * What its page says, or null when it has none. Null too when docs.read does not reach it, which
   * a plugin kept to one folder never does.
   */
  readonly page: Body | null;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its steps, in order. */
  readonly steps: readonly StepCard[];
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** A pull request, an issue or something pending, filed on a task. */
export interface TaskRecord {
  /** When it was written. */
  readonly at: string;
  /** Its branch, or null. */
  readonly branch: string | null;
  /** Who wrote it. */
  readonly by: Author;
  /** Its last commit, or null. */
  readonly commit: string | null;
  /** The id of the record. */
  readonly id: string;
  /** What it is. */
  readonly kind: RecordKind;
  /** Its repository, or null. */
  readonly repo: string | null;
  /** Where it stands. */
  readonly stage: RecordStage;
  /** The id of the step it is about, or null when it is about the whole task. */
  readonly step: string | null;
  /** Its title. */
  readonly title: string;
  /** Its address, or null. */
  readonly url: string | null;
  /**
   * The assistant's name or the plugin's id, or null when it is not known or the person wrote it.
   */
  readonly via: string | null;
  /** Why it stands where it does, or null. */
  readonly why: string | null;
}

/** Which tasks to list. */
export type TaskStatus =
  /** Those still to do. */
  | "open"
  /** Those done. One that was dropped is never told. */
  | "closed";

/** The task that was written, or the one its source already had. */
export interface TaskWritten {
  /** Whether it was written now. Always true without source. */
  readonly created: boolean;
  /**
   * The id of the task, or null when there is one already that the plugin does not reach, or that
   * the person let go.
   */
  readonly id: string | null;
}

/** The same document in another language. */
export interface Tongue {
  /** The id of that document. */
  readonly doc: string;
  /** The language. */
  readonly language: string;
}

/** A file it uses. */
export interface UsedFile {
  /** The id of the file. */
  readonly id: string;
  /** The words that show it, or null. */
  readonly shows: string | null;
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

export interface RefusalData {
  readonly absent: AbsentData | SaidData;
  readonly "agents-off": SaidData;
  readonly barred: (LacksData & SaidData) | SaidData;
  readonly behind: SaidData;
  readonly busy: LaterData | SaidData;
  readonly changed: (ChangedData & SaidData) | SaidData;
  readonly denied: LacksData & SaidData;
  readonly failed: SaidData;
  readonly full: FullData | SaidData;
  readonly invalid: (InvalidData & SaidData) | SaidData;
  readonly locked: SaidData;
  readonly malformed: SaidData;
  readonly missing: SaidData;
  readonly "not-running": SaidData;
  readonly stopped: SaidData;
  readonly timeout: SaidData;
  readonly "too-big": SaidData;
  readonly unapproved: SaidData;
  readonly unfit: (CauseData & SaidData) | UnfitData;
  readonly unknown: SaidData;
  readonly unreadable: SaidData;
}

export interface TistyMethods {
  /**
   * Asks the person to put back the line Gemini reads the shared rules through. It writes too the
   * files that waited for that line. Tisty shows the person every document and file that would
   * change, and only their yes does it, for what was shown alone. Once for a click or a key in the
   * view that asks, within a second, or while one of its commands runs; a yes makes room for one
   * more. Permission `agents.write` (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.addLead": { args: AgentsAddLeadArgs; value: Answered };
  /**
   * Tells whether Agents is on in this computer, and which assistants it found. It looks inside no
   * folder of an assistant before the person says yes to Agents here. Permission `agents.read`
   * (medium) and `docs.read` (minimal). Since 1.0.
   */
  "agents.check": { args: AgentsCheckArgs; value: AgentsState };
  /**
   * Asks the person to add the words of a shared rule at the end of an assistant's own rule. Tisty
   * shows the person every document and file that would change, and only their yes does it, for
   * what was shown alone. Once for a click or a key in the view that asks, within a second, or
   * while one of its commands runs; a yes makes room for one more. Permission `agents.write`
   * (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.copyRule": { args: AgentsCopyRuleArgs; value: AgentMade };
  /**
   * Asks the person to make a hook, or to bring one found in a file of an assistant. A new one
   * starts with a script that lets every call through, and neither runs until it is registered.
   * With anything of a new one missing, Tisty opens its own form with the rest filled in, and
   * saving it is the yes: they may change all of it, or bring one instead. Once for a click or a
   * key in the view that asks, within a second, or while one of its commands runs; a yes makes room
   * for one more. Permission `agents.hooks` (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.createHook": { args: AgentsCreateHookArgs; value: AgentMade };
  /**
   * Asks the person to make an empty rule. Tisty shows the person every document and file that
   * would change, and only their yes does it, for what was shown alone. Once for a click or a key
   * in the view that asks, within a second, or while one of its commands runs; a yes makes room for
   * one more. Permission `agents.write` (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.createRule": { args: AgentsCreateRuleArgs; value: AgentMade };
  /**
   * Asks the person to make a skill. With its name, what it does or whom it is for missing, Tisty
   * opens its own form with the rest filled in, and saving it is the yes: they may change all of
   * it. Once for a click or a key in the view that asks, within a second, or while one of its
   * commands runs; a yes makes room for one more. Permission `agents.write` (critical) and
   * `docs.read` (minimal). Since 1.0.
   */
  "agents.createSkill": { args: AgentsCreateSkillArgs; value: AgentMade };
  /**
   * Tells how a document of Agents stands in each file it is written to on this computer. It is
   * null when the document carries nothing of an assistant. What a file outside Tisty says is told
   * by agents.getDiff, and the words that wait for the person only Tisty shows. Permission
   * `agents.read` (medium) and `docs.read` (minimal). Part of it needs `docs.locked` (medium) too.
   * Since 1.0.
   */
  "agents.get": { args: AgentsGetArgs; value: AgentDoc | null };
  /**
   * Gives the whole text of a file of an assistant, or of a copy kept of it. Nothing with a
   * password or a key Tisty knows is given. A copy remembers the documents its words came from, and
   * docs.read must reach them all. When nobody can tell which, as for one an earlier Tisty kept, or
   * one of them was deleted for good, it takes docs.locked. Such a copy may hold words of a kind
   * plugins are not shown. Permission `agents.resolve` (critical) and `docs.read` (minimal). Part
   * of it needs `docs.locked` (medium) too. Since 1.0.
   */
  "agents.getCopy": { args: AgentsGetCopyArgs; value: AgentCopy };
  /**
   * Compares what a file of an assistant says now with what Tisty would write there. Nothing comes
   * when both agree. There are more when either is longer than the lines compared. Permission
   * `agents.resolve` (critical) and `docs.read` (minimal). Part of it needs `docs.locked` (medium)
   * too. Since 1.0.
   */
  "agents.getDiff": { args: AgentsGetDiffArgs; value: SomeOfAgentLine };
  /**
   * Gives a hook of Tisty whole, with how it stands in each assistant. A distribution that is not
   * running is never started for it. Permission `agents.hooks` (critical) and `docs.read`
   * (minimal). Part of it needs `platform.wsl` (critical) too. Since 1.0.
   */
  "agents.getHook": { args: AgentsGetHookArgs; value: HookLook };
  /**
   * Tells how often each hook and each skill ran in the last month. Only of the ones whose document
   * docs.read reaches. The WSL distributions of a hook come only with platform.wsl. Permission
   * `agents.read` (medium) and `docs.read` (minimal). Part of it needs `platform.wsl` (critical)
   * too. Since 1.0.
   */
  "agents.getMeters": { args: AgentsGetMetersArgs; value: AgentsMeters };
  /**
   * Asks the person which side stays when a file of an assistant and its document say something
   * else. Tisty shows what would change, and only their yes does it. A file longer than the lines
   * compared comes in only for a document written to one place alone, and they read all of it
   * first. Once for a click or a key in the view that asks, within a second, or while one of its
   * commands runs; a yes makes room for one more. Permission `agents.resolve` (critical) and
   * `docs.read` (minimal). Since 1.0.
   */
  "agents.keep": { args: AgentsKeepArgs; value: Answered };
  /**
   * Lists the documents of the AGENTS folder that carry something of an assistant. They come in the
   * order the person gave them in the sidebar. A document docs.read does not reach is left out.
   * Permission `agents.read` (medium) and `docs.read` (minimal). Part of it needs `docs.locked`
   * (medium) too. Since 1.0.
   */
  "agents.list": { args: AgentsListArgs; value: ListOfAgentRow };
  /**
   * Lists the hooks of Tisty, or the ones found in the files of the assistants. One of Tisty whose
   * document docs.read does not reach is left out. Permission `agents.hooks` (critical) and
   * `docs.read` (minimal). Since 1.0.
   */
  "agents.listHooks": { args: AgentsListHooksArgs; value: ListOfHookListed };
  /**
   * Tells which assistants read the skills that are for all, and which skills fall short. It comes
   * empty until the person says yes to Agents on this computer. Permission `agents.read` (medium)
   * and `docs.read` (minimal). Since 1.0.
   */
  "agents.getReaders": { args: AgentsGetReadersArgs; value: AgentsReaders };
  /**
   * Tells which assistants worked on a task. The task has to be one tasks.read reaches. Permission
   * `agents.sessions` (medium) and `tasks.read` (minimal). Since 1.0.
   */
  "agents.listSessions": { args: AgentsListSessionsArgs; value: AgentSessions };
  /**
   * Tells what the assistants have on this computer that could still come into the AGENTS folder.
   * It names the files and says nothing of what they hold. To bring any, agents.openImport.
   * Permission `agents.read` (medium) and `docs.read` (minimal). Since 1.0.
   */
  "agents.getWaiting": { args: AgentsGetWaitingArgs; value: AgentsWaiting };
  /**
   * Asks the person to change whom a skill is for. All its files move at once, or none. The copies
   * in the folders it leaves stay there, and so does a file already in its new place with other
   * words: the person is told of both. Tisty shows the person every document and file that would
   * change, and only their yes does it, for what was shown alone. Once for a click or a key in the
   * view that asks, within a second, or while one of its commands runs; a yes makes room for one
   * more. Permission `agents.write` (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.moveSkill": { args: AgentsMoveSkillArgs; value: Answered };
  /**
   * Opens the dialog where the person picks which rules, skills and memories of their assistants to
   * bring. The plugin names no file and is told of none: only how many came in. Once for a click or
   * a key in the view that asks, within a second, or while one of its commands runs; a yes makes
   * room for one more. Permission `agents.import` (medium). Since 1.0.
   */
  "agents.openImport": { args: AgentsOpenImportArgs; value: AgentsImported };
  /**
   * Tells the folders a skill would be written to, against where it is now. It writes nothing.
   * Permission `agents.read` (medium) and `docs.read` (minimal). Since 1.0.
   */
  "agents.planSkill": { args: AgentsPlanSkillArgs; value: ListOfSkillFolder };
  /**
   * Asks the person to run a hook once for real, with a sample of what an assistant would send. It
   * registers nothing. They read the script to its end every time, a notice with a button stops it
   * while it runs, and it ends with the call. In a distribution, which starts if it was stopped,
   * what it runs may last until its time is up even so. Once for a click or a key in the view that
   * asks, within a second, or while one of its commands runs; a yes makes room for one more.
   * Permission `agents.hooks` (critical) and `docs.read` (minimal). Part of it needs `platform.wsl`
   * (critical) too. Since 1.0.
   */
  "agents.runHook": { args: AgentsRunHookArgs; value: HookTried };
  /**
   * Asks the person whether a rule or a skill applies on this computer. With false the file of a
   * rule stays as it is, and a skill that applied goes with all its documents: the copies nobody
   * changed are deleted, with a backup. Tisty shows the person every document and file that would
   * change, and only their yes does it, for what was shown alone. Once for a click or a key in the
   * view that asks, within a second, or while one of its commands runs; a yes makes room for one
   * more. Permission `agents.write` (critical) and `docs.read` (minimal). Since 1.0.
   */
  "agents.setHere": { args: AgentsSetHereArgs; value: Answered };
  /**
   * Asks the person to register a hook in the assistants it names, or to take it out of them. It
   * registers what its document says now. Taken out, the person says whether the entries it was
   * brought from go back. In a distribution, which starts if it was stopped, it does so there. Once
   * for a click or a key in the view that asks, within a second, or while one of its commands runs;
   * a yes makes room for one more. Permission `agents.hooks` (critical) and `docs.read` (minimal).
   * Part of it needs `platform.wsl` (critical) too. Since 1.0.
   */
  "agents.setHook": { args: AgentsSetHookArgs; value: Answered };
  /**
   * Asks the person to take out the entry a hook was brought from, once Tisty runs it, or to put it
   * back. Once for a click or a key in the view that asks, within a second, or while one of its
   * commands runs; a yes makes room for one more. Permission `agents.hooks` (critical) and
   * `docs.read` (minimal). Since 1.0.
   */
  "agents.setHookEntry": { args: AgentsSetHookEntryArgs; value: Answered };
  /**
   * Gives the block this page draws, or this window works on. In its window it says the words the
   * window last knew: those it opened with, those written from it, or those block.update was
   * refused over as changed. A change made in the document meanwhile is learnt from that refusal.
   * The next block.update goes over the words it gives. Permission `ui.blocks` (minimal). Since
   * 1.0.
   */
  "block.get": { args: BlockGetArgs; value: BlockSaid };
  /**
   * Says the block's window holds words not saved, so Tisty asks before it closes. Tisty asks
   * before the window closes and before it quits. A page that stops holds nothing any more.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.hold": { args: BlockHoldArgs; value: null };
  /**
   * Opens the block: its window, or what a press on it opens. Once for a click or a key in the
   * block's own frame, within a second. Do not send it for a press on a control of the block's own.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.open": { args: BlockOpenArgs; value: null };
  /**
   * Shows the person a change to the block, which Tisty writes once they accept. The answer only
   * says it was heard. What the person decided comes later, as block.decided. Permission
   * `ui.blocks` (minimal). Since 1.0.
   */
  "block.propose": { args: BlockProposeArgs; value: null };
  /**
   * Makes the block as tall as what it draws. Past the limits it stays at them, and a block that
   * keeps growing by itself is held where it got to. Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.resize": { args: BlockResizeArgs; value: null };
  /**
   * Lends Tisty the drawing, so the person can look at it large among the page's pictures. Tisty
   * keeps the last one, and only as an image. From then on a press on the block while the document
   * is written opens its words in place. Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.setDrawing": { args: BlockSetDrawingArgs; value: null };
  /**
   * Writes the block in its document, over the words the plugin last knew it by. Those are the ones
   * block.get gave last, or the last ones written from this window. To write over what changed
   * meanwhile, ask block.get first. Permission `blocks.write` (medium). Since 1.0.
   */
  "block.update": { args: BlockUpdateArgs; value: null };
  /**
   * Lists the documents the plugin reaches. Up to 500 at a time, oldest first, without their words.
   * A locked or archived one comes only with docs.locked. A folder that is not there, or out of its
   * reach, gives none. Permission `docs.read` (minimal) or `docs.private` (risky). Part of it needs
   * `docs.locked` (medium) too. Since 1.0.
   */
  "docs.list": { args: DocsListArgs; value: ListOfDocCard };
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky). Part of it needs
   * `docs.locked` (medium) too. Since 1.0.
   */
  "docs.get": { args: DocsGetArgs; value: DocRead };
  /**
   * Lists the folders the plugin reaches. In the person's order. With docs.private alone, the ones
   * that hold a document of its type. Permission `docs.read` (minimal) or `docs.private` (risky).
   * Since 1.0.
   */
  "docs.listFolders": { args: DocsListFoldersArgs; value: ListOfFolderCard };
  /**
   * Puts a text in place of all a document says. Only while print names what it says now. Tisty
   * keeps what it said before in its history, and tells the person unless the entry is their own.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.update": { args: DocsUpdateArgs; value: DocWritten };
  /**
   * Adds a text at the end of a document. Tisty keeps what it said before in its history, and tells
   * the person unless the entry is their own. Permission `docs.write` (medium). Since 1.0.
   */
  "docs.append": { args: DocsAppendArgs; value: DocWritten };
  /**
   * Adds an entry to a type, the way that type is written. Under today for a type written by days,
   * or one more for a type written by entries. Through a plugin that comes with Tisty an entry is
   * the person's own word; through any other it is the plugin's, and in the diary its words go
   * under the minute and the plugin's name. An idea or a note holds up to 140 characters.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.addEntry": { args: DocsAddEntryArgs; value: DocWritten };
  /**
   * Creates a document in a folder the plugin reaches, or loose. Loose is only for a plugin that
   * reaches every document: one kept to a folder has to name it. Tisty tells the person. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.create": { args: DocsCreateArgs; value: DocWritten };
  /**
   * Lifts the mark an assistant left on an idea. The words stay as they are. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.unflag": { args: DocsUnflagArgs; value: DocWritten };
  /**
   * Moves an entry from a document written by entries, such as the ideas, or shown as notes, to a
   * task, another document or the diary. It is written there first and taken off here next, so it
   * may be in both places, never in none: removed says which. A task also needs tasks.write, and is
   * the person's. Through a plugin that comes with Tisty it stays the person's own word; through
   * any other it is told as the plugin's. In a task, its words are read as Tisty reads the ones a
   * person captures: a date, a tag or the name of a list there is becomes the task's. Permission
   * `docs.write` (medium). Part of it needs `tasks.write` (medium) too. Since 1.0.
   */
  "docs.moveEntry": { args: DocsMoveEntryArgs; value: EntryMoved };
  /**
   * Searches the documents the plugin reads, best match first. It looks in titles and words with
   * Tisty's own search, and never says that something out of reach matched. A locked or archived
   * document is found only with docs.locked. Permission `docs.read` (minimal) or `docs.private`
   * (risky). Part of it needs `docs.locked` (medium) too. Since 1.0.
   */
  "docs.search": { args: DocsSearchArgs; value: SomeOfDocFound };
  /**
   * Finds the plugin's own blocks in the documents it reads. The mermaid and mmd blocks are the
   * plugin's own only while it draws them. An archived document is never looked at, and a locked
   * one only with docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky), and also
   * `ui.blocks` (minimal). Part of it needs `docs.locked` (medium) too. Since 1.0.
   */
  "docs.listBlocks": { args: DocsListBlocksArgs; value: SomeOfBlockFound };
  /**
   * Asks the person for files outside Tisty the manifest names, and waits for their answer. Once
   * for a click or a key in the view that asks, within a second, or while one of its commands runs;
   * a yes makes room for one more. It answers at once when there is nothing left to ask. A no
   * stands until Tisty opens again, and so does a name the person left out or took back. The plugin
   * learns which names it may use, never where they are. Permission `linked.status` (medium) or
   * `linked.read` (critical) or `linked.write` (critical) or `linked.resolve` (critical). Since
   * 1.0.
   */
  "linked.ask": { args: LinkedAskArgs; value: LinkedApproved };
  /**
   * Tells how the files the plugin wrote outside Tisty stand. It never says a word, a size or a
   * print of what the file holds now. A file the person no longer approves is left out. Permission
   * `linked.status` (medium) or `linked.read` (critical) or `linked.write` (critical) or
   * `linked.resolve` (critical). Since 1.0.
   */
  "linked.check": { args: LinkedCheckArgs; value: ListOfLinkedStatus };
  /**
   * Reads a file outside Tisty the person approved. It is judged on the file as it stands then, not
   * on an earlier list. Permission `linked.read` (critical). Since 1.0.
   */
  "linked.get": { args: LinkedGetArgs; value: LinkedText };
  /**
   * Lists the files outside Tisty the person approved for the plugin on this computer. It follows
   * no link. A name the system keeps from Tisty comes in barred, and with nothing left to list the
   * call is refused instead. Permission `linked.read` (critical). Since 1.0.
   */
  "linked.list": { args: LinkedListArgs; value: LinkedList };
  /**
   * Asks the person to write documents into files outside Tisty, or to take away files the plugin
   * wrote. Tisty works out the bytes and shows what changes; the plugin learns only how each file
   * ended. All go in one question, where the person may leave out any of them, and one that cannot
   * be written stops no other. One alone that cannot be asked for is refused as a call; one that
   * was ends as done, declined or failed, and its item tells why. It is asked for as linked.ask is.
   * A change the person said no to is not asked for again, and after three noes in a row nothing is
   * until Tisty opens again: both are answered as declined. Permission `linked.write` (critical).
   * Part of it needs `docs.read` (minimal) too. Since 1.0.
   */
  "linked.propose": { args: LinkedProposeArgs; value: LinkedChanged };
  /**
   * Asks the person to settle files the plugin wrote that moved outside Tisty. They are asked for,
   * and end, as those of linked.propose. To write the document over the file again, propose it.
   * Leaving a file as it is, with neither, asks nothing. Permission `linked.resolve` (critical).
   * Part of it needs `docs.read` (minimal) and `docs.write` (medium) too. Since 1.0.
   */
  "linked.resolve": { args: LinkedResolveArgs; value: LinkedChanged };
  /**
   * Reads the links between the tasks and the documents the plugin reaches. With the tags and the
   * files beside them. It is null while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getNetwork": { args: LinksGetNetworkArgs; value: Network | null };
  /**
   * Reads what is beside one task or document. It names only what the plugin reaches. It is null
   * for a tag or a file, and while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getCard": { args: LinksGetCardArgs; value: LinkCard | null };
  /**
   * Reads the size of a file beside something the plugin reaches.  Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getFile": { args: LinksGetFileArgs; value: FileFacts };
  /**
   * Reads a small picture of a file beside something the plugin reaches. Tisty draws it anew from
   * the picture, and never hands over the file. It is null for what is no picture, for one Tisty
   * cannot draw anew, as an SVG or an AVIF, and for a file that is not on this computer. Permission
   * `links.read` (minimal). Since 1.0.
   */
  "links.getPreview": { args: LinksGetPreviewArgs; value: Preview | null };
  /**
   * Copies the whole path of one place of the document, for the person to open it. Once for a click
   * or a key in the card, within a second, and never out of the card. Tisty puts the person's own
   * folder where the plugin sees {home}, and the plugin never receives the whole path. Permission
   * `ui.cards` (minimal) and `ui.copy` (medium). Since 1.0.
   */
  "card.copyPath": { args: CardCopyPathArgs; value: null };
  /**
   * Opens Tisty's own menu of one place of the document, to pause or resume it. It opens once for a
   * click or a key in the card, within a second, and never out of the card. Tisty draws it, names
   * the place and does what the person chooses. It answers the same whatever they choose, or if
   * there is nothing to choose there. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.openMenu": { args: CardOpenMenuArgs; value: null };
  /**
   * Says how tall the plugin's card over a document is. Say it once the card is drawn and after
   * each card.changed. A page with no height is one the browser slows down, so measure it there and
   * then, not when it is told of a new size. Tisty keeps the height for each document and opens it
   * so the next time. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.resize": { args: CardResizeArgs; value: null };
  /**
   * Sends a request to a host the person approved. Tisty sends it, since a frame reaches nothing by
   * itself. A redirect is followed only to another approved host, and with a secret only to its
   * own: to any other, the answer is the redirect itself, with its location. One that fails may
   * have reached the host all the same, so think before sending it again. Permission
   * `network.fetch` (risky). Since 1.0.
   */
  "network.fetch": { args: NetworkFetchArgs; value: Fetched };
  /**
   * Shows a notice of the system under the plugin's own name. None goes out while the person writes
   * in focus mode. A newer one of the plugin takes the place of the last. Permission `notices.show`
   * (medium). Part of it needs `ui.open` (minimal) and `ui.views` (minimal) too. Since 1.0.
   */
  "notices.show": { args: NoticesShowArgs; value: Shown };
  /**
   * Has Tisty ask the person for what a method lacks, and answers with what it lacks after that. In
   * a dialog of Tisty's own. Once for a click or a key in the view that asks, within a second, or
   * while one of its commands runs; a yes makes room for one more. Each thing is asked for once
   * until Tisty opens again. Past the limit, or when what lacks can never be given or is the
   * notices the person turned off, it asks nothing and answers what lacks. No permission. Since
   * 1.0.
   */
  "permissions.ask": { args: PermissionsAskArgs; value: Lacking };
  /**
   * Tells what a method would lack if it were called now. With it an option can be left out, or
   * explained before it is offered. It brings up no question. No permission. Since 1.0.
   */
  "permissions.check": { args: PermissionsCheckArgs; value: Lacking };
  /**
   * Lists every Linux the person has on Windows. It reads what is registered and what runs, and
   * starts none. Permission `platform.wsl` (critical). Since 1.0.
   */
  "platform.listWsl": { args: PlatformListWslArgs; value: ListOfWslDistro };
  /**
   * Asks the person to run a script once on this computer. They read it whole every time, and a yes
   * is never remembered. It reads no input and runs in an empty folder of its own. When it ends, or
   * the plugin or Tisty does, Tisty ends what it started too, but for what steps out on purpose.
   * Permission `processes.run` (critical). Since 1.0.
   */
  "processes.run": { args: ProcessesRunArgs; value: ProcessEnded };
  /**
   * Reads what the person chose for this plugin. Every setting its manifest names, each with its
   * default where nothing was chosen. What each may be is told by its kind in the manifest: true or
   * false for a toggle, a text for a choice or a text, a number for a number, the id of a folder or
   * a list, or null with none. Of a secret, only true or false: whether there is one for its host.
   * Only the person writes them. When one changes, Tisty calls the plugin with settings.changed.
   * Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.get": { args: SettingsGetArgs; value: Readonly<Record<string, unknown>> };
  /**
   * Says what the sheet holds and has not saved, so Tisty can save it if the page goes. Only a
   * sheet that draws the document itself has it. Say it at each change, before its docs.update, and
   * null once nothing is left. If the page goes before that write lands, Tisty makes it, under the
   * same rules; refused, the words wait for the person. Permission `ui.sheets` (medium) or
   * `ui.sheets-others` (risky). Since 1.0.
   */
  "sheet.hold": { args: SheetHoldArgs; value: null };
  /**
   * Makes the sheet as tall as what it draws. Only a sheet laid out by days has it. Past the limits
   * it stays at them, and one that keeps growing by itself is held where it got to. Tisty opens it
   * at that height the next time. Permission `ui.sheets` (medium) or `ui.sheets-others` (risky).
   * Since 1.0.
   */
  "sheet.resize": { args: SheetResizeArgs; value: null };
  /**
   * Reads what the plugin kept under a name. What a plugin keeps is its own, stays on this computer
   * and leaves with the plugin. Permission `store.own` (minimal). Since 1.0.
   */
  "store.get": { args: StoreGetArgs; value: Stored };
  /**
   * Keeps something under a name, in place of what was there. It is never synced to the person's
   * other computers, so a plugin has to work with nothing kept. Permission `store.own` (minimal).
   * Since 1.0.
   */
  "store.set": { args: StoreSetArgs; value: null };
  /**
   * Lets go of what the plugin kept under a name. Every other name stays as it is. Permission
   * `store.own` (minimal). Since 1.0.
   */
  "store.delete": { args: StoreDeleteArgs; value: Deleted };
  /**
   * Lists the names the plugin kept something under. In alphabetical order. Permission `store.own`
   * (minimal). Since 1.0.
   */
  "store.list": { args: StoreListArgs; value: ListOfKey };
  /**
   * Tells how this computer syncs and when it last did. It never tells where, with whom or under
   * which account. Permission `sync.read` (medium). Since 1.0.
   */
  "sync.check": { args: SyncCheckArgs; value: SyncState };
  /**
   * Sets out a round of sync, both ways, as one of Tisty's own. Only while a command of the plugin
   * runs or its view is in front, and only when Tisty itself would sync. One held back or with
   * nothing to sync through does not count for the day. Permission `sync.run` (risky). Since 1.0.
   */
  "sync.run": { args: SyncRunArgs; value: RoundRun };
  /**
   * Lists the tasks the plugin reaches. Up to 500 at a time, oldest first. One that was dropped, or
   * put out of sight, is never told. A list that is not there, or out of its reach, gives none.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.list": { args: TasksListArgs; value: ListOfTaskCard };
  /**
   * Reads one task whole: its description, its steps and its page. An open one or a done one.
   * Permission `tasks.read` (minimal). Part of it needs `docs.read` (minimal) too. Since 1.0.
   */
  "tasks.get": { args: TasksGetArgs; value: TaskRead };
  /**
   * Lists the lists of tasks the plugin reaches. In the person's order. Permission `tasks.read`
   * (minimal). Since 1.0.
   */
  "tasks.listLists": { args: TasksListListsArgs; value: ListOfListCard };
  /**
   * Creates a task of the person's in a list the plugin reaches. From then on the plugin only
   * leaves notes on it, as on any other of theirs. A plugin kept to one list has to name it. Tisty
   * writes it as this computer's agent, signed by the plugin, and tells the person. With a source
   * that has a task already, open or done, it writes nothing and gives that one back; one the
   * person deleted or dropped is not made again. Where two computers make it before either syncs,
   * Tisty may keep only one, or leave both: called again with the same source, it gives back one
   * that stands. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
  /**
   * Leaves a note in a task's journal. Also on a task of the person's. Tisty writes it as this
   * computer's agent and tells the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.addNote": { args: TasksAddNoteArgs; value: NoteWritten };
  /**
   * Lists the notes in a task's journal. Newest first, each cut past 10,000 characters. A secret
   * Tisty knows by its shape comes cut out. Permission `tasks.journal` (medium) and `tasks.read`
   * (minimal). Since 1.0.
   */
  "tasks.listNotes": { args: TasksListNotesArgs; value: ListOfTaskNote };
  /**
   * Lists the pull requests, issues and pending items filed on a task. Each comes as it stands now.
   * Permission `tasks.journal` (medium) and `tasks.read` (minimal). Since 1.0.
   */
  "tasks.listRecords": { args: TasksListRecordsArgs; value: ListOfTaskRecord };
  /**
   * Searches the tasks the plugin reads, open and done. It finds a task by what tasks.get tells of
   * it: its title, description, tags, steps and, where docs.read reaches it, its page. It never
   * says that something out of reach matched. Permission `tasks.read` (minimal). Part of it needs
   * `docs.read` (minimal) too. Since 1.0.
   */
  "tasks.search": { args: TasksSearchArgs; value: SomeOfTaskFound };
  /**
   * Says which rows a folder of Tisty's own shows in the sidebar. Tisty draws them. The words come
   * from the manifest: only the names of agents and skills are free. A row that names what the
   * plugin may not read, or what is not under the root, is left out without a word, and a document
   * of the folder that no row names goes at the end, so none is hidden. Tisty keeps the last tree
   * on this computer and shows it when it opens, until the plugin is turned off, removed or
   * updated. One plugin draws a folder at a time: Tisty's own first, and otherwise the first by its
   * id. Permission `ui.trees` (minimal). Since 1.0.
   */
  "tree.show": { args: TreeShowArgs; value: null };
  /**
   * Copies the link of a task or a document, a text or an image for the person to paste. Once for a
   * click or a key in the frame that asks, within a second. A link is answered the same whether or
   * not it was copied, so a plugin learns nothing it could not read. Permission `ui.copy` (medium).
   * Since 1.0.
   */
  "ui.copy": { args: UiCopyArgs; value: null };
  /**
   * Goes back where the person was before the plugin's view. As Escape does in Tisty's own views.
   * It does nothing out of a view in front. Permission `ui.views` (minimal). Since 1.0.
   */
  "ui.leave": { args: UiLeaveArgs; value: null };
  /**
   * Opens a task, a document, a tag, a file or the plugin's own settings in Tisty. It answers the
   * same whether or not there is such a thing, so a plugin learns nothing it could not read. A file
   * and the plugin's own settings open only right after the person presses something in the page.
   * Permission `ui.open` (minimal). Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
  /**
   * Saves a file the plugin made where the person says, in Tisty's own dialog. Once for a click or
   * a key in the frame that asks, within a second. Tisty paints a png or a jpg from the SVG, at
   * twice its size where that fits and a jpg on white; an svg is saved without what it could run or
   * fetch. The plugin is never told where it was saved. Permission `ui.save` (medium). Since 1.0.
   */
  "ui.save": { args: UiSaveArgs; value: Answered };
  /**
   * Shows, hides, disables, marks or counts the plugin's own entries. Only what its manifest
   * declares, and never its words: titles and reasons come from the manifest. It lasts while the
   * plugin is on, so a plugin says it again when it starts. What is in a block's window changes
   * from the page of that window and only there: each window has its own. Permission `ui.bars`
   * (minimal) or `ui.views` (minimal). Part of it needs `ui.blocks` (minimal) and `ui.commands`
   * (minimal) too. Since 1.0.
   */
  "ui.setItems": { args: UiSetItemsArgs; value: null };
}

export interface PluginMethods {
  /**
   * Tells the block's page what the person is writing in it, so it draws along. It comes while the
   * words are written in place, and once more with the saved ones when they are left as they were.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.changed": { args: BlockChangedArgs; value: null };
  /**
   * Tells the block's window what the person decided on its proposal.  Permission `ui.blocks`
   * (minimal). Since 1.0.
   */
  "block.decided": { args: BlockDecidedArgs; value: null };
  /**
   * Asks the block's picture page for one block as an SVG, for paper, Word, the web, Folio and the
   * document itself. Answered late or in another way, the block leaves as its code. A page that
   * says it cannot draw one is still asked for the next. In the document the picture stands for the
   * block, whose own page opens as the person reaches it and may close once they leave it unused.
   * Permission `ui.blocks` (minimal). Since 1.0.
   */
  "block.draw": { args: BlockDrawArgs; value: Drawing };
  /**
   * Tells the plugin that something changed, here or on another computer. It says how things ended,
   * not each step, and it opens the page out of sight to say it, save to a plugin with views and no
   * commands, trees, awake or sharing of its own, which hears only in the ones open. Read once when
   * a page opens. Of a kind it may not read it hears nothing, and of documents and folders only
   * when one it may read changed. While the page has not answered one, the next ones of its kind
   * are told together. Permission `events.hear` (minimal). Since 1.0.
   */
  "events.changed": { args: EventsChangedArgs; value: null };
  /**
   * Hands the plugin what the person wrote in one of its modes of the quick capture. To answer is
   * to say the words are kept, so answer once they are written. With an error or no answer they
   * stay in the capture and the person may send them again: the same words can come twice, and are
   * never lost. A plugin with no commands has its page opened when the person chooses the mode and
   * closed a minute after its last answer: what is not written by then is lost. Permission
   * `ui.capture` (risky). Since 1.0.
   */
  "capture.keep": { args: CaptureKeepArgs; value: null };
  /**
   * Tells the card over a document of the AGENTS folder to look at it again. It comes when any of
   * these changes, and with the same ones when the words or the files of the document did. The
   * first ones come in the hello of the page, as card. Another document is another page. Permission
   * `ui.cards` (minimal). Since 1.0.
   */
  "card.changed": { args: CardChangedArgs; value: null };
  /**
   * Runs one of the plugin's commands, which the person chose. Answer when it is done, with null
   * unless it opened a menu. If it fails, Tisty tells the person that the plugin did not do it.
   * When it failed because Tisty refused one of its calls meanwhile, answer with the code and the
   * message of that refusal, and Tisty tells them why in its own words; it shows no words of the
   * plugin. Until then the plugin may open and ask what a click of the person lets it. Permission
   * `ui.commands` (minimal). Since 1.0.
   */
  "command.run": { args: CommandRunArgs; value: CommandDone | null };
  /**
   * Tells the plugin that Tisty changed its colors or its language. The first ones come in the
   * hello a page starts with, in the same shape. No permission. Since 1.0.
   */
  "look.changed": { args: LookChangedArgs; value: null };
  /**
   * Tells the plugin that what the system lets through may have changed. Look again with
   * permissions.check at what it was told it lacked. No permission. Since 1.0.
   */
  "permissions.changed": { args: PermissionsChangedArgs; value: null };
  /**
   * Asks the plugin whether it still answers. Any answer will do. A page that gives none stops, and
   * Tisty tells the person. No permission. Since 1.0.
   */
  ping: { args: PingArgs; value: null };
  /**
   * Tells the plugin that the person changed one of its settings. In whichever window they did.
   * Read them again with settings.get. Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.changed": { args: SettingsChangedArgs; value: null };
  /**
   * Asks the plugin whether a share is still there. It changes nothing. Permission `share.provider`
   * (risky). Since 1.0.
   */
  "share.check": { args: ShareCheckArgs; value: ShareStanding };
  /**
   * Asks the plugin to share a document the person sends through it. It comes once the person picks
   * the plugin in the Share dialog and reads what leaves. Sent again, it brings the share it takes
   * the place of. Permission `share.provider` (risky). Part of it needs `network.fetch` (risky)
   * too. Since 1.0.
   */
  "share.create": { args: ShareCreateArgs; value: ShareMade };
  /**
   * Asks the plugin to stop a share, so its link opens nothing. It is asked even of a plugin that
   * lost its hosts, and then network.fetch answers denied. Answer only once the service stopped it,
   * since Tisty forgets the share: refuse it as busy when you could not. A share the service no
   * longer holds is stopped already: answer as done. Permission `share.provider` (risky). Part of
   * it needs `network.fetch` (risky) too. Since 1.0.
   */
  "share.delete": { args: ShareDeleteArgs; value: null };
  /**
   * Asks the plugin to make a share last longer. The document is not sent again. Permission
   * `share.provider` (risky). Part of it needs `network.fetch` (risky) too. Since 1.0.
   */
  "share.renew": { args: ShareRenewArgs; value: ShareRenewed };
  /**
   * Tells a sheet to look at its document again. It comes when any of these changes, and with the
   * same ones when the document says something else: read it then with docs.get. The first ones
   * come in the hello of the page, as sheet. Permission `ui.sheets` (medium) or `ui.sheets-others`
   * (risky). Since 1.0.
   */
  "sheet.changed": { args: SheetChangedArgs; value: null };
}

/** How a plugin calls Tisty: what goes away in the next major version is marked, with what to use. */
export interface TistyCall {
  <M extends keyof TistyMethods>(
    method: M,
    args: TistyMethods[M]["args"],
  ): Promise<TistyMethods[M]["value"]>;
}

// What a plugin adds to the window, as its manifest declares it and Tisty checked it.
// Where an option goes: the menu of a document, a task, a folder or a list, or that of the plugin's own entry in the
// sidebar. It goes last there, under the plugin's name, and only where the plugin may read what the menu opened on.
// "block" is the header of the window of its blocks, which Tisty draws: up to three buttons, the last one the main one.
export type BarPlace = "doc" | "task" | "folder" | "list" | "view" | "block";

// What must hold for an option to show; Tisty judges it and the plugin is not asked. `kinds` are "doc", "diary", "ideas"
// or the plugin's own, and with `locked` goes only on a document. `archived` goes on a document, a folder or a list.
// A locked or archived document is read only with docs.locked, and a private one, as the diary is at first, only with
// docs.private: without it, an option for them never shows.
export interface BarWhen {
  readonly kinds?: readonly string[];
  readonly locked?: boolean;
  readonly archived?: boolean;
}

export interface PluginCommand {
  readonly id: string;
  readonly title: string;
}

// Who draws the header of a view: Tisty, with its title and the name of the plugin, or its own page. With "own" Tisty
// keeps only the strip on top that moves the window, 44 px high, and says at its right end which plugin shows the view,
// unless it is one of Tisty's own.
export type ViewHeader = "tisty" | "own";

// What stands over a view while it opens. "tisty" is what any view has: Tisty's own wait, seen only past 300 ms and until
// the page has read what it asked for. With "own" the page paints its own from the start. With "until-asked" Tisty covers
// the view from the start until its page has asked for all of `ahead`, so it paints itself first and then asks.
export type ViewOpening = "tisty" | "own" | "until-asked";

// The reads a view may have made ahead: none needs an id the manifest cannot know.
export type AheadMethod =
  | "tasks.list"
  | "tasks.listLists"
  | "docs.list"
  | "docs.listFolders"
  | "links.getNetwork"
  | "store.get"
  | "store.list"
  | "settings.get"
  | "sync.check"
  | "agents.check"
  | "agents.list"
  | "agents.getWaiting"
  | "agents.getMeters";

// A read Tisty makes while the page still loads. The page asks for it as for any other, with the same arguments, and gets
// that answer. It is made only while the person allows its permission, and let go when the page has not asked within 10 s.
export interface PluginAhead {
  readonly method: AheadMethod;
  // Left out when it takes none. Tisty adds `near` to `links.getNetwork` when it told the page one.
  readonly args?: Readonly<Record<string, unknown>>;
}

export interface PluginView {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly entry: string;
  // Left out, "tisty".
  readonly header?: ViewHeader;
  // Up to three, each method once.
  readonly ahead?: readonly PluginAhead[];
  // Left out, "tisty". "until-asked" needs `ahead`.
  readonly opening?: ViewOpening;
}

export interface PluginBarItem {
  readonly id: string;
  // In "block", `{document}` stands for the name of the document: Tisty writes it, and the plugin is never told. The
  // button that names it is the one that saves, and Ctrl+S or ⌘S runs it while the keys are out of the page.
  readonly title: string;
  readonly where: BarPlace;
  // One of `commands`, told to the main page. In "block" it is not declared there: only the page of that window is told.
  // Left out, only in "block", the title is no button but words under the name of the window, shown while they are active.
  readonly command?: string;
  // Only in "block": the button opens a menu, drawn by the page of the window at its top edge, `left` pixels in. The page
  // answers the command when the menu closes, with `{ back: true }` for the keys to go back to the button.
  // It hears the keys on its whole window: on a Mac a page cannot give a row the focus before the person touches it.
  readonly menu?: boolean;
  // One of the icons a view takes; without it, a puzzle piece.
  readonly icon?: string;
  readonly when?: BarWhen;
  // Why it cannot be chosen, said while the plugin has it disabled with `ui.setItems`.
  readonly reason?: string;
}

export interface PluginBlock {
  // The fence it goes in: the plugin's id, a colon and a name. Tisty's own `mermaid` goes to one Tisty reviewed.
  readonly language: string;
  readonly title: string;
  readonly entry: string;
  // A page of its own where the block is worked on at length and written back to its fence.
  readonly window?: string;
  readonly picture?: string;
  readonly starter?: string;
}

export interface PluginChoice {
  readonly id: string;
  readonly title: string;
}

// The person's choices, drawn by Tisty in Settings, Plugins under settings.own; a folder or a list is one of
// Tisty's, by its id, and only a list the plugin reads or writes tasks in. A secret is kept by the system and never told to
// the plugin, which names it in `network.fetch` for Tisty to send in a header, and only to `host`, one of its approved hosts.
export type PluginSetting = {
  readonly id: string;
  readonly title: string;
  readonly hint?: string;
} & (
  | { readonly kind: "toggle"; readonly default: boolean }
  | { readonly kind: "choice"; readonly options: readonly PluginChoice[]; readonly default: string }
  | { readonly kind: "text"; readonly default: string }
  | {
      readonly kind: "number";
      readonly min: number;
      readonly max: number;
      readonly step: number;
      readonly default: number;
    }
  | { readonly kind: "folder" }
  | { readonly kind: "list" }
  | { readonly kind: "secret"; readonly host: string }
);

// A mode of the quick capture, beside Tisty's own, under ui.capture. The window, its keys and the field are Tisty's:
// the plugin hears nothing until the person keeps the words, and then only those kept in its own mode, sent to its main
// page as a `capture.keep` call. `to` tells the person where they go. `most` holds them to that many characters.
export interface PluginCapture {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly hint: string;
  readonly to: string;
  readonly most?: number;
}

// The page that shows the documents of a type: one the plugin declares, under ui.sheets, or one it does not, under the
// risky ui.sheets-others. Each kind is asked for by a permission of its own. With
// "own" the page draws the document; with "days", for a type written by days, Tisty draws them and the page sits above
// them and says its height with `sheet.resize`. Tisty always draws who shows it and a way out to the document as any other,
// and opens it so when the plugin may not read it, or write it where the type is not its own.
// `menu` names up to 3 of the plugin's commands for the entry the type has in the sidebar.
export interface PluginSheet {
  readonly kind: string;
  readonly entry: string;
  readonly layout: "own" | "days";
  readonly menu?: readonly string[];
}

export interface PluginStart {
  readonly id: string;
  readonly title: string;
  readonly source: string;
}

export interface PluginCreate {
  readonly id: string;
  readonly title: string;
  readonly language: string;
  // The icon and the hue are Tisty's own; the contract lists them as folderIcons and folderHues.
  readonly folder?: { readonly title: string; readonly icon?: string; readonly hue?: string };
  readonly starts: readonly PluginStart[];
}

// The rows of a folder of Tisty's own in the sidebar, under ui.trees. Tisty draws them as its own; the plugin says which go
// with `tree.show`, naming what is declared here, so every word that may appear there comes with the package. In a note,
// `{name}` stands for the name of an agent or a skill, said with the row. An action runs one of the plugin's commands,
// which asks for ui.commands too. They are drawn while yours is the plugin the person chose to show the folder.
export interface PluginTree {
  readonly id: string;
  readonly root: "agents";
  readonly sections?: readonly PluginChoice[];
  readonly states?: readonly PluginTreeState[];
  readonly notes?: readonly PluginChoice[];
  readonly actions?: readonly PluginTreeAction[];
}

// The dot of a document: green, hollow amber, amber, red or hollow gray.
export type PluginTone = "ok" | "warns" | "waits" | "failed" | "off";

export interface PluginTreeState extends PluginChoice {
  readonly tone: PluginTone;
}

export interface PluginTreeAction extends PluginChoice {
  readonly command: string;
}

// The reads a card may have made ahead, of the document it is of.
export type CardAheadMethod = "docs.get" | "links.getCard" | "agents.get";

// As `PluginAhead`, but its arguments are never said: Tisty gives the `id` of the document. Let go after 1 s.
export interface PluginCardAhead {
  readonly method: CardAheadMethod;
}

// A card over the text of each document in a folder Tisty itself knows, under ui.cards, for a plugin that reads that folder.
// Tisty always draws above it what the document is, whose, how it stands and all the person approves, and under the text its
// own buttons. The rest is the card of the one plugin the person chose to show the folder, under its name.
export interface PluginCard {
  readonly id: string;
  readonly title: string;
  readonly root: "agents";
  readonly entry: string;
  // Up to three, each method once.
  readonly ahead?: readonly PluginCardAhead[];
}

export interface PluginSettingWords {
  readonly title?: string;
  readonly hint?: string;
  readonly options?: Readonly<Record<string, string>>;
}

export interface PluginCaptureWords {
  readonly title?: string;
  readonly hint?: string;
  readonly to?: string;
}

export interface PluginCreateWords {
  readonly title?: string;
  readonly folder?: string;
  readonly starts?: Readonly<Record<string, string>>;
}

export interface PluginTreeWords {
  readonly sections?: Readonly<Record<string, string>>;
  readonly states?: Readonly<Record<string, string>>;
  readonly notes?: Readonly<Record<string, string>>;
  readonly actions?: Readonly<Record<string, string>>;
}

// What Tisty shows of a plugin in one language, from the package's `locales/<language>.json`.
export interface PluginLocale {
  readonly name?: string;
  readonly description?: string;
  // In place of the manifest's, under the same rules.
  readonly keywords?: readonly string[];
  readonly about?: string;
  // Why it asks for each permission, by its id. One asked for twice adds what narrows it, as in "events.hear event:tasks".
  readonly permissions?: Readonly<Record<string, string>>;
  readonly commands?: Readonly<Record<string, string>>;
  readonly views?: Readonly<Record<string, string>>;
  readonly bars?: Readonly<Record<string, string>>;
  // Why an option is disabled, by the id of the option.
  readonly reasons?: Readonly<Record<string, string>>;
  // Keyed by the block's language, which is how a block is named.
  readonly blocks?: Readonly<Record<string, string>>;
  readonly settings?: Readonly<Record<string, PluginSettingWords>>;
  readonly captures?: Readonly<Record<string, PluginCaptureWords>>;
  readonly create?: Readonly<Record<string, PluginCreateWords>>;
  readonly trees?: Readonly<Record<string, PluginTreeWords>>;
  readonly cards?: Readonly<Record<string, string>>;
  // Keyed by the kind of a type of document the manifest declares. Settings shows it over the kind, never instead of it.
  readonly documents?: Readonly<Record<string, string>>;
}

export interface PluginTheme {
  readonly light: Readonly<Partial<Record<ThemeToken, string>>>;
  readonly dark: Readonly<Partial<Record<ThemeToken, string>>>;
}

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

// The licences a plugin and each library it bundles may be under, as SPDX writes them.
export type PluginLicense =
  | `${"MIT" | "ISC" | "BSD-2-Clause" | "BSD-3-Clause"}${"" | " AND LicenseRef-ART-1.0"}`
  | "Apache-2.0"
  | "MPL-2.0"
  | `${"LGPL" | "GPL" | "AGPL"}-3.0${"" | "-only" | "-or-later"}`;

export type PluginPlatform = "windows" | "macos" | "linux";

export interface PluginPermission {
  readonly id: string;
  // `docs.locked`, `notices.show` and `agents.sessions` can only be asked for as optional.
  readonly required: boolean;
  // Why the plugin needs it, in up to 200 characters.
  readonly why: string;
  // The name of a list to suggest: the person picks the real one.
  readonly list?: string;
  // The name of a folder to suggest: the person picks the real one.
  readonly folder?: string;
  // A folder Tisty itself knows, in place of `folder` and with nothing to pick: "agents" is the AGENTS folder, on
  // every computer, and never another one someone gives that name.
  readonly root?: "agents";
  // With `network.fetch`, the hosts it asks for, as "api.example.com": no scheme, port or path.
  readonly hosts?: readonly string[];
  readonly event?: "tasks" | "docs" | "links" | "sync";
  // The one type of document it is for, needed there: one of its own, `id/name`, for `ui.sheets`; any other, `diary`
  // included, for `ui.sheets-others`; and any for `docs.private`.
  // `diary` with `docs.write` writes in the diary, and in nothing else.
  readonly kind?: string;
}

// A production library the package carries: each one in its lockfile, never a devDependency.
export interface BundledLibrary {
  readonly name: string;
  readonly version: string;
  readonly license: PluginLicense;
  // Changed by the plugin's own build. Only then may it be one Tisty lends this plugin, which is otherwise declared in `uses`.
  readonly modified?: boolean;
}

// A type of document of the plugin's own. The person decides over its `policy`, which rules nothing until they do.
export interface PluginDocument {
  // The id of the plugin, a slash and a name.
  readonly kind: string;
  // What Settings calls it.
  readonly title?: string;
  // The line that marks a document of this type: `kind`, with that same kind.
  readonly marker: { readonly field: "kind"; readonly value: string };
  // Whose hand makes the first one.
  readonly madeBy: "person" | "agents" | "plugin";
  readonly write: {
    // What an assistant may do in one: write as it likes, or nothing.
    readonly mode: "free" | "none";
    // Whether an assistant may change the words already there. "no" when nothing is written.
    readonly rewrite: "yes" | "no";
    readonly attach: boolean;
  };
  readonly policy?: {
    readonly agents?: "closed" | "ask" | "open";
    readonly share?: "never" | "yes";
    // Whether plugins see them. "own" is for the one that declares the type
    // and those given docs.private for it, and "hidden" for none, not even it.
    readonly plugins?: "hidden" | "own" | "visible";
    // What counts them; each once.
    readonly indices?: readonly ("brain" | "alike" | "review" | "forgotten")[];
    readonly notes?: boolean;
  };
}

// The `manifest.json` of a plugin. One that leaves out a field without a `?` is refused, and so is a field not here.
// The package it comes in is at most 2 MB zipped; a shared library is not in it, so it never counts.
export interface PluginManifest {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly description: string;
  // What it is filed under in Community: one or two of those `categories` lists in `sdk/rules.json`. Tisty passes over
  // one it does not know.
  readonly categories?: readonly string[];
  // The words it is found by: up to 8, of up to 30 characters each.
  readonly keywords?: readonly string[];
  // What it does, at length: up to 1000 characters of plain text, where "\n" breaks a line.
  readonly about?: string;
  readonly author: { readonly name: string; readonly url: string };
  readonly repository: string;
  readonly license: PluginLicense;
  // The first Tisty it runs on, as ">=1.61.0". It never says a last one: every later Tisty with the same major number runs it.
  readonly tisty: string;
  readonly api: string;
  readonly platforms: readonly PluginPlatform[];
  readonly permissions: readonly PluginPermission[];
  readonly contributes: {
    readonly commands?: readonly PluginCommand[];
    readonly views?: readonly PluginView[];
    readonly bars?: readonly PluginBarItem[];
    readonly blocks?: readonly PluginBlock[];
    readonly settings?: readonly PluginSetting[];
    readonly captures?: readonly PluginCapture[];
    readonly sheets?: readonly PluginSheet[];
    readonly create?: readonly PluginCreate[];
    readonly trees?: readonly PluginTree[];
    readonly cards?: readonly PluginCard[];
  };
  // Libraries Tisty lends, as "name@major": `mermaid@13`, and only to a plugin that draws the `mermaid` blocks. Any other
  // carries its own copy, in `bundles`. Its frames load each from `@uses/<name@major>/` beside its own files.
  readonly uses?: readonly string[];
  // What it carries beyond those, which asks for the `libraries.bundled` permission as required.
  readonly bundles?: readonly BundledLibrary[];
  // The files outside Tisty it may ask for: a base, `{home}`, `{wsl}` or one of `{env:CLAUDE_CONFIG_DIR}`, `{env:CODEX_HOME}`,
  // `{env:COPILOT_HOME}`, `{env:DSH_HOME}`, `{env:DSH_AGENTS_HOME}` and `{env:GEMINI_CLI_HOME}`, and then names with `/`.
  // `*` stands for one name and a last `**` for all below, as in `{home}/.claude/skills/**`: only after two names from
  // `{home}`, `{wsl}` or `{env:GEMINI_CLI_HOME}`, or one from the rest. None reaches a file that runs or holds a key.
  readonly linked?: readonly string[];
  // Tisty opens `index.html`, the page out of sight, for a command or an event it hears, and closes it a minute after its
  // last call. One that hears, or has `trees`, opens too with Tisty, and for another language, permission or setting.
  // What it holds only in memory is lost: a timer, a draft it did not save. It never closes with a call unanswered.
  // One with `views` and no commands or `trees` hears only in the view the person has open: to hear with none, say `awake`.
  // With `awake` it opens with Tisty and stays open, and with `share.provider` it always does.
  readonly awake?: boolean;
  readonly theme?: Partial<PluginTheme>;
  // The types of document it declares, which Tisty checks field by field.
  readonly documents?: readonly PluginDocument[];
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
/**
 * What comes with something that is not here: what Tisty lacks, or when a plugin can share again.
 */
export interface AbsentData {
  /** What Tisty lacks, when it is Tisty that refuses. */
  readonly lacks?: Lacks;
  /** The instant to try again, as 2026-12-21T18:08:00Z, when it is the plugin that refuses. */
  readonly untilAt?: string;
}

/** How what Tisty asked the person ended. */
export type Answer =
  /** The person said yes, and it was done. */
  | "done"
  /** The person said no, which is no error. */
  | "declined"
  /** The person said yes, and it could not be done. Tisty has already told them why. */
  | "failed";

/** How a question to the person ended. */
export interface Answered {
  /**
   * Done when they said yes and it was done, declined when they said no, and failed when they said
   * yes and it could not be done.
   */
  readonly answer: Answer;
}

/** Whether it can still be given. */
export type Ask =
  /** Tisty can still ask for it. A gesture, the person gives by pressing something. */
  | "now"
  /** It was said no to, and changes only in Tisty's settings or in the system's own. */
  | "settings"
  /** Nothing the person is asked would give it. */
  | "never";

/** What became of a task, by how it stood and how it stands. */
export type Became =
  /** A task the plugin may read is there now. */
  | "created"
  /** Something of it changed: read it again. */
  | "changed"
  /** It was closed as done. */
  | "closed"
  /** It is open again. */
  | "reopened"
  /** It was deleted, hidden or dropped, or left what the plugin may read; never which. */
  | "removed";

/** How a proposal of a block ended. */
export type BlockAnswer =
  /** The person said yes and it was written. */
  | "done"
  /** The person said no. */
  | "declined"
  /** The person said yes and it could not be written. Tisty told them why. */
  | "failed";

/** A block, as its document says it. */
export interface BlockSaid {
  /** The language its fence is written in. */
  readonly language: string;
  /** What the fence says. */
  readonly source: string;
  /**
   * Only in the block's own window: whether the plugin writes nothing here by itself, as in a page
   * of an agent's document. Then block.update is refused, and block.propose shows the change to the
   * person.
   */
  readonly asks?: boolean | null;
  /**
   * Only on a page of a document: whether the block has a window of its own that can be opened from
   * here.
   */
  readonly opens?: boolean | null;
}

/** Words that may be cut. */
export interface Body {
  /** Whether there was more than fits. */
  readonly cut: boolean;
  /** The words, up to 200,000 characters. */
  readonly text: string;
}

/** Whose yes is missing. */
export type By =
  /** The person did not give the plugin this permission. */
  | "person"
  /** The system does not let Tisty through. */
  | "system"
  /** This system has no such thing. */
  | "nowhere";

/** What a card points at. */
export type CardThing =
  /** One place of a document of Agents, by the path agents.get tells it in. */
  "agent-place";

/** How a round of sync ended. */
export type Carried =
  /** What another computer wrote arrived. */
  | "came"
  /** What this one wrote went out. */
  | "sent"
  /** Both. */
  | "both"
  /** There was nothing to carry. */
  | "same"
  /** A round was under way already, so this one did not set out. */
  | "busy"
  /** This computer syncs through nothing. */
  | "off"
  /**
   * Tisty does not sync right now: it is paused or offline, a choice or a limit waits, or the round
   * could not finish.
   */
  | "held";

/** Why what a call names does not admit it. */
export type Cause =
  /** Its text holds a password or a key Tisty knows. */
  | "secret"
  /** A link lies on the way to the file. */
  | "link"
  /** The file is not UTF-8 text. */
  | "not-text"
  /**
   * By what it is, or as it stands, it does not take it. Of a file outside Tisty that the plugin
   * may not read, nothing else is told.
   */
  | "change"
  /**
   * The person has saved no secret there, or saved it for another host. Tell them, and offer to
   * open the plugin's settings.
   */
  | "unset";

/** What comes with a call Tisty finds unfit. */
export interface CauseData {
  /** Which of them it is. */
  readonly cause: Cause;
}

/** What comes with a write on a document that says something else by now. */
export interface ChangedData {
  /** Names what the document says now. */
  readonly print: string;
}

/** How a command that opened a menu ended. */
export interface CommandDone {
  /**
   * Whether the keys go back to the button that opened the menu. Tisty reads it only in the window
   * of a block, for a button of its bar that opens one.
   */
  readonly back?: boolean | null;
}

/** Whether a name was let go. */
export interface Deleted {
  /** False when there was nothing under that name. */
  readonly deleted: boolean;
}

/** A block as a drawing, for where no page runs. */
export interface Drawing {
  /**
   * One SVG that says its size in a viewBox or in pixels, with nothing it needs from outside. The
   * root's own style is dropped.
   */
  readonly svg: string;
  /**
   * The room its block leaves above it in the document, in pixels, so the picture stands where the
   * block draws it. Paper and the web leave none.
   */
  readonly above?: number | null;
  /**
   * How wide it is in the letters of the page around it, as CSS counts an em, so its words match
   * the page's on paper and on the web. One that says it may run over several sheets.
   */
  readonly letters?: number | null;
  /**
   * Whether it is read at once, as a chart is: a web page then fits it to a narrower room, and
   * scrolls across any other.
   */
  readonly whole?: boolean | null;
}

/** What a plugin may hear of. */
export type EventKind =
  /** Tasks, their steps, notes and records, and the lists. */
  | "tasks"
  /** Documents and folders. */
  | "docs"
  /** What links what. */
  | "links"
  /**
   * A round of the sync brought something, or the person let AI assistants in Tisty or shut them
   * out, as doorOpen tells in agents.check.
   */
  | "sync";

/** What a server answered. */
export interface Fetched {
  /** What it said, as text. */
  readonly body: Body;
  /** Of its headers, only content-type, etag, last-modified, link, location and retry-after. */
  readonly headers: Readonly<Record<string, string>>;
  /**
   * The status it gave. One that says something went wrong there is an answer too, not an error.
   */
  readonly status: number;
}

/** What a plugin tells when a limit keeps it from sharing. */
export interface FullData {
  /** Which limit it is. */
  readonly kind: FullKind;
  /** The instant to try again, as 2026-12-21T18:08:00Z. */
  readonly untilAt?: string;
}

/** Which limit was reached. */
export type FullKind =
  /** What the person may share in a while. */
  | "quota"
  /** What the service holds. */
  | "full";

/** The colors a folder or a list can wear, each as CSS writes it. */
export interface Hues {
  readonly amber: string;
  readonly blue: string;
  readonly brown: string;
  /** The one Agents keep for their own. */
  readonly coral: string;
  readonly gray: string;
  readonly green: string;
  readonly indigo: string;
  readonly orange: string;
  readonly pink: string;
  readonly purple: string;
  readonly red: string;
  readonly teal: string;
}

/** What comes with an invalid call. */
export interface InvalidData {
  /** The argument that is missing, unknown, or not what the method takes. */
  readonly field: string;
}

/** What changes of one of the plugin's own entries. What is left out stays as it was. */
export interface ItemChange {
  /** Its id in the manifest. */
  readonly id: string;
  /**
   * view for its entry in the sidebar, bar for its option in a menu or its button in a block's
   * window.
   */
  readonly kind: ItemKind;
  /**
   * Whether the option is marked as on. Only for a bar. Words with no command show only while they
   * are.
   */
  readonly active?: boolean;
  /** The number beside it, up to 9,999. 0 or null shows none. */
  readonly count?: number | null;
  /**
   * Whether the option stays in its place and only says the reason the manifest gives. Only for a
   * bar that declares a reason.
   */
  readonly disabled?: boolean;
  /** Whether it is out of sight. The person can hide it too, and theirs wins. */
  readonly hidden?: boolean;
}

/** Where the plugin declares it: contributes.views or contributes.bars. */
export type ItemKind = "view" | "bar";

/** Whether a call would go through. */
export interface Lacking {
  /** What the call would lack now, or null when nothing. */
  readonly lacks: Lacks | null;
}

/** What a refused call lacks. Tisty asks for it, never the plugin. */
export interface Lacks {
  /** Whether it can still be given. */
  readonly ask: Ask;
  /** Whose yes is missing. */
  readonly by: By;
  /**
   * The permission as the manifest names it or one of four others: hosts, a site the person did not
   * approve for the plugin; gesture, a click or a key of the person or a command they ran, right
   * before the call; folders, the files outside Tisty the system keeps to the person; and
   * notifications, the notices of Tisty, turned off by the system or by the person.
   */
  readonly permission: string;
}

/** What comes with a call refused for something it lacks. */
export interface LacksData {
  /** What it lacks. */
  readonly lacks: Lacks;
}

/** What a plugin tells when it cannot share for now. */
export interface LaterData {
  /** The instant to try again, as 2026-12-21T18:08:00Z. */
  readonly untilAt?: string;
}

/** How one file of a question ended. */
export type LinkedAnswer =
  /** It was done, or a file the plugin wrote already says so. */
  | "done"
  /** The person said no, or left this one out. */
  | "declined"
  /** The person said yes, but the file or its document had moved while they looked. */
  | "changed"
  /** It could not be written, or not even be asked for. */
  | "failed"
  /**
   * It was not asked for: the document may not go there or holds a password or a key Tisty knows,
   * the plugin never wrote the file it would take away or settle, or something is wrong with the
   * file there, without saying what. Among others, also a file past the limit
   * eachFileTogetherBytes, 256 KB, which may still be asked for alone.
   */
  | "unfit"
  /**
   * It was not asked for: its document or copy is too large, or does not fit in the limit
   * togetherBytes, 4 MB, with those before it. The ones that fit are still asked for, and one left
   * out for that may be asked for alone.
   */
  | "too-big"
  /**
   * It was not asked for: the document or the copy is not there, or is out of the plugin's reach.
   */
  | "missing"
  /** It was not asked for: the system does not let Tisty through. */
  | "barred"
  /** It was not asked for: the plugin lacks the permission for what it would do there. */
  | "denied";

/** The names of files the plugin may use from now on. */
export interface LinkedApproved {
  /**
   * Failed when they said yes and Tisty could not keep it. Declined when the person said no to the
   * question, now or before, and also with nobody asked, when none is approved and none is left to
   * ask for: this computer may have no such place.
   */
  readonly answer: Answer;
  /** The approved ones, each as the manifest gives it. */
  readonly approved: readonly string[];
}

/** A copy Tisty kept of a file before it wrote over it. */
export interface LinkedBackup {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** Its number, to put it back with linked.resolve. */
  readonly copy: number;
  /** Whether it is kept for good. */
  readonly pinned: boolean;
  /** When it was kept, or null when that is not known. */
  readonly savedAt: string | null;
}

/** How the files of a question ended. */
export interface LinkedChanged {
  /** How they ended, taken together. */
  readonly answer: LinkedOutcome;
  /** Each file, in the order the call gave them. */
  readonly items: readonly LinkedEnded[];
}

/** What to do with a file outside Tisty. */
export type LinkedDo =
  /** Writes the words of a document there. */
  | "write"
  /** Takes away a file the plugin wrote. */
  | "delete";

/** How one file ended. */
export interface LinkedEnded {
  /** How it ended. */
  readonly answer: LinkedAnswer;
  /** The file, as the call named it. */
  readonly path: string;
}

/** A file outside Tisty the person approved on this computer. */
export interface LinkedFile {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** The file, from the base its name starts at. Never where it is on the disk. */
  readonly path: string;
}

/** Which side of a file that moved outside is kept. */
export type LinkedKeep =
  /** What the file says now goes into its document, which docs.write must reach. */
  | "file"
  /** One of the copies kept of it goes back over the file. */
  | "copy"
  /** The file is left as it is, and Tisty forgets the plugin wrote it. There is nothing to ask. */
  | "neither";

/** The files outside Tisty the plugin may read. */
export interface LinkedList {
  /** The files, by name. */
  readonly items: readonly LinkedFile[];
  /** Whether there are more than the ones it goes through. */
  readonly more: boolean;
  /**
   * The approved names the system keeps from Tisty, whole or in part: what they hold is missing
   * from items. It comes only when there is one.
   */
  readonly barred?: readonly string[];
}

/** One file to settle. */
export interface LinkedMove {
  /** Which side is kept. */
  readonly keep: LinkedKeep;
  /** The file, under a name the person approved. */
  readonly path: string;
  /**
   * The number of the copy, as linked.check tells it. Only to put one back, and then it is needed.
   */
  readonly copy?: number;
}

/** How the files of a question ended, taken together. */
export type LinkedOutcome =
  /** At least one of them was done. */
  | "done"
  /** None was done, and the person said no to at least one. */
  | "declined"
  /** None was done, and the person said no to none: each item tells why. */
  | "failed";

/** Where a file stands against what Tisty last wrote there for the plugin. */
export type LinkedState =
  /** The plugin never wrote it, whether or not there is one on the disk. */
  | {
      readonly kind: "unwritten";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** It says what its document says. */
  | {
      readonly kind: "synced";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Its document changed, and the file has not been written since. */
  | {
      readonly kind: "pending";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file and its document both changed. */
  | {
      readonly kind: "both";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file changed outside Tisty. */
  | {
      /** Whether the file is gone. */
      readonly gone: boolean;
      readonly kind: "outside";
      /** Whether there is a file whose words can be taken into the document. */
      readonly mine: boolean;
      readonly why?: never;
    }
  /** It is a link now, or lies behind one, and Tisty follows none. */
  | {
      readonly kind: "linked";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Tisty cannot read it. */
  | {
      readonly kind: "unreadable";
      /** Why not. */
      readonly why: LinkedWhy;
      readonly gone?: never;
      readonly mine?: never;
    };

/** How a file the plugin wrote stands. */
export interface LinkedStatus {
  /** The copies kept of it. */
  readonly copies: readonly LinkedBackup[];
  /** The id of the document it was written from, or null when the plugin never wrote it. */
  readonly doc: string | null;
  /** The file, as linked.list names it. */
  readonly path: string;
  /** Where it stands. */
  readonly state: LinkedState;
}

/** What a file outside Tisty says. */
export interface LinkedText {
  /** Its text. It always comes whole. */
  readonly body: Body;
  /** The file, as linked.list names it. */
  readonly path: string;
}

/** Why a file the plugin wrote cannot be read. */
export type LinkedWhy =
  /** The system does not let Tisty through. */
  | "barred"
  /** It is larger than Tisty takes. */
  | "too-big"
  /** It could not be read. */
  | "unreadable";

/** One file to write or to take away. */
export interface LinkedWrite {
  /** What to do with it. */
  readonly do: LinkedDo;
  /** The file, under a name the person approved. */
  readonly path: string;
  /** The id of the document whose words go there. Only to write, and then it is needed. */
  readonly doc?: string;
}

/** One page of a list that can be read to its end. */
export interface ListOfKey {
  /** What this page holds. */
  readonly items: readonly string[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfLinkedStatus {
  /** What this page holds. */
  readonly items: readonly LinkedStatus[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfWslDistro {
  /** What this page holds. */
  readonly items: readonly WslDistro[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** What a notice opens when it is pressed. */
export type NoticeKind =
  /** A task. It needs ui.open. */
  | "task"
  /** A document. It needs ui.open. */
  | "doc"
  /** One of the plugin's own views. It needs ui.views. */
  | "view";

/** Where a notice takes the person. */
export interface NoticeOpens {
  /** Its id, or that of the view in the manifest. */
  readonly id: string;
  /** What it opens. */
  readonly kind: NoticeKind;
}

/** What Tisty opens. */
export type OpenKind =
  /** A task. */
  | "task"
  /** A document. */
  | "doc"
  /** What carries a tag. */
  | "tag"
  /** A file, in the program that opens it on this computer. */
  | "file"
  /**
   * The plugin's own window where the person sets it up, and never another plugin's. It opens once
   * for a click or a key in the frame that asks, within a second, or once for a command they ran
   * while it runs; otherwise nothing opens.
   */
  | "settings";

/** Which page of the plugin this is. */
export type PageKind =
  /** The one that runs out of sight and hears the commands. */
  | "main"
  /** A view of the sidebar. */
  | "view"
  /** A block inside a document. */
  | "block"
  /** The window of its own of a block. */
  | "block-window"
  /** A block drawn as an image, out of sight. */
  | "block-picture"
  /** A document of a type the plugin shows whole. */
  | "sheet"
  /** A card over a document of the AGENTS folder, and over no other. */
  | "card";

/** How a script ended. */
export interface ProcessEnded {
  /**
   * Done when they said yes and it ran, however it ended; declined when they said no, which is no
   * error.
   */
  readonly answer: Answer;
  /**
   * The code it ended with, or null when it was cut, by its time or by the person, or did not run.
   */
  readonly code: number | null;
  /**
   * What it wrote to its error output, up to 64 KB, or null when it did not run. Its standard
   * output is not kept.
   */
  readonly error: Body | null;
  /** Whether it was cut for running too long. */
  readonly timedOut: boolean;
  /** How long it ran, in milliseconds, or null when it did not. */
  readonly tookMs: number | null;
}

/** Why a call was refused. None of them counts against the plugin. */
export type Refusal =
  /** The message is not JSON. Tisty lets the page go. */
  | "unreadable"
  /** The message is JSON, but no call: it has no method, or no id that serves. */
  | "malformed"
  /** Tisty has no such method, or this page may not call it. */
  | "unknown"
  /** The arguments are not what the method takes. */
  | "invalid"
  /** Tisty could not do it. */
  | "failed"
  /** A permission is missing, or a click of the person is: data.lacks tells which. */
  | "denied"
  /** Too many calls of the plugin are running, or it asks again too soon. */
  | "busy"
  /** The call took longer than its limit. */
  | "timeout"
  /**
   * The call was let go before its answer came: its page, its plugin or a permission it ran on is
   * gone.
   */
  | "stopped"
  /** The person turned assistants off in Settings, Agents, so no plugin writes tasks either. */
  | "agents-off"
  /** What the plugin may keep, or do in a day, is at its limit. */
  | "full"
  /** The person has not approved that file outside Tisty. */
  | "unapproved"
  /**
   * What it names is not there, or is out of the reach of the plugin, which Tisty never tells
   * apart.
   */
  | "missing"
  /** It is larger than Tisty takes, or the whole message is. */
  | "too-big"
  /** What it names is in reach and does not admit it: data.cause tells why. */
  | "unfit"
  /** It changed meanwhile, so nothing was written over it. */
  | "changed"
  /** It is locked, put away or closed. */
  | "locked"
  /** Another computer may hold something newer, or the text has not come down from it yet. */
  | "behind"
  /** The system does not let Tisty through. */
  | "barred"
  /** This system has no such thing. */
  | "absent"
  /** What it names is not running, and Tisty does not start it only to read it. */
  | "not-running";

/** What came of a round of sync. */
export interface RoundRun {
  /** How it ended, never what moved. */
  readonly carried: Carried;
}

/** What comes with every refusal. */
export interface SaidData {
  /**
   * Tisty's own words for it, in the person's language, to be shown as they are. Decide on the
   * message, never on these: they change with the language and from one version to another.
   */
  readonly said: string;
}

/** The kinds of file a plugin may save: none that a system runs. */
export type SaveKind = "png" | "jpg" | "svg" | "csv" | "txt" | "md";

/** A header that servers read a key from. In any other, one could tell it back. */
export type SecretHeader =
  | "authorization"
  | "api-key"
  | "dd-api-key"
  | "ocp-apim-subscription-key"
  | "private-token"
  | "x-access-token"
  | "x-api-key"
  | "x-auth-token"
  | "x-figma-token"
  | "x-goog-api-key"
  | "x-rapidapi-key"
  | "x-redmine-api-key"
  | "x-shopify-access-token"
  | "x-subscription-token"
  | "x-vault-token"
  | "xi-api-key";

/**
 * How Tisty sends a secret the person saved, in a header of its own. The plugin names it and never
 * sees it.
 */
export type SecretSent =
  /** In authorization, after the word Bearer. */
  | {
      readonly as: "bearer";
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      readonly user?: never;
      readonly name?: never;
    }
  /** In authorization, as the password of a user, after the word Basic. */
  | {
      readonly as: "basic";
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      /** Whose password it is, with no colon in it. */
      readonly user: string;
      readonly name?: never;
    }
  /** As the whole of a header. */
  | {
      readonly as: "header";
      readonly name: SecretHeader;
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      readonly user?: never;
    };

/** What the plugin shared. */
export interface ShareMade {
  /**
   * An https address with no port and no user, on a host approved for network.fetch. Tisty refuses
   * any other.
   */
  readonly link: string;
  /** The plugin's own name for the share, which Tisty gives back in the other calls. */
  readonly share: string;
}

/** Where a share is now. */
export interface ShareRenewed {
  /** An address held to the same as the one of share.create. */
  readonly link: string;
}

/** How a share stands. */
export interface ShareStanding {
  /** Whether its link still opens the document. */
  readonly live: boolean;
}

/** Whether a notice went out. */
export interface Shown {
  /** False when the person is in focus mode: say it in the plugin's own page. */
  readonly shown: boolean;
}

/** What the plugin kept under a name. */
export interface Stored {
  /** What was kept, or null when there is nothing. */
  readonly value: unknown;
}

/** How this computer syncs. */
export type SyncMode =
  /** Through nothing. */
  | "off"
  /** Through a folder the person chose. */
  | "folder"
  /** Through the cloud. */
  | "cloud";

/** How this computer syncs, and when it last did. */
export interface SyncState {
  /** When it last did, or null when it never has or does not sync. */
  readonly lastAt: string | null;
  /** How it syncs. */
  readonly mode: SyncMode;
}

/** One task that changed. */
export interface TaskChange {
  /** What became of it. */
  readonly change: Became;
  /** The id of the task. */
  readonly id: string;
}

/** The colors Tisty wears now, each as CSS writes it. */
export interface Theme {
  /** What can be pressed, and what is chosen. */
  readonly accent: string;
  /** Behind what is chosen. */
  readonly "accent-soft": string;
  /** Behind what is pressed. */
  readonly active: string;
  /** Behind everything. */
  readonly bg: string;
  /** Behind the sheet of a document. */
  readonly desk: string;
  /** Words that are barely there. */
  readonly faint: string;
  /** The thinnest line. */
  readonly hair: string;
  /** Behind what the pointer is over. */
  readonly hover: string;
  /** The words. */
  readonly ink: string;
  /** A line between two things. */
  readonly line: string;
  /** A panel that floats over the page. */
  readonly panel: string;
  /** The bar at the side. */
  readonly rail: string;
  /** The sheet of a document. */
  readonly sheet: string;
  /** Words that matter less. */
  readonly soft: string;
}

/**
 * What Tisty draws by itself in Agents: skill-readers, whether an agent may read another's skills;
 * skills-short, the skills some agents do not reach; skills-unused, the line that narrows its
 * section to the skills nobody used; and tisty-own, the section of Tisty's own skills and hooks.
 */
export type TistyRow = "skill-readers" | "skills-short" | "skills-unused" | "tisty-own";

/** The + of a section, which runs one of the plugin's commands. */
export interface TreeAdd {
  /** The id of an action of the tree in the manifest. */
  readonly action: string;
  /** What the menu of the + offers, each value once. With one, the + takes it with no menu. */
  readonly choices?: readonly TreeChoice[];
}

/** One of the options the + of a section offers. */
export interface TreeChoice {
  /** What the person reads. */
  readonly name: string;
  /** What the command gets as choice. */
  readonly value: string;
}

/** The few words at the right of a document. */
export interface TreeNote {
  /** The id of a note of the tree in the manifest. */
  readonly id: string;
  /** What goes where the note says {name}: there when it says it, and only then. */
  readonly name?: string;
}

/**
 * A row of the sidebar, drawn by Tisty: a section, a folder, a group of documents under a name, a
 * document, or one Tisty draws by itself.
 */
export type TreeRow =
  | {
      /** The id of a section of the tree in the manifest, once in each place. */
      readonly id: string;
      readonly kind: "section";
      /** What it holds. */
      readonly rows: readonly TreeRow[];
      /** The + beside it. */
      readonly add?: TreeAdd;
      readonly name?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      /** The id of a folder under the root, once in the whole tree. */
      readonly id: string;
      readonly kind: "folder";
      /** What it holds. Whatever else is in it goes after, drawn as Tisty would. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly name?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      readonly kind: "group";
      /**
       * The name of an agent or a skill, on one line. Over the files of one skill it folds, as a
       * skill does.
       */
      readonly name: string;
      /** What goes under it. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly id?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      /**
       * The id of a document under the root, once in the whole tree. Its name, its menu and what
       * opens it are Tisty's.
       */
      readonly id: string;
      readonly kind: "doc";
      /** The few words at its right. */
      readonly note?: TreeNote;
      /**
       * The id of a state of the tree in the manifest. Once the document changes, Tisty shows it as
       * not confirmed until the tree is said again.
       */
      readonly state?: string;
      readonly add?: never;
      readonly rows?: never;
      readonly name?: never;
      readonly row?: never;
    }
  | {
      readonly kind: "tisty";
      /** Which one, once in each place. */
      readonly row: TistyRow;
      readonly add?: never;
      readonly id?: never;
      readonly rows?: never;
      readonly name?: never;
      readonly note?: never;
      readonly state?: never;
    };

/** What a plugin says with words it did not keep. */
export interface UnfitData {
  /**
   * Why, on one line of up to 200 characters. Only a plugin sends it, in answer to capture.keep.
   */
  readonly reason: string;
}

/** What a request does. */
export type Verb = "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE";

/** A Linux the person has on Windows. */
export interface WslDistro {
  /** Its id, which stays when it is renamed. */
  readonly id: string;
  /** What it is called. */
  readonly name: string;
  /** Whether it is running now. Asking never starts it. */
  readonly running: boolean;
}
