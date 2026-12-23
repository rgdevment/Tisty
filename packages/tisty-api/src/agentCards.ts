// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
import type { Answer, Body } from "./shapes";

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

/** An assistant found on this computer. */
export interface AgentAssistant {
  /** Its id. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
  /** Whether Tisty writes its files. */
  readonly on: boolean;
}

/** A copy Tisty kept of a file before it wrote over it. */
export interface AgentBackup {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** Its number, as agents.getCopy and agents.keep take it. */
  readonly n: number;
  /** Whether it is kept for good. */
  readonly pinned: boolean;
}

/**
 * An assistant that worked on a task. Two sessions of one client on one computer are told as one.
 */
export interface AgentClient {
  /** Its name, or null when it said none. */
  readonly client: string | null;
  /** When it first wrote there. */
  readonly firstAt: string;
  /** When it last did. */
  readonly lastAt: string;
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
  /** Whom it is for: global for all of them, or the id of an assistant. */
  readonly level: string;
  /** The names of the assistants on this computer that do not get it. */
  readonly missed: readonly string[];
  /** The name its file has. */
  readonly name: string;
  /** The name of whom it is for, or null when it is for all. */
  readonly named: string | null;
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

/** The properties a file of an assistant opens with. */
export interface AgentFront {
  /** What it is for, or null. */
  readonly about: string | null;
  /** The rest, each with its name and what it says. */
  readonly fields: readonly (readonly [string, string])[];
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
  /** Done when the person said yes and it was made. */
  readonly answer: Answer;
  /**
   * The id of the document it went into. Null when they said no, or when docs.read does not reach
   * it.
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
      readonly is: "everyone";
      readonly name?: never;
    }
  /** This computer. */
  | {
      readonly is: "mine";
      readonly name?: never;
    }
  /** Another computer. */
  | {
      readonly is: "other";
      /** Its name. */
      readonly name: string;
    };

/** A file a document is written to on this computer. */
export interface AgentPlace {
  /** The id of the assistant. */
  readonly assistant: string;
  /** The file, from ~. */
  readonly at: string;
  /** How many bytes it holds, or null when there is none. */
  readonly bytes: number | null;
  /** When the file last changed, or null when that is not known. */
  readonly changedAt: string | null;
  /** Whether it waits for the person to choose which document writes it. */
  readonly clash: boolean;
  /** The folder it is in, as it is shown. */
  readonly folder: string;
  /** The titles of the documents that hold it back. */
  readonly heldBy: readonly string[];
  /** The copies kept of it. */
  readonly kept: readonly AgentBackup[];
  /** Its name. */
  readonly named: string;
  /** The names of the assistants that read it. */
  readonly readers: readonly string[];
  /** How it stands. */
  readonly said: AgentSaid;
  /** How many documents make up the file. */
  readonly shared: number;
  /** What the assistant had there of its own, or null. */
  readonly theirs: AgentTheirs | null;
}

/** A change of an assistant that waits for the person. What it says only Tisty shows. */
export interface AgentProposal {
  /** On a hook, what it would change. Null on any other document. */
  readonly against: AgentAgainst | null;
  /** When it was made. */
  readonly at: string;
  /** What names its words. */
  readonly print: string;
  /** On a hook whose trigger it changes, when it ran and when it would run. Null otherwise. */
  readonly retimed: readonly [string, string] | null;
  /** Whether the document changed since. */
  readonly stale: boolean;
  /** Why it can no longer be approved, or null. */
  readonly unfit: AgentUnfit | null;
  /** The assistant by its name, or a plugin by its id. Null when it said none. */
  readonly via: string | null;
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
  /** Whom it is for: global for all of them, or the id of an assistant. */
  readonly level: string;
  /** The name its file has. */
  readonly name: string;
  /** The skill it is a file of, or null when it is not one. */
  readonly skill: string | null;
}

/** How a file stands against the document it is written from. */
export type AgentSaid =
  /** The file says what its document says. */
  | {
      readonly state: "synced";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Its document changed, and the file has not been written since. */
  | {
      readonly state: "pending";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The line the assistant reads the shared rules through is missing. */
  | {
      readonly state: "unled";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /**
   * A document in this file changed or left without the approval of the person, so the file stays
   * as it was.
   */
  | {
      readonly state: "held";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /**
   * An earlier Tisty wrote the file without noting which documents it came from, so it stays as it
   * is until the person chooses.
   */
  | {
      readonly state: "unproven";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file changed outside Tisty. */
  | {
      /** Whether the file is gone. */
      readonly gone: boolean;
      /** Whether its words can be taken into the document. */
      readonly mine: boolean;
      readonly state: "outside";
      readonly why?: never;
    }
  /** The file and its document both changed. */
  | {
      readonly state: "both";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The person turned the assistant off here. */
  | {
      readonly state: "off";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The person has not said yes to Agents on this computer. */
  | {
      readonly state: "no-consent";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The document says nothing yet, so there is no file. */
  | {
      readonly state: "empty";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** It lies behind a link, and Tisty follows none. */
  | {
      readonly state: "linked";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The document cannot be written as a file. */
  | {
      readonly state: "broken";
      /** The reason, in one word of Tisty. */
      readonly why: string;
      readonly gone?: never;
      readonly mine?: never;
    }
  /** The document opens with properties the file of this assistant cannot carry. */
  | {
      readonly state: "fronted";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Tisty cannot read the file. */
  | {
      readonly state: "unreadable";
      /** The reason, in one word of Tisty. */
      readonly why: string;
      readonly gone?: never;
      readonly mine?: never;
    };

/** The assistants that worked on a task. Nothing names a session. */
export interface AgentSessions {
  /** The assistants. */
  readonly items: readonly AgentClient[];
  /** The last session that led it, or null when none is known. */
  readonly lead: AgentLead | null;
  /** Always null: they come all at once. */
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
  /** The file or the folder, from ~. */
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
  | "codex";

/** Whom a skill is for. */
export type AgentWhom2 =
  /** Every assistant. */
  | "global"
  /** Claude Code alone. */
  | "claude"
  /** The ones that read the folder skills are shared in. */
  | "codex";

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
  /** Done when something came in, however the dialog was closed. */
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
  /** Whether Agents is on for the assistants as a whole. */
  readonly allOn: boolean;
  /** The assistants found. */
  readonly assistants: readonly AgentAssistant[];
  /** Whether the person said yes to Agents on this computer. */
  readonly consented: boolean;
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
   * The files of the assistants that could be brought, from ~, the person's own folder. Null until
   * they say yes to Agents on this computer.
   */
  readonly files: readonly string[] | null;
  /** The folders whose memories have not been brought. */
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
  /** The file, from ~. */
  readonly at: string;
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
  | "put-back"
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
      /** The command it runs, from ~. Null when Tisty knows a secret in it. */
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
      /** Its name. Empty when it cannot be brought. */
      readonly name: string;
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
  /** Its name. */
  readonly hook: string;
  /** When the last one was. */
  readonly lastAt: string;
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

/** How a hook stands in the file of one assistant. */
export interface HookPlace {
  /** The id of the assistant. */
  readonly agent: string;
  /** The file, from ~. */
  readonly at: string;
  /** Its name. */
  readonly name: string;
  /** The command Tisty looked for when the assistant is not installed, or null otherwise. */
  readonly sought: string | null;
  /** How it stands. */
  readonly stands: HookStands;
  /** Whether the assistant runs it only once the person approves it there too. */
  readonly trustedByHand: boolean;
}

/** Where a hook comes from. */
export type HookSource =
  /** It is made anew. */
  | "new"
  /** It is brought from a file of an assistant. */
  | "found";

/** How a hook stands in the file of one assistant. */
export type HookStands =
  /** It is registered in it. */
  | "there"
  /** It is not in it. */
  | "missing"
  /** It runs another Tisty. */
  | "astray"
  /** The person wrote it their own way, and Tisty leaves it as it is. */
  | "apart"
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
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfHookListed {
  /** What this page holds. */
  readonly items: readonly HookListed[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfSkillFolder {
  /** What this page holds. */
  readonly items: readonly SkillFolder[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** What the person could do about it. */
export type MeterAdvice = "verify" | "narrow" | "faster" | "deadline" | "reason" | "leave";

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
  | "all"
  | "some"
  | "published"
  | "on"
  | "spread"
  | "never"
  | "early"
  | "unseen"
  | "said"
  | "few"
  | "narrow"
  | "silent"
  | "unasked"
  | "deaf"
  | "mute"
  | "speaks"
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
  /** The folder, from ~. */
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
  /** About how many more when it is used. */
  readonly onUseTokens: number;
  /** Its name. */
  readonly skill: string;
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
  /** Its folder of skills, from ~. */
  readonly folder: string;
  /** Its id. */
  readonly id: string;
  /** Its name. */
  readonly named: string;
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
