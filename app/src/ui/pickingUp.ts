import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { markSeen, type RelayRow, relayCard, seenUntil, unseen } from "../relaying";

export const RELAY_HEARD = ["stirred", "carried", "brought", "relayed"];

const alike = (was: RelayRow[], got: RelayRow[]): boolean =>
  was.length === got.length &&
  was.every((one, at) => one.task === got[at].task && one.at === got[at].at);

/// How many rows came after the last look at Pick up; with the view open, each new row counts as seen.
export function useRelayWaiting(open: boolean): number {
  const [rows, setRows] = useState<RelayRow[]>([]);
  const [seen, setSeen] = useState(seenUntil);
  const asked = useRef(0);

  useEffect(() => {
    const look = () => {
      const mine = ++asked.current;
      const take = (got: RelayRow[]) => {
        if (mine === asked.current) setRows((was) => (alike(was, got) ? was : got));
      };
      relayCard()
        .then((got) => take(Array.isArray(got) ? got : []))
        .catch(() => take([]));
    };
    look();
    const heard = RELAY_HEARD.map((name) => listen(name, look));
    return () => {
      asked.current += 1;
      for (const one of heard) void one.then((stop) => stop()).catch(() => {});
    };
  }, []);

  useEffect(() => {
    if (!open) return;
    markSeen(rows);
    setSeen(seenUntil());
  }, [open, rows]);

  return open ? 0 : unseen(rows, seen);
}
