import type { Lacks } from "./contract";

export interface PermissionMethods {
  // `lacks` is what a call of that method would lack, null when nothing, so an option can be left out or explained before it is
  // offered. It needs no permission and brings up no question. `path` is a file as the "linked." methods name it; without
  // one, it is null while any approved place is within reach. "unknown" for a method Tisty does not have.
  "permissions.check": {
    args: { method: string; path?: string };
    value: { lacks: Lacks | null };
  };
}
