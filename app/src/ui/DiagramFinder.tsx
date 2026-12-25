import { useEffect, useMemo, useState } from "react";
import { firstWords, kindName, kindOf, svgFor, titleOf } from "tisty-diagrams/read";
import { drawing, matched } from "tisty-editor/read";
import type { OpenPlugin } from "../api/pluginOpened";
import { useAttended } from "../attended";
import { diagramsEverywhere, type FoundDiagram } from "../drawing";
import { locale, t } from "../locales";
import type { Creating } from "../plugins/creating";
import { MERMAID } from "../plugins/host";
import { type LentIn, lentAnywhere, lentIn } from "../plugins/lending";
import { blockPictures, pictureKey } from "../plugins/pictures";
import { searchField } from "./searchField";
import { darkNow } from "./theming";

const titled = (one: FoundDiagram) => one.title.trim() || t("untitledDoc");
const placed = (one: FoundDiagram) =>
  one.section ? `${titled(one)} › ${one.section}` : titled(one);
const PREVIEW_ACROSS = 480;
const RESTED_MS = 180;
const firstLine = (source: string) =>
  source
    .split("\n")
    .find((line) => line.trim())
    ?.trim() ?? "";
const named = (one: FoundDiagram) => titleOf(one.source) || firstWords(one.source);

// Only the diagram being looked at is drawn: drawing every one at once would hold the list back.
const usePreview = (
  source: string | undefined,
  language: string | undefined,
  lent: readonly OpenPlugin[],
) => {
  const [shot, setShot] = useState<string | null>(null);
  useEffect(() => {
    if (source === undefined) return setShot(null);
    let live = true;
    const shown = (drawn: Promise<string | undefined>) =>
      drawn
        .then((svg) => {
          if (live)
            setShot(svg ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}` : null);
        })
        .catch(() => {
          if (live) setShot(null);
        });
    if (!language) {
      const font = getComputedStyle(document.body).fontFamily || "sans-serif";
      void shown(svgFor(source, darkNow(), false, font, drawing).then((one) => one.svg));
      return () => {
        live = false;
      };
    }
    setShot(null);
    const rested = setTimeout(() => {
      void shown(
        blockPictures([{ language, source }], PREVIEW_ACROSS, lent, darkNow()).then(
          (all) => all.get(pictureKey({ language, source }))?.svg,
        ),
      );
    }, RESTED_MS);
    return () => {
      live = false;
      clearTimeout(rested);
    };
  }, [source, language, lent]);
  return shot;
};

export default function DiagramFinder({
  create,
  onPick,
  onError,
}: Readonly<{
  create?: Creating;
  onPick: (source: string) => void;
  onError?: (problem: unknown) => void;
}>) {
  const language = create?.item.language;
  const other = language !== undefined && language !== MERMAID;
  const [found, setFound] = useState<FoundDiagram[] | null>(null);
  const [lends, setLends] = useState<LentIn>(() => () => lentAnywhere());
  const [word, setWord] = useState("");
  const [chosen, setChosen] = useState(0);
  const held = useAttended<HTMLInputElement>();

  useEffect(() => {
    diagramsEverywhere(other ? language : undefined)
      .then(async (all) => {
        if (language) {
          const to = await lentIn([...new Set(all.map((one) => one.file))]);
          setLends(() => to);
        }
        setFound(all);
      })
      .catch((problem) => {
        setFound([]);
        onError?.(problem);
      });
  }, [onError, other, language]);

  const kindSaid = (one: FoundDiagram) =>
    other ? (create?.item.title ?? "") : kindName(kindOf(one.source), locale());
  const called = (one: FoundDiagram) => (other ? firstLine(one.source) : named(one));
  const shown = (found ?? []).filter((one) =>
    matched(`${placed(one)} ${other ? "" : titleOf(one.source)} ${kindSaid(one)}`, word),
  );
  const current = shown[Math.min(chosen, shown.length - 1)];
  const lent = useMemo(() => lends(current?.file), [lends, current?.file]);
  const shot = usePreview(current?.source, language, lent);

  const sought = t(other ? "pluginCreateFind" : "diagramFind");
  const keyed = (e: React.KeyboardEvent) => {
    const moves: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
    if (e.key in moves) {
      e.preventDefault();
      setChosen((at) => Math.max(0, Math.min(shown.length - 1, at + moves[e.key])));
    }
    if (e.key === "Enter" && current) {
      e.preventDefault();
      onPick(current.source);
    }
  };

  return (
    <div className="flex flex-col">
      <input
        {...searchField}
        ref={held}
        value={word}
        aria-label={sought}
        placeholder={sought}
        onChange={(e) => {
          setWord(e.target.value);
          setChosen(0);
        }}
        onKeyDown={keyed}
        className="mb-1 w-full rounded-md bg-hover px-2.5 py-1.5 outline-none placeholder:text-faint"
      />
      <div className="flex min-h-0 gap-2">
        <div
          role="listbox"
          aria-label={t(other ? "pluginCreateExisting" : "diagramExisting")}
          className="scroller h-[300px] w-[260px] shrink-0"
        >
          {found === null && <p className="px-2.5 py-1.5 text-faint">{t("opening")}</p>}
          {found !== null && shown.length === 0 && (
            <p className="px-2.5 py-1.5 text-faint">
              {t(found.length ? "noneHere" : other ? "pluginCreateNoneYet" : "diagramNoneYet")}
            </p>
          )}
          {shown.map((one, at) => (
            <button
              key={`${one.file}-${one.nth}`}
              type="button"
              role="option"
              aria-selected={one === current}
              onMouseEnter={() => setChosen(at)}
              onClick={() => onPick(one.source)}
              className={`flex w-full flex-col rounded-md px-2.5 py-1.5 text-left ${one === current ? "bg-hover" : ""}`}
            >
              <span className="truncate text-ink">{placed(one)}</span>
              <span className="truncate text-[11.5px] text-faint">
                {`${kindSaid(one)} · ${called(one)}`}
              </span>
            </button>
          ))}
        </div>
        <div className="flex h-[300px] min-w-0 flex-1 items-center justify-center rounded-md bg-desk p-2">
          {shot && <img src={shot} alt="" className="max-h-full max-w-full object-contain" />}
        </div>
      </div>
    </div>
  );
}
