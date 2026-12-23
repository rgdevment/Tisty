import { useCallback, useEffect, useRef, useState } from "react";

export const SENT_FOR_MS = 8_000;

export interface Sent {
  readonly text: string;
  readonly action: string;
  readonly open: () => void;
}

export function useSent(): [Sent | null, (sent: Sent) => void] {
  const [sent, setSent] = useState<Sent | null>(null);
  const fading = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(fading.current), []);
  const send = useCallback((next: Sent) => {
    clearTimeout(fading.current);
    setSent(next);
    fading.current = setTimeout(() => setSent(null), SENT_FOR_MS);
  }, []);
  return [sent, send];
}
