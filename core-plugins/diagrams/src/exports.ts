import { call } from "./bridge";
import { drawing, fontNow } from "./drawing";
import { type Own, t } from "./own";
import { svgFor } from "./studio/read";

type Way = "pngClear" | "pngLight" | "pngDark" | "jpgLight" | "jpgDark" | "svg";

const WAYS: Record<Way, { kind: "png" | "jpg" | "svg"; dark: boolean; ground: boolean }> = {
  pngClear: { kind: "png", dark: false, ground: false },
  pngLight: { kind: "png", dark: false, ground: true },
  pngDark: { kind: "png", dark: true, ground: true },
  jpgLight: { kind: "jpg", dark: false, ground: true },
  jpgDark: { kind: "jpg", dark: true, ground: true },
  svg: { kind: "svg", dark: false, ground: false },
};

export interface Choice {
  readonly label: string;
  readonly apart?: boolean;
  readonly pick: () => void;
}

const drawn = async (source: string, dark: boolean, ground: boolean) =>
  (await svgFor(source, dark, ground, fontNow(), drawing)).svg;

type Drawer = (dark: boolean, ground: boolean) => Promise<string>;

// Tisty takes a file or a copy only within a second of the press, so each look is drawn as the menu opens.
const drawnAhead = (source: string): Drawer => {
  const looks = [
    { dark: false, ground: true },
    { dark: true, ground: true },
    { dark: false, ground: false },
  ].map((look) => ({ ...look, svg: drawn(source, look.dark, look.ground) }));
  for (const { svg } of looks) svg.catch(() => {});
  return (dark, ground) =>
    looks.find((look) => look.dark === dark && look.ground === ground)?.svg ??
    drawn(source, dark, ground);
};

// Named by Tisty after its document, whose title is not told here.
const saved = async (look: Drawer, way: Way) => {
  const { kind, dark, ground } = WAYS[way];
  const { answer } = await call("ui.save", { kind, text: await look(dark, ground) });
  return answer === "done";
};

/** The ways a diagram leaves as an image, the same in the page and in its window. */
export const exportChoices = (
  source: string,
  dark: boolean,
  said: (words: string) => void,
  failed: () => void = () => said(t("notExported")),
): Choice[] => {
  const look = drawnAhead(source);
  return [
    ...(Object.keys(WAYS) as Way[]).map((way) => ({
      label: t(way satisfies Own),
      pick: () => void saved(look, way).then((kept) => kept && said(t("exported")), failed),
    })),
    {
      label: t("copyImage"),
      apart: true,
      // A copy is pasted wherever, so it keeps the ground of the theme it was copied in.
      pick: () =>
        void look(dark, true)
          .then((png) => call("ui.copy", { png }))
          .then(() => said(t("copiedImage")), failed),
    },
  ];
};
