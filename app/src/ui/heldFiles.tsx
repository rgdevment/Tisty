import { type ClipboardEvent, type RefObject, useEffect, useRef, useState } from "react";
import { CATCHES, LETS_CALENDARS, takesFiles } from "../dropped";
import { pastedKept } from "../kept";
import { t } from "../locales";

export const piecesOf = (written: string): string[] =>
  written
    .split(/\n{2,}/)
    .map((one) => one.trim())
    .filter(Boolean);

export const joined = (was: readonly string[], written: string): readonly string[] => [
  ...was,
  ...piecesOf(written).filter((one, at, all) => !was.includes(one) && all.indexOf(one) === at),
];

export const nameOf = (piece: string): string => piece.match(/^!?\[([^\]]*)\]/)?.[1] || piece;

export const titleOf = (piece: string): string => {
  const name = nameOf(piece);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(0, dot) : name;
};

export interface HeldFiles {
  held: readonly string[];
  catches: Record<string, string>;
  pasted: (event: ClipboardEvent) => void;
  forget: (at: number) => void;
  settled: () => Promise<readonly string[]>;
  release: (sent: readonly string[]) => void;
}

export function useHeldFiles(
  on: boolean,
  box: RefObject<HTMLElement | null>,
  onError: (said: string) => void,
): HeldFiles {
  const [held, setHeld] = useState<readonly string[]>([]);
  const now = useRef<readonly string[]>([]);
  const coming = useRef<Promise<unknown>>(Promise.resolve());
  const live = useRef(true);
  const failed = useRef(onError);
  failed.current = onError;

  const hold = (next: readonly string[]) => {
    now.current = next;
    if (live.current) setHeld(next);
  };
  const add = (written: string) => hold(joined(now.current, written));

  useEffect(() => {
    live.current = true;
    return () => {
      live.current = false;
    };
  }, []);

  useEffect(() => {
    const target = box.current;
    if (!on || !target) return;
    return takesFiles(target, () => (written) => {
      if (!live.current) return false;
      now.current = joined(now.current, written);
      setHeld(now.current);
      return true;
    });
  }, [on, box]);

  return {
    held,
    catches: on ? { [CATCHES]: "", [LETS_CALENDARS]: "" } : {},
    pasted: (event) => {
      const files = Array.from(event.clipboardData?.files ?? []);
      if (!on || !files.length || event.clipboardData.getData("text/plain")) return;
      event.preventDefault();
      const keeping = pastedKept(files, (said) => failed.current(said)).then(add);
      coming.current = Promise.all([coming.current, keeping]);
    },
    forget: (at) => hold(now.current.filter((_, one) => one !== at)),
    settled: () => coming.current.then(() => now.current),
    release: (sent) => hold(now.current.filter((one) => !sent.includes(one))),
  };
}

export function FileChips({
  held,
  onForget,
}: {
  held: readonly string[];
  onForget: (at: number) => void;
}) {
  if (!held.length) return null;
  return (
    <div className="mt-2 flex flex-wrap items-center gap-1.5 px-1 text-[12.5px]">
      {held.map((piece, at) => (
        <span
          key={piece}
          className="relative inline-flex items-center rounded-md bg-hover py-0.5 pr-0.5 pl-1.5"
        >
          <span aria-hidden="true" className="mr-1 w-3 text-center text-[11.5px] text-soft">
            ⎘
          </span>
          <span className="text-ink">{nameOf(piece)}</span>
          <button
            type="button"
            aria-label={`${t("remove")} ${nameOf(piece)}`}
            onClick={() => onForget(at)}
            className="ml-1 flex h-4 w-4 items-center justify-center rounded-md text-soft hover:bg-line hover:text-ink"
          >
            ×
          </button>
        </span>
      ))}
    </div>
  );
}
