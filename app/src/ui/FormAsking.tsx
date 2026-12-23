import { useEffect, useState } from "react";
import { AGENTS_CHANGED } from "../agentsSync";
import { type Wired, wiringKnown } from "../api/mcp";
import type { FormAsked } from "../plugins/asking";
import { copilotHomes, hookAgentKnown } from "../userHooks";
import { type Asking, useAnswer } from "./AskingParts";
import NewHookAsk from "./NewHookAsk";
import SkillNew from "./SkillNew";

export default function FormAsking({ asked, question }: Asking<FormAsked>) {
  const { ready, no } = useAnswer(question);
  const [seen, setSeen] = useState<readonly Wired[] | null>(null);
  useEffect(() => {
    if (asked.makes !== "hook") return;
    wiringKnown()
      .then((all) => setSeen(all ?? []))
      .catch(() => setSeen([]));
  }, [asked]);
  const made = () => {
    window.dispatchEvent(new Event(AGENTS_CHANGED));
    question.no();
  };
  const said = { by: asked.plugin, ready, onMade: made, onClose: no };
  if (asked.makes === "skill")
    return (
      <SkillNew
        {...said}
        given={asked.told}
        here={asked.told.everyone === false}
        make={(name, about, level, here) => asked.save({ kind: "skill", name, about, level, here })}
      />
    );
  if (!seen) return null;
  return (
    <NewHookAsk
      {...said}
      given={asked.told}
      connected={seen
        .filter((one) => one.wired && !!one.hooks)
        .map((one) => one.id)
        .filter(hookAgentKnown)}
      homes={copilotHomes(seen)}
      make={(hook) => asked.save({ kind: "hook", asked: hook })}
      bring={(key) => asked.save({ kind: "found", key })}
    />
  );
}
