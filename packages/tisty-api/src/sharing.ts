// Why a plugin would not share: `until` is when to try again, in milliseconds since 1970.
export interface NotShared {
  readonly refused: "tooBig" | "quota" | "slow" | "full" | "off";
  readonly until?: number;
}

// What Tisty asks of a plugin with share.provider, once the person picks it in the Share dialog, as the plugin's own
// methods. The text arrives as it reads: Tisty encrypts none of it. Each is answered within 60 seconds.
// `share` is the plugin's own name for the share, up to 200 characters; sent again, it comes back to take its place.
// `link` is https, without a port or a user, on a host approved under network: any other is refused.
export interface SharingMethods {
  "share.send": {
    args: { doc: string; title: string; text: string; ttlDays?: number; share?: string };
    value: { share: string; link: string } | NotShared;
  };
  "share.stop": { args: { share: string }; value: Record<string, never> | NotShared };
}
