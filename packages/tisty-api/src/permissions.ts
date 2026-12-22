// What a refused call lacks. Two yeses are apart: the person's to the plugin, given and taken back in Tisty, and the
// system's to Tisty, as macOS gives for the Documents folder. Tisty asks for both; a plugin never does.
export interface Lacks {
  // "person": they did not give the plugin this permission. "system": the system does not let Tisty through.
  // "nowhere": this system has no such thing, as WSL on a Mac.
  readonly by: "person" | "system" | "nowhere";
  // The manifest's id of it; by the system, "folders": the files outside Tisty it keeps to the person; and
  // "notifications": the notices of Tisty's, turned off by the system or, by the person, in Tisty itself.
  readonly permission: string;
  // "now": Tisty can still ask. "settings": it was said no to, and changes only in Settings or in the system's own.
  // "never": nothing the person is asked would give it.
  readonly ask: "now" | "settings" | "never";
}

export interface PermissionMethods {
  // `lacks` is what a call of that method would lack, null when nothing, so an option can be left out or explained before it is
  // offered. It needs no permission and brings up no question. `path` is a file as the "linked." methods name it; without
  // one, it is null while any approved place is within reach. "unknown" for a method Tisty does not have.
  "permissions.check": {
    args: { method: string; path?: string };
    value: { lacks: Lacks | null };
  };
}
