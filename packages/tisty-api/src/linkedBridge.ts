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

export interface LinkedMethods {
  "linked.list": { args: Record<string, never>; value: LinkedList };
  "linked.read": { args: { path: string }; value: LinkedText };
}
