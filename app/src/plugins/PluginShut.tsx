import { useEffect, useState } from "react";
import { pluginConfigure, pluginTurnOn } from "../api/pluginKeeping";
import { fill, t } from "../locales";
import { CornerNote, noteTitle, noteWhy } from "../ui/CornerStack";
import { reopened } from "./health";
import { useHosted } from "./host";
import { lackedBy, shutFor, stoppedNow, troubleOf, turnedOffNow } from "./keeping";
import { dismissShut, looksAgain, type ShutNow, useShut } from "./shut";

const wayBack = ({ plugin, kept: { row, paused } }: ShutNow) => {
  if (stoppedNow(row, paused) || turnedOffNow(row, paused))
    return { label: t("pluginTurnOn"), go: () => pluginTurnOn(plugin).then(reopened) };
  const [lacked] = paused ? [] : lackedBy(row);
  return lacked
    ? { label: t("pluginLacksAsk"), go: () => pluginConfigure(plugin, lacked.id) }
    : { label: t("pluginConfigure"), go: () => pluginConfigure(plugin) };
};

function One({ one }: Readonly<{ one: ShutNow }>) {
  const { label, go } = wayBack(one);
  const [trouble, setTrouble] = useState<string | null>(null);
  const goes = () => {
    setTrouble(null);
    go().catch((why) => {
      setTrouble(troubleOf(why));
      return looksAgain();
    });
  };
  return (
    <CornerNote
      data-shut={one.plugin}
      go={{ label, onClick: goes }}
      later={t("close")}
      onLater={() => dismissShut(one.plugin)}
    >
      <span className={noteTitle}>{fill("pluginShut", one.kept.row.name)}</span>
      {shutFor(one.kept.row, one.kept.paused).map(({ why }) => (
        <span key={why} className={noteWhy}>
          {why}
        </span>
      ))}
      {trouble && <span className="mt-0.5 block text-[11.5px] text-urgent">{trouble}</span>}
    </CornerNote>
  );
}

export default function PluginShut() {
  const shut = useShut();
  const { plugins } = useHosted();
  // biome-ignore lint/correctness/useExhaustiveDependencies: each new list of what is open is when what they were told may no longer hold
  useEffect(() => void looksAgain(), [plugins]);
  return shut.map((one) => <One key={one.plugin} one={one} />);
}
