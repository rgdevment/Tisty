import { convertFileSrc } from "@tauri-apps/api/core";
import { useEffect, useRef, useState } from "react";
import { asCode, ending, iconed, markup, saidKinds } from "tisty-editor/read";
import { opened, openLink, revealed } from "../core";
import { serve, showing } from "../inUse";
import { t } from "../locales";
import { addressed, docOf, INSIDE, TASK } from "../markdown";
import DiagramsAway from "../plugins/DiagramsAway";
import { MERMAID, useHosted } from "../plugins/host";
import { lentAnywhere } from "../plugins/lending";
import { pages } from "../plugins/pictures";
import { named, pictured } from "../previews";
import { composedBlocks } from "./composedBlocks";
import { darkNow, followTheme } from "./theming";

interface Props {
  html: string;
  label?: string;
  onEnter?: () => void;
  onError?: (problem: unknown) => void;
  onWhole?: () => void;
  onDoc?: (id: string) => void;
  onTask?: (id: string) => void;
  className: string;
  tabIndex?: number;
}

const known = new Map<string, string>();

export default function Composed({
  html,
  label,
  onEnter,
  onError,
  onWhole,
  onDoc,
  onTask,
  className,
  tabIndex,
}: Props) {
  const box = useRef<HTMLDivElement>(null);
  const [long, setLong] = useState(false);
  const cut = onWhole !== undefined;
  const drawer = pages(lentAnywhere(useHosted().plugins)).get(MERMAID)?.plugin;

  useEffect(() => {
    const holder = box.current;
    if (!holder) return;
    holder.innerHTML = html;
    void iconed(holder);
    saidKinds(holder, (kind) => t(`said${kind}` as Parameters<typeof t>[0]));
    setLong(false);
    let live = true;
    const shown: (() => void)[] = [];

    const measure = () => {
      if (live && holder.scrollHeight > holder.clientHeight + 4) setLong(true);
    };

    holder.querySelectorAll<HTMLImageElement>(`img[${INSIDE}]`).forEach((img) => {
      const reference = img.getAttribute(INSIDE);
      if (!reference) return;
      if (!pictured(reference)) {
        img.replaceWith(chipped(img.alt, reference));
        return;
      }
      img.addEventListener("load", measure);
      shown.push(showing(reference));

      const cached = known.get(reference);
      if (cached) img.setAttribute("src", cached);
      // Asked even when the address is cached, so seeing it again counts as using it.
      serve(reference)
        .then((at) => {
          const url = convertFileSrc(at);
          known.set(reference, url);
          if (live && img.getAttribute("src") !== url) img.setAttribute("src", url);
        })
        .catch(() => live && !cached && img.replaceWith(missing(img.alt || reference)));
    });

    measure();
    asCode(holder);
    const blocks = composedBlocks(holder, drawer ? [drawer] : []);
    const drawn = () =>
      blocks
        .draw(darkNow(), () => live)
        .then(measure)
        .catch(() => undefined);
    void drawn();
    const unfollow = followTheme(() => void drawn());
    return () => {
      live = false;
      unfollow();
      for (const gone of shown) gone();
    };
  }, [html, cut, drawer]);

  return (
    <div>
      <DiagramsAway className="mb-2" holds={() => html.includes('<figure class="diagram"')} />
      <div
        ref={box}
        tabIndex={tabIndex}
        aria-label={label}
        onKeyDown={(e) => {
          if (onEnter && (e.key === "Enter" || e.key === " ")) {
            e.preventDefault();
            onEnter();
          }
        }}
        onClick={(e) => {
          const spot = e.target as HTMLElement;
          const link = spot.closest("a");
          const picture = spot.closest(`img[${INSIDE}]`);

          if (!link && !picture) {
            onEnter?.();
            return;
          }
          e.preventDefault();

          const inside = (picture ?? link)?.getAttribute(INSIDE);
          const target = link?.getAttribute("href") ?? "";
          const paper = docOf(target);
          const away = () =>
            /^(https?|mailto|tel):/i.test(target) || addressed(target)
              ? openLink(target)
              : revealed(decodeURI(target));

          if (paper) return onDoc?.(paper);
          // A task is opened by the window, never revealed as a file it is not.
          if (target.startsWith(TASK) && target.length > TASK.length)
            return onTask?.(target.slice(TASK.length));
          (inside ? opened(inside) : away()).catch((problem) => onError?.(problem));
        }}
        className={`${className} ${cut ? "clamped" : ""}`}
      />
      {cut && long && (
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onWhole?.();
          }}
          className="mt-1 rounded-md px-1.5 py-0.5 text-[11.5px] text-accent hover:bg-hover"
        >
          {t("showWhole")}
        </button>
      )}
    </div>
  );
}

function chipped(label: string, reference: string): HTMLElement {
  const chip = document.createElement("a");
  const paper = Boolean(docOf(reference));
  chip.className = paper ? "chip chip-paper" : "chip";
  chip.setAttribute(INSIDE, reference);
  chip.href = reference;
  const badge = document.createElement("span");
  badge.className = "chip-badge";
  if (paper) {
    const drawn = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    drawn.setAttribute("viewBox", "0 0 24 24");
    drawn.setAttribute("aria-hidden", "true");
    drawn.setAttribute("class", "glyph");
    drawn.innerHTML = markup("page") ?? "";
    badge.append(drawn);
  } else {
    badge.textContent = ending(reference).toUpperCase().slice(0, 4) || "?";
  }
  const name = document.createElement("span");
  name.textContent = label || named(reference);
  chip.append(badge, name);
  return chip;
}

function missing(name: string): HTMLElement {
  const said = document.createElement("span");
  said.className = "text-faint";
  said.textContent = `⚠ ${name}`;
  return said;
}
