/** Something that opens under a button and shows `T` while it is open. */
export interface Fold<T> {
  readonly open: T | null;
  show(what: T): void;
  /** Shuts it, and gives the focus back to its button. */
  close(): void;
}

export type Folding = <T>(opener: HTMLElement) => Fold<T>;

interface Opened {
  readonly opener: HTMLElement;
  close(): void;
}

/** The folds of a card: Escape shuts the last one that was opened. */
export function folding(redraw: () => void): Folding {
  let opened: readonly Opened[] = [];
  document.addEventListener("keydown", (pressed) => {
    if (pressed.key !== "Escape" || pressed.defaultPrevented) return;
    const last = opened.filter((one) => one.opener.isConnected).at(-1);
    if (!last) return;
    pressed.preventDefault();
    last.close();
  });

  return <T>(opener: HTMLElement): Fold<T> => {
    let open: T | null = null;
    const leave = () => {
      opened = opened.filter((one) => one !== mine);
    };
    const mine: Fold<T> & Opened = {
      opener,
      get open() {
        return open;
      },
      show(what) {
        open = what;
        leave();
        opened = [...opened, mine];
        redraw();
      },
      close() {
        open = null;
        leave();
        redraw();
        opener.focus();
      },
    };
    return mine;
  };
}
