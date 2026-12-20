export interface ProcessRan {
  readonly answer: "ran";
  // Null when it was cut before it ended.
  readonly code: number | null;
  // What it wrote to its error output, cut at 64 KB. Its standard output is not kept.
  readonly said: string;
  readonly timedOut: boolean;
  readonly tookMs: number;
}

export type ProcessEnded = ProcessRan | { readonly answer: "declined" };

export interface ProcessMethods {
  // Asks the person to run this script once on this computer. They see it whole, every time: a yes is never
  // remembered. `name` ends in .ps1, .sh, .py or .js, and that says what runs it; "missing" when this computer has
  // nothing that does. It reads no input, runs in an empty folder of its own for at most `seconds` (60, and 600 at
  // most), and it and all it started stop when it ends, with the plugin or with Tisty. It asks under the same conditions as "linked.ask".
  "processes.run": {
    args: { name: string; script: string; seconds?: number };
    value: ProcessEnded;
  };
}
