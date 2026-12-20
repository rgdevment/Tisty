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

export interface ReadMethods {
  "tasks.list": { args: { list?: string }; value: TaskCard[] };
  "tasks.get": { args: { id: string }; value: TaskRead };
  "docs.list": { args: { folder?: string }; value: DocCard[] };
  "docs.read": { args: { id: string }; value: DocRead };
}

export interface BlockSource {
  readonly language: string;
  readonly source: string;
}

// What a block's page may ask for its own fence; `block.open` is there only when the block declares a window.
export interface BlockMethods {
  "block.read": { args: null; value: BlockSource };
  "block.size": { args: { height: number }; value: null };
  "block.open": { args: null; value: null };
}

// What the window of a block may ask: to write the fence on its own needs blocks.write; a proposal only says
// it was heard, and the person's decision comes later as a `block.decided` call. One change at a time, "busy" past it.
export interface BlockWindowMethods {
  "block.read": { args: null; value: BlockSource };
  "block.write": { args: { source: string }; value: null };
  "block.propose": { args: { source: string }; value: null };
}

// Tisty calls the block's window with it: `source` is what the fence says from then on.
export interface BlockDecided {
  readonly accepted: boolean;
  readonly source: string;
}

// Tisty calls the block's picture page with it, in Tisty's light colours; `width` is the room on the page, in pixels.
export interface BlockPictureAsked extends BlockSource {
  readonly width: number;
}

// What that page answers: one SVG that says its size in a viewBox or in pixels, with nothing it needs from outside.
// Told late, or said another way, the block leaves as its code. The root's own `style` is dropped.
export interface BlockPicture {
  readonly svg: string;
}

// The plugin's own keys and values, kept by Tisty under store.own: a key is up to 128 characters,
// a value any JSON up to 64 KB, and the store up to 1 MB and 1000 keys; past that a set is refused as "full".
export interface StoreMethods {
  "store.get": { args: { key: string }; value: unknown };
  "store.set": { args: { key: string; value: unknown }; value: null };
  "store.delete": { args: { key: string }; value: boolean };
  "store.keys": { args: Record<string, never>; value: string[] };
}
