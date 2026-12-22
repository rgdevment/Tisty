import type { Lacks } from "./contract";

export interface PermissionAsked {
  method: string;
  path?: string;
}

export interface PermissionMethods {
  // `lacks` is what a call of that method would lack, null when nothing, so an option can be left out or explained before
  // it is offered. It needs no permission and brings up no question. `path` is a file as the "linked." methods name it, or
  // a name as "linked.list" says it is barred; without one, it is null while any approved place is within reach.
  // "unknown" for a method Tisty does not have.
  "permissions.check": { args: PermissionAsked; value: { lacks: Lacks | null } };
  // Has Tisty ask the person for what that method lacks, in a dialog of its own, and answers with what is lacking after
  // it, null when nothing. Only right after they pressed something while its view is open, or while one of its commands
  // runs, and "denied" otherwise. Each thing is asked for once until Tisty opens again, and so many in all: past that,
  // as with "never" and with "notifications", it answers what is lacking and asks nothing.
  "permissions.ask": { args: PermissionAsked; value: { lacks: Lacks | null } };
}

// Tisty calls a plugin's page with it when what the system lets through may have changed: check again.
export interface PermissionsChanged {
  "permissions.changed": { args: Record<string, never>; value: null };
}
