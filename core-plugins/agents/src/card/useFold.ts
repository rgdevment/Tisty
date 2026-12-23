import { type RefObject, useEffect, useRef, useState } from "react";

const opened: object[] = [];

export interface Fold<T> {
  readonly open: T | null;
  readonly setOpen: (what: T) => void;
  readonly close: () => void;
  readonly opener: RefObject<HTMLButtonElement | null>;
}

export function useFold<T>(): Fold<T> {
  const [open, setOpen] = useState<T | null>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const close = () => {
    setOpen(null);
    opener.current?.focus();
  };
  const closing = useRef(close);
  closing.current = close;
  const shown = open !== null;
  useEffect(() => {
    if (!shown) return;
    const mine = {};
    opened.push(mine);
    const heard = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || e.defaultPrevented || opened.at(-1) !== mine) return;
      e.preventDefault();
      closing.current();
    };
    document.addEventListener("keydown", heard);
    return () => {
      document.removeEventListener("keydown", heard);
      opened.splice(opened.indexOf(mine), 1);
    };
  }, [shown]);
  return { open, setOpen, close, opener };
}
