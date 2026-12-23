import { offered } from "tisty-editor/read";
import type { Paper } from "../core";
import { t, type Word } from "../locales";

const LEAF: Record<Paper, Word> = {
  a4: "leafA4",
  letter: "leafLetter",
  folio: "leafFolio",
  tabloid: "leafTabloid",
};

interface Props {
  leaf: Paper;
  sheets: boolean;
  onLeaf: (leaf: Paper) => void;
  /** Left out where the document may not be written, since there it can only be seen on another paper. */
  onNone?: () => void;
}

// The editor draws the paper apart from the switch that lays it, and the web shares that drawing.
export default function SheetChoice({ leaf, sheets, onLeaf, onNone }: Readonly<Props>) {
  const choices = offered(leaf).map((one) => ({
    key: one as string,
    label: t(LEAF[one]),
    on: one === leaf && (sheets || !onNone),
    onPick: () => onLeaf(one),
  }));
  if (onNone) choices.unshift({ key: "none", label: t("sheetsNone"), on: !sheets, onPick: onNone });
  return (
    <div className="side">
      <div className="side-paper">
        {/* biome-ignore lint/a11y/useSemanticElements: it is dressed as the groups the editor draws under it */}
        <div role="group" aria-label={t("leafIs")} data-sheet-choice="" className="side-leaves">
          {choices.map((one) => (
            <button
              key={one.key}
              type="button"
              aria-pressed={one.on}
              onClick={one.onPick}
              className="side-leaf"
            >
              {one.label}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
