import { type KeyboardEvent, type MouseEvent, useEffect, useRef, useState } from "react";
import type { PluginBarItem } from "tisty-api";
import type { BlockShowing } from "../api/app";
import type { OpenPlugin } from "../api/pluginOpened";
import { t } from "../locales";
import { letterOf, modKey } from "../ui/macKeys";
import { button, tinted } from "../ui/viewer/Glyphs";
import TitleBar from "../ui/viewer/TitleBar";
import { barOf } from "./host";
import { countSaid, itemOf, useItems } from "./items";

const DOCUMENT = "{document}";

/** Runs what a button asks; true when its menu closed and the keys go back to the button. */
export type Pressed = (item: PluginBarItem, left: number) => Promise<boolean>;

interface Props {
  readonly plugin: OpenPlugin;
  readonly paper: BlockShowing["paper"];
  readonly title: string;
  /** What was just done for the person, as a file saved. */
  readonly told: string | null;
  /** Whether what is worked on is written; nothing while the page has not said. */
  readonly standing: string | null;
  readonly onPress: Pressed;
}

// The name of the document gives way first, so what the button does is read whole for as long as it fits.
function Titled({ said, named }: Readonly<{ said: string; named: string }>) {
  const [before, after] = said.split(DOCUMENT);
  if (after === undefined) return <span className="truncate">{said}</span>;
  return (
    <>
      <span className="truncate whitespace-pre">{before}</span>
      <span className="max-w-[clamp(2rem,100vw-34rem,13rem)] shrink-[9999] truncate">{named}</span>
      <span className="truncate whitespace-pre">{after}</span>
    </>
  );
}

/** The one header of a block's window: Tisty draws it, with the buttons and the words the plugin declares for it. */
export default function BlockHeader({ plugin, paper, title, told, standing, onPress }: Props) {
  const all = useItems();
  const [open, setOpen] = useState<string | null>(null);
  const wasOpen = useRef(false);
  const named = paper.title || t("untitledDoc");
  const filled = (said: string) => said.replace(DOCUMENT, () => named);

  const declared = barOf([plugin], "block").map(({ item }) => ({
    item,
    now: itemOf(plugin.id, "bar", item.id, all),
  }));
  const words = declared.filter(({ item, now }) => !item.command && now?.active);
  const buttons = declared.filter(({ item }) => item.command);
  const main = buttons[buttons.length - 1]?.item.id;
  const under = [...words.map(({ item }) => filled(item.title)), paper.place, plugin.name];

  const press = (item: PluginBarItem, from: HTMLElement) => {
    if (item.menu) setOpen(item.id);
    void onPress(item, from.getBoundingClientRect().left).then((back) => {
      if (item.menu) setOpen((now) => (now === item.id ? null : now));
      if (back) from.focus();
    });
  };
  const clicked = (item: PluginBarItem, event: MouseEvent<HTMLButtonElement>) => {
    const closed = event.detail > 0 && wasOpen.current;
    wasOpen.current = false;
    // The press that takes the keys from an open menu has already closed it.
    if (closed) setOpen(null);
    else press(item, event.currentTarget);
  };
  const walked = (item: PluginBarItem, event: KeyboardEvent<HTMLButtonElement>) => {
    if (!item.menu || event.key !== "ArrowDown") return;
    event.preventDefault();
    press(item, event.currentTarget);
  };

  const saves = buttons.find(({ item }) => item.title.includes(DOCUMENT));
  const save = () => {
    if (saves && !saves.now?.hidden && !saves.now?.disabled) void onPress(saves.item, 0);
  };
  const latest = useRef(save);
  latest.current = save;
  // The page hears its own keys; these are the ones pressed while they are on what Tisty draws.
  useEffect(() => {
    const heard = (event: globalThis.KeyboardEvent) => {
      if (!modKey(event) || letterOf(event) !== "s") return;
      event.preventDefault();
      latest.current();
    };
    window.addEventListener("keydown", heard);
    return () => window.removeEventListener("keydown", heard);
  }, []);

  return (
    <TitleBar title={`${title} · ${named}`} under={under.filter(Boolean).join(" · ")}>
      {/* The title keeps room of its own, and what does not fit is cut short instead of running under the window's buttons. */}
      <div
        data-tauri-drag-region
        className="flex max-w-[calc(100%-4.5rem)] min-w-0 items-center gap-2"
      >
        <output className="truncate text-[11.5px] text-accent">{told}</output>
        <output className="truncate text-[11.5px] text-faint">{standing}</output>
        {buttons.map(({ item, now }) => {
          if (now?.hidden) return null;
          const said = filled(item.title);
          const count = countSaid(now?.count);
          return (
            <button
              key={item.id}
              type="button"
              aria-label={count ? `${said} ${count}` : said}
              className={`${item.id === main ? tinted : button} flex min-w-0 shrink! items-baseline`}
              title={now?.disabled ? item.reason : said}
              disabled={now?.disabled}
              aria-pressed={now?.active || undefined}
              aria-haspopup={item.menu ? "menu" : undefined}
              aria-expanded={item.menu ? open === item.id : undefined}
              onPointerDown={() => {
                wasOpen.current = open === item.id;
              }}
              onClick={(event) => clicked(item, event)}
              onKeyDown={(event) => walked(item, event)}
            >
              <Titled said={item.title} named={named} />
              {count && <span className="pl-1.5 text-[11.5px] text-faint">{count}</span>}
              {item.menu && <span className="pl-1">▾</span>}
            </button>
          );
        })}
      </div>
    </TitleBar>
  );
}
