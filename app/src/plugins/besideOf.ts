import { useEffect, useState } from "react";
import { pluginSees } from "../api/plugins";

const sees = (plugin: string, at: "task" | "doc", id: string): Promise<boolean> =>
  pluginSees(at, id).then(
    ({ by }) => plugin in by,
    () => false,
  );

export interface Beside {
  readonly known: boolean;
  readonly near?: string;
}

/** The task or the document a view is opened beside, once Rust says the plugin may read it. */
export function useBeside(plugin: string | undefined, near: string | undefined): Beside {
  const [judged, setJudged] = useState<{ plugin: string; near: string; seen: boolean }>();
  useEffect(() => {
    if (!plugin || near === undefined) return;
    let here = true;
    void Promise.all([sees(plugin, "task", near), sees(plugin, "doc", near)]).then((each) => {
      if (here) setJudged({ plugin, near, seen: each.includes(true) });
    });
    return () => {
      here = false;
    };
  }, [plugin, near]);
  if (near === undefined) return { known: true };
  if (judged?.plugin !== plugin || judged?.near !== near) return { known: false };
  return judged.seen ? { known: true, near } : { known: true };
}
