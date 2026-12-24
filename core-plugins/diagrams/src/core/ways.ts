export type ImageKind = "png" | "jpg" | "svg";

interface Way {
  readonly kind: ImageKind;
  readonly dark: boolean;
  /** Whether it brings its sheet under it, or lies on whatever it is put over. */
  readonly ground: boolean;
}

/** The ways a diagram leaves as an image, in the order they are offered. */
export const WAYS = {
  pngClear: { kind: "png", dark: false, ground: false },
  pngLight: { kind: "png", dark: false, ground: true },
  pngDark: { kind: "png", dark: true, ground: true },
  jpgLight: { kind: "jpg", dark: false, ground: true },
  jpgDark: { kind: "jpg", dark: true, ground: true },
  svg: { kind: "svg", dark: false, ground: false },
} as const satisfies Record<string, Way>;

export type WayName = keyof typeof WAYS;
