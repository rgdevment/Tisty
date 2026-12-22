import { createContext, type ReactNode, useContext, useState } from "react";
import { createPortal } from "react-dom";

const Stack = createContext<HTMLElement | null>(null);

export default function CornerStack({ children }: Readonly<{ children: ReactNode }>) {
  const [at, setAt] = useState<HTMLElement | null>(null);
  return (
    <Stack.Provider value={at}>
      {children}
      <div
        ref={setAt}
        data-corner
        className="pointer-events-none fixed right-4 bottom-5 z-40 flex flex-col items-end gap-2"
      />
    </Stack.Provider>
  );
}

/** Draws a notice in the corner. They pile up there, so none covers another. */
export function InCorner({ children }: Readonly<{ children: ReactNode }>) {
  const at = useContext(Stack);
  return at ? createPortal(children, at) : children;
}

const focused = "outline-none focus-visible:ring-2 focus-visible:ring-accent";

interface NoteProps {
  readonly testid?: string;
  readonly go?: { readonly label: string; readonly onClick: () => void };
  readonly later: string;
  readonly onLater: () => void;
  readonly children: ReactNode;
}

export function CornerNote({ testid, go, later, onLater, children, ...marks }: NoteProps) {
  return (
    <InCorner>
      <div
        role="status"
        data-testid={testid}
        {...marks}
        className="arrive pointer-events-auto flex w-[280px] items-start gap-2.5 rounded-[10px] border border-line bg-bg p-[11px_13px] shadow-lift"
      >
        <span className="min-w-0 flex-1">{children}</span>
        {go && (
          <button
            type="button"
            data-testid={testid && `${testid}-open`}
            onClick={go.onClick}
            className={`shrink-0 rounded-md text-[11.5px] leading-[18px] text-accent hover:underline ${focused}`}
          >
            {go.label}
          </button>
        )}
        <button
          type="button"
          data-testid={testid && `${testid}-later`}
          onClick={onLater}
          aria-label={later}
          title={later}
          className={`shrink-0 rounded-md text-[11.5px] leading-[18px] text-faint hover:text-ink ${focused}`}
        >
          ✕
        </button>
      </div>
    </InCorner>
  );
}

export const noteTitle = "block text-[13px] leading-snug font-medium";
export const noteWhy = "mt-0.5 block text-[11.5px] text-faint";
