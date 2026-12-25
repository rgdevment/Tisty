import { useRef, useState } from "react";
import { fill, t, type Word } from "../locales";
import { CATEGORY_WORD, type Category, type Order, type Sought } from "../plugins/sifting";
import Glyph from "./Glyph";
import Menu, { type Choice } from "./Menu";
import type { Anchor } from "./menuKeys";
import { mild } from "./Rows";

const ORDER_WORD: Record<Order, Word> = { name: "pluginsByName", recent: "pluginsByRecent" };
const MENU_WIDE = 250;

interface Props {
  readonly sought: Sought;
  readonly onSought: (sought: Sought) => void;
  /** The categories that hold something, with how many. */
  readonly filed: readonly [Category, number][];
  /** Whether they can be put in another order too. */
  readonly orders?: boolean;
  readonly disabled?: boolean;
}

/** One button for what is shown and in which order. */
export default function PluginSift({ sought, onSought, filed, orders, disabled }: Props) {
  const button = useRef<HTMLButtonElement>(null);
  const [at, setAt] = useState<Anchor | null>(null);
  // The one chosen may have lost its last plugin, and it is let go of from here alone.
  const files = filed.length > 0 || sought.category !== null;
  if (!files && !orders) return null;
  const open = () => {
    const box = button.current?.getBoundingClientRect();
    if (box)
      setAt((was) =>
        was
          ? null
          : { x: box.right - MENU_WIDE, y: box.bottom + 4, top: box.top, right: box.right },
      );
  };
  const under = (category: Category | null, label: string, many?: number): Choice => ({
    key: category ?? "all",
    label,
    group: t("pluginsCategory"),
    on: sought.category === category,
    mark: many === undefined ? undefined : String(many),
    onPick: () => onSought({ ...sought, category }),
  });
  const said = t(sought.category ? CATEGORY_WORD[sought.category] : "pluginsEveryCategory");
  const order = t(ORDER_WORD[sought.order]);
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-label={orders ? fill("pluginsSiftNamed", said, order) : said}
        aria-haspopup="menu"
        aria-expanded={at !== null}
        disabled={disabled}
        onClick={open}
        className={`${mild} flex shrink-0 items-center gap-1.5`}
      >
        {said}
        <Glyph name="chevron" className="size-3 text-faint" />
      </button>
      {at && (
        <Menu
          at={at}
          label={t("pluginsCategory")}
          wide={MENU_WIDE}
          choices={[
            ...(files
              ? [
                  under(null, t("pluginsEveryCategory")),
                  ...filed.map(([one, many]) => under(one, t(CATEGORY_WORD[one]), many)),
                ]
              : []),
            ...(orders ? (["name", "recent"] as const) : []).map(
              (one): Choice => ({
                key: one,
                label: t(ORDER_WORD[one]),
                group: t("pluginsOrder"),
                on: sought.order === one,
                onPick: () => onSought({ ...sought, order: one }),
              }),
            ),
          ]}
          onClose={() => setAt(null)}
        />
      )}
    </>
  );
}
