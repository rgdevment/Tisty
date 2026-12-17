import { useCallback, useEffect, useRef, useState } from "react";
import { type Row, type Snapshot, type Task, taskOf } from "./core";
import { rowIn } from "./rows";

interface Held {
  task: Task;
  print?: string;
}

// The task's own view reads it whole: the row the list holds only says when to ask for it again.
export function useOpened(selected: string | undefined, data: Snapshot | null) {
  const [held, setHeldWith] = useState<Held | undefined>();
  const turn = useRef(0);

  const hold = useCallback((task: Task | Row | undefined, print?: string) => {
    if (task && "print" in task) return;
    turn.current += 1;
    setHeldWith(task && { task, print });
  }, []);

  const print = selected ? rowIn(data, selected)?.print : undefined;
  const stale =
    selected !== undefined &&
    (held?.task.id !== selected || (print !== undefined && held.print !== print));

  useEffect(() => {
    if (!stale || !selected) return;
    const began = ++turn.current;
    taskOf(selected)
      .then((task) => {
        if (task && turn.current === began) setHeldWith({ task, print });
      })
      .catch(() => {});
  }, [stale, selected, print]);

  return { held: held?.task, setHeld: hold };
}
