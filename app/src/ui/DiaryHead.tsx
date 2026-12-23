import { t } from "../locales";
import Glyph from "./Glyph";

interface Props {
  over: string;
  big: string;
  open: boolean | null;
  asks?: boolean;
  onTurn: () => void;
}

const said = (open: boolean, asks: boolean) => {
  if (open) return { label: "diaryOpen", why: "diaryOpenWhy" } as const;
  if (asks) return { label: "diaryAsks", why: "diaryAsksWhy" } as const;
  return { label: "diaryHidden", why: "diaryHiddenWhy" } as const;
};

export default function DiaryHead({ over, big, open, asks = false, onTurn }: Props) {
  return (
    <header className="flex items-end justify-between gap-4">
      <div className="min-w-0">
        {over && <p className="text-[11.5px] text-faint">{over}</p>}
        <h1 className="truncate text-[27px] leading-tight font-semibold -tracking-[0.02em] text-ink">
          {big}
        </h1>
      </div>
      <div className="flex shrink-0 items-center gap-1">
        {open !== null && (
          <button
            type="button"
            aria-pressed={open}
            onClick={onTurn}
            title={t(said(open, asks).why)}
            className={`flex items-center gap-1.5 rounded-md px-2 py-1 text-[11.5px] hover:bg-hover ${
              open ? "text-accent" : "text-soft"
            }`}
          >
            <Glyph name={open ? "unlocked" : "lock"} className="h-[13px] w-[13px]" />
            {t(said(open, asks).label)}
          </button>
        )}
      </div>
    </header>
  );
}
