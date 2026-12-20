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
  "sync.status": { args: Record<string, never>; value: SyncStatus };
}

// How this computer syncs and when it last did; never where, with whom or under which account.
export interface SyncStatus {
  readonly mode: "off" | "folder" | "cloud";
  readonly last: string | null;
}

// A request Tisty sends for the plugin, under network and only to the hosts approved: https on its own port, public
// addresses alone, and a redirect followed only to another approved host. A frame's own fetch reaches nothing.
// The url is up to 4 KB, the body 500 KB of text and only past GET and HEAD, and 32 headers; cookies, the host, the
// origin, the user agent and how the body travels are Tisty's, so a call that names them is refused as "invalid".
export interface Fetching {
  readonly url: string;
  readonly method?: "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE";
  readonly headers?: Readonly<Record<string, string>>;
  readonly body?: string;
}

// Any status the server gave, errors too; "failed" is no answer within 8 seconds. The body is text, cut past 200,000
// characters, and of the headers only content-type, etag, last-modified, link, location and retry-after are told.
export interface Fetched {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;
  readonly body: Body;
}

export interface NetworkMethods {
  "network.fetch": { args: Fetching; value: Fetched };
}

// The plugin's own keys and values, kept by Tisty under store.own: a key is up to 128 characters,
// a value any JSON up to 64 KB, and the store up to 1 MB and 1000 keys; past that a set is refused as "full".
export interface StoreMethods {
  "store.get": { args: { key: string }; value: unknown };
  "store.set": { args: { key: string; value: unknown }; value: null };
  "store.delete": { args: { key: string }; value: boolean };
  "store.keys": { args: Record<string, never>; value: string[] };
}
