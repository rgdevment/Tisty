import { useEffect, useState } from "react";
import { copied } from "../api/app";
import { fill, perCount, t } from "../locales";
import { sure } from "../sure";
import { CornerNote, noteTitle, noteWhy } from "../ui/CornerStack";
import { useHosted } from "./host";
import { canOf } from "./keeping";
import { dismissLacking, keepsLacking, type Lacking, useLacking } from "./lacking";
import type { Found, Thing } from "./opening";
import { requests } from "./permissions";
import { letUnlandedGo, type Unlanded, useUnlanded } from "./unlanded";
import { dismissed, useWrote, type Wrote } from "./wrote";

export const LINGERS = 8000;

interface Props {
  readonly onOpen?: (asked: Thing) => Found | undefined;
}

function Said({ what, why }: { what: string; why: "pluginWroteWhy" | "pluginWroteDocWhy" }) {
  return (
    <span className="block not-first:mt-1.5">
      <span className={noteTitle}>{what}</span>
      <span className={noteWhy}>{t(why)}</span>
    </span>
  );
}

function One({ wrote, name, onOpen }: { wrote: Wrote; name: string } & Props) {
  useEffect(() => {
    const timer = setTimeout(() => dismissed(wrote.plugin), LINGERS);
    return () => clearTimeout(timer);
  }, [wrote.plugin, wrote.at]);

  return (
    <CornerNote
      go={
        onOpen && {
          label: t("pluginWroteSee"),
          onClick: () => {
            onOpen(wrote.last)?.open();
            dismissed(wrote.plugin);
          },
        }
      }
      later={t("close")}
      onLater={() => dismissed(wrote.plugin)}
    >
      {wrote.tasks.length > 0 && (
        <Said what={perCount("pluginWrote", wrote.tasks.length, { name })} why="pluginWroteWhy" />
      )}
      {wrote.docs.length > 0 && (
        <Said
          what={perCount("pluginWroteDoc", wrote.docs.length, { name })}
          why="pluginWroteDocWhy"
        />
      )}
    </CornerNote>
  );
}

function Missing({ one, name }: { one: Lacking; name: string }) {
  const { by, permission, ask } = one.lacks;
  return (
    <CornerNote
      data-lacking={one.plugin}
      go={
        ask === "never"
          ? undefined
          : {
              label: t("pluginLacksAsk"),
              onClick: () =>
                void requests(one.plugin, one.lacks, { method: one.method, path: one.path }).catch(
                  () => undefined,
                ),
            }
      }
      later={t("close")}
      onLater={() => dismissLacking(one)}
    >
      <span className={noteTitle}>{fill("pluginLacks", name)}</span>
      <span className={noteWhy}>
        {by === "system"
          ? fill("pluginLacksFolder", canOf(one.option))
          : fill("pluginLacksGrant", canOf(permission))}
      </span>
    </CornerNote>
  );
}

// It stays until the person closes it: it may be the only place where their words still are.
function Lost({ all }: { all: readonly Unlanded[] }) {
  const [{ plugin, name }] = all;
  const words = all.flatMap((one) => one.words ?? []).join("\n\n");
  const [taken, setTaken] = useState("");
  const safe = words === taken;
  return (
    <CornerNote
      data-unlanded={plugin}
      go={
        words
          ? {
              label: t(safe ? "asideCopied" : "copyIt"),
              onClick: () =>
                void copied(words).then(
                  () => setTaken(words),
                  () => undefined,
                ),
            }
          : undefined
      }
      later={t("close")}
      onLater={() =>
        void (async () => {
          if (safe || (await sure(t("pluginUnlandedSure")))) letUnlandedGo(plugin);
        })()
      }
    >
      <span className={noteTitle}>{fill("pluginUnlanded", name)}</span>
      <span className={noteWhy}>{t(words ? "pluginUnlandedWords" : "pluginUnlandedWhy")}</span>
    </CornerNote>
  );
}

export default function PluginWrote({ onOpen }: Props) {
  const wrote = useWrote();
  const lacking = useLacking();
  const unlanded = useUnlanded();
  const { plugins } = useHosted();
  useEffect(() => keepsLacking(plugins), [plugins]);
  if (wrote.length === 0 && lacking.length === 0 && unlanded.length === 0) return null;
  const first = lacking.filter(
    (one, at) => lacking.findIndex((other) => other.plugin === one.plugin) === at,
  );
  const nameOf = (id: string) => plugins.find((plugin) => plugin.id === id)?.name ?? id;
  return (
    <>
      {wrote.map((one) => (
        <One key={one.plugin} wrote={one} name={nameOf(one.plugin)} onOpen={onOpen} />
      ))}
      {first.map((one) => (
        <Missing key={one.plugin} one={one} name={nameOf(one.plugin)} />
      ))}
      {[...new Set(unlanded.map((one) => one.plugin))].map((plugin) => (
        <Lost key={plugin} all={unlanded.filter((one) => one.plugin === plugin)} />
      ))}
    </>
  );
}
