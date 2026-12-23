import type { PermissionsAskArgs } from "./args";
import type { PluginMethods, TistyMethods } from "./contract";

export type PermissionAsked = PermissionsAskArgs;

export type PermissionMethods = Pick<TistyMethods, "permissions.ask" | "permissions.check">;

export type PermissionsChanged = Pick<PluginMethods, "permissions.changed">;
