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
  // nothing that does, told before anyone is asked. A script is UTF-8 and 64 KB at most, and "unfit" when it holds a
  // password or key Tisty recognizes, or ends a line with anything but a line feed, alone or, but for .sh, after a
  // carriage return. Python refuses one with a coding line other than utf-8. A name Windows keeps for a device, such as
  // nul.py, is "invalid" everywhere.
  // It reads no input and runs in an empty folder of its own for at most `seconds` (60, and 600 at most). When it ends,
  // or the plugin or Tisty does, Tisty ends what it started too, but for what steps out on purpose, and on a Mac
  // for what a crash of Tisty leaves behind. It asks under the same conditions as "linked.ask".
  "processes.run": {
    args: { name: string; script: string; seconds?: number };
    value: ProcessEnded;
  };
}
