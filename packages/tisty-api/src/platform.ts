// What a plugin may know of the system Tisty runs on: only what it asked for, and never by starting anything.
export interface WslDistro {
  readonly id: string;
  readonly name: string;
  readonly running: boolean;
}

export interface PlatformMethods {
  // Refused as "absent" where there is no WSL to speak of, never told as an empty list.
  "platform.wsl.list": { args: Record<string, never>; value: WslDistro[] };
}
