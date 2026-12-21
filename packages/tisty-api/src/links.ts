// The links a plugin may see: only the tasks and documents its approved reads reach, and what ties them.
export type NeuronKind = "doc" | "page" | "task" | "tag" | "file";

export interface Neuron {
  readonly id: string;
  readonly kind: NeuronKind;
  readonly title: string;
  readonly group?: string;
  readonly state?: string;
  readonly when?: string;
}

export interface LeftOut {
  readonly nodes: number;
  readonly edges: number;
}

// Both ends, the score in thousandths and the words both share.
export type Guess = readonly [number, number, number, string];

// A folder or a list some node stands in, named as the window names it, with the hue it wears.
export interface LinkGroup {
  readonly id: string;
  readonly name: string;
  readonly color?: string | null;
  readonly agents?: boolean;
}

// Each line's kind is its place in ["cite", "mention", "structure", "tag", "uses"].
export interface Network {
  readonly nodes: readonly Neuron[];
  readonly edges: readonly (readonly [number, number, number])[];
  readonly near?: number;
  readonly left_out?: LeftOut;
  readonly alike?: readonly Guess[];
  readonly groups?: readonly LinkGroup[];
}

export interface Near {
  readonly id: string;
  readonly kind: string;
  readonly title: string;
  readonly state?: string;
}

export interface UsedFile {
  readonly file: string;
  readonly shows?: string;
}

export interface Guessed extends Near {
  readonly score: number;
  readonly shared?: readonly string[];
  readonly method: string;
}

export interface Section {
  readonly title: string;
  readonly level: number;
  readonly lines: readonly [number, number];
  readonly bytes: readonly [number, number];
}

export interface Decision {
  readonly line: number;
  readonly said: string;
  readonly replaced?: boolean;
}

// A task's or document's card, naming only neighbours the plugin also reaches.
export interface LinkCard {
  readonly id: string;
  readonly kind: string;
  readonly title: string;
  readonly folder?: string;
  readonly list?: string;
  readonly state: string;
  readonly standing?: string;
  readonly lang?: string;
  readonly bytes?: number;
  readonly lines?: number;
  readonly words?: number;
  readonly made?: string;
  readonly wrote?: string;
  readonly priority?: string;
  readonly date?: string;
  readonly deadline?: string;
  readonly steps?: readonly [number, number];
  readonly steps_said?: number;
  readonly source?: string;
  readonly links?: readonly string[];
  readonly book?: Near;
  readonly pages?: readonly Near[];
  readonly languages?: readonly { readonly lang: string; readonly doc: string }[];
  readonly part_of?: Near;
  readonly parts?: readonly Near[];
  readonly origin?: Near;
  readonly born?: readonly Near[];
  readonly ideas_from?: Near;
  readonly ideas?: readonly Near[];
  readonly tags?: readonly string[];
  readonly files?: readonly UsedFile[];
  readonly cites?: readonly Near[];
  readonly mentions?: readonly Near[];
  readonly cited_by?: readonly Near[];
  readonly mentioned_by?: readonly Near[];
  readonly guessed?: readonly Guessed[];
  readonly decisions?: readonly Decision[];
  readonly decisions_more?: number;
  readonly sections?: readonly Section[];
  // Its tisty:// link, for a task or a document.
  readonly address?: string;
}

// A file the network shows: its size and, when it lies on this computer, when it last changed.
export interface FileFacts {
  readonly bytes: number;
  readonly changed?: string;
}

export interface LinkMethods {
  "links.network": { args: { near?: string }; value: Network | null };
  "links.card": { args: { id: string }; value: LinkCard | null };
  "files.facts": { args: { id: string }; value: FileFacts };
  // A picture made anew as a data: address no wider than a card, or null for what is no picture or lies elsewhere.
  "files.thumb": { args: { id: string }; value: string | null };
}
