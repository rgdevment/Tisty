import { useCallback, useEffect, useRef, useState } from "react";
import { type Row, type Snapshot, type Task, taskOf } from "./core";
import { rowIn } from "./rows";

interface Held {
  task: Task;
  print?: string;
}

const KEPT = 8;

// The task's own view reads it whole: the row the list holds only says when to ask for it again.
export function useOpened(selected: string | undefined, data: Snapshot | null) {
  const [held, setHeld] = useState<ReadonlyMap<string, Held>>(new Map());
  const [failed, setFailed] = useState<string | undefined>();
  const turns = useRef(new Map<string, number>());

  const bump = useCallback((id: string) => {
    const turn = (turns.current.get(id) ?? 0) + 1;
    turns.current.set(id, turn);
    return turn;
  }, []);

  const put = useCallback((task: Task, print?: string) => {
    setHeld((was) => {
      const next = new Map(was);
      next.delete(task.id);
      next.set(task.id, { task, print });
      for (const id of next.keys()) if (next.size > KEPT) next.delete(id);
      return next;
    });
  }, []);

  const hold = useCallback(
    (task: Task | Row | undefined, print?: string) => {
      if (!task || "print" in task) return;
      bump(task.id);
      put(task, print);
    },
    [bump, put],
  );

  const mine = selected ? held.get(selected) : undefined;
  const print = selected ? rowIn(data, selected)?.print : undefined;
  const stale = selected !== undefined && (!mine || (print !== undefined && mine.print !== print));

  useEffect(() => {
    if (!stale || !selected) return;
    const began = bump(selected);
    setFailed(undefined);
    taskOf(selected)
      .then((task) => {
        if (!task) return setFailed(selected);
        if (turns.current.get(selected) === began) put(task, print);
      })
      .catch(() => setFailed(selected));
  }, [stale, selected, print, bump, put]);

  return {
    held: mine?.task,
    setHeld: hold,
    waiting: stale && !mine && failed !== selected,
  };
}
