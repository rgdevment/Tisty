import type { Words } from "../words/index.ts";
import { button } from "./looks.ts";

interface Props {
  readonly why: string;
  readonly words: Words;
  onRetry(): void;
}

/** What the window shows when it could not read its diagram. */
export function NotRead({ why, words, onRetry }: Props) {
  return (
    <main className="flex h-full flex-col items-center justify-center gap-3 bg-desk p-6 text-center">
      <p className="m-0 max-w-[420px] text-[13px] text-ink" role="alert">
        {`${words.notRead} ${why}`}
      </p>
      <button type="button" className={button} onClick={onRetry}>
        {words.retry}
      </button>
    </main>
  );
}
