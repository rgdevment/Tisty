import { type ComponentProps, useEffect, useMemo, useRef, useState } from "react";
import { noteDrawn } from "../core";
import { dressed } from "../markdown";
import Composed from "./Composed";

type Props = Omit<ComponentProps<typeof Composed>, "html"> & {
  text: string;
  steps?: string[];
  hint?: string;
  typing?: boolean;
};

const drawn = new Map<string, string>();
const KEPT = 200;
const SETTLES = 150;

const remember = (text: string, html: string) => {
  if (drawn.size >= KEPT) drawn.delete(drawn.keys().next().value ?? "");
  drawn.set(text, html);
};

export default function Written({ text, steps, hint, typing, ...rest }: Props) {
  const [last, setLast] = useState(() => drawn.get(text));
  const waits = useRef(typing);
  waits.current = typing;

  useEffect(() => {
    if (!text.trim() || drawn.has(text)) return;
    let live = true;
    const ask = () =>
      noteDrawn(text)
        .then((html) => {
          if (!html.trim()) return;
          remember(text, html);
          if (live) setLast(html);
        })
        .catch(() => {});
    const wait = setTimeout(ask, waits.current ? SETTLES : 0);
    return () => {
      live = false;
      clearTimeout(wait);
    };
  }, [text]);

  // While a note is being typed the last drawing stays up, so the preview never flickers to bare words.
  const html = drawn.get(text) ?? (typing ? last : undefined) ?? plain(text);
  const said = JSON.stringify(steps ?? []);
  // biome-ignore lint/correctness/useExhaustiveDependencies: the steps are compared by what they say
  const shown = useMemo(
    () => (!text.trim() && hint ? placeholder(hint) : dressed(html, steps)),
    [text, hint, html, said],
  );
  return <Composed {...rest} html={shown} />;
}

const blank = (c: string): boolean => c.trim() === "";

// One link or image at `open` (its "["): where it ends and its label, or null. A straight scan, no backtracking.
const linkAt = (text: string, open: number): { end: number; label: string } | null => {
  const close = text.indexOf("]", open + 1);
  if (close < 0 || text[close + 1] !== "(") return null;
  let i = close + 2;
  while (i < text.length) {
    const c = text[i];
    if (c === "(") {
      i++;
      while (i < text.length && !"()".includes(text[i]) && !blank(text[i])) i++;
      if (text[i] !== ")") return null;
      i++;
    } else if (c === ")" || blank(c)) break;
    else i++;
  }
  if (blank(text[i] ?? "x")) {
    let j = i;
    while (j < text.length && blank(text[j])) j++;
    if (text[j] !== '"') return null;
    const shut = text.indexOf('"', j + 1);
    if (shut < 0) return null;
    i = shut + 1;
  }
  if (text[i] !== ")") return null;
  return { end: i + 1, label: text.slice(open + 1, close) };
};

// A link or an image reads as its title.
const unlinked = (block: string): string => {
  let out = "";
  let i = 0;
  while (i < block.length) {
    const open = block[i] === "!" && block[i + 1] === "[" ? i + 1 : i;
    const found = block[open] === "[" ? linkAt(block, open) : null;
    if (found) {
      out += found.label;
      i = found.end;
    } else out += block[i++];
  }
  return out;
};

// Until the core has drawn it, or if it cannot, the note still reads as the words it is, a link as its title.
const plain = (text: string): string =>
  text
    .split(/\n{2,}/)
    .map(unlinked)
    .map((block) => block.replace(/[<>&"]/g, (c) => `&#${c.charCodeAt(0)};`))
    .map((block) => `<p>${block.replace(/\n/g, "<br>")}</p>`)
    .join("");

const placeholder = (hint: string): string =>
  `<p class="text-faint">${hint.replace(/[<>&]/g, "")}</p>`;
