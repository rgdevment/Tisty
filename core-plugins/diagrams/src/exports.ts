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

// Named by Tisty after its document, whose title is not told here.
const saved = async (source: string, way: Way) => {
  const { kind, dark, ground } = WAYS[way];
  const svg = await drawn(source, dark, ground);
  const { answer } = await call("ui.save", { kind, text: svg });
  return answer === "done";
};

/** The ways a diagram leaves as an image, the same in the page and in its window. */
export const exportChoices = (
  source: string,
  dark: boolean,
  said: (words: string) => void,
): Choice[] => {
  const failed = () => said(t("notExported"));
  return [
    ...(Object.keys(WAYS) as Way[]).map((way) => ({
      label: t(way satisfies Own),
      pick: () => void saved(source, way).then((kept) => kept && said(t("exported")), failed),
    })),
    {
      label: t("copyImage"),
      apart: true,
      // A copy is pasted wherever, so it keeps the ground of the theme it was copied in.
      pick: () =>
        void drawn(source, dark, true)
          .then((svg) => call("ui.copy", { kind: "png", text: svg }))
          .then(() => said(t("copiedImage")), failed),
    },
  ];
};
