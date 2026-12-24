import { made } from "../../sdk/draw.ts";
import { hueOf, shapeOf } from "../core/note.ts";
import type { Hung } from "../core/wall.ts";
import { flag } from "./dom.ts";
import { pin } from "./pin.ts";

export interface Pose {
  readonly shown: number;
  readonly lift: { readonly dx: number; readonly dy: number } | null;
  readonly target: boolean;
}

/** The paper of a note: its colour, its size, its tilt and what holds it, always the same for one idea. */
export function paper({ note: { heading }, nth, key }: Hung) {
  const shape = shapeOf(heading, nth);
  const kept = hueOf(heading);
  const nudge = shape.nudge * 6;
  const item = made("li", { className: "sticky" });
  Object.assign(item.dataset, {
    key,
    hue: kept >= 0 ? kept : shape.hue,
    wide: shape.wide,
    hold: shape.hold,
    pin: shape.pin,
  });
  item.style.marginTop = `${shape.drop * 10}px`;
  item.style.marginInline = `${shape.space * 5}px`;
  item.style.setProperty("--angle", `${shape.angle}deg`);
  item.style.setProperty("--along", `${shape.along}%`);
  const tape = () => made("span", { className: "hold", ariaHidden: "true" });

  return {
    item,
    hold: shape.hold === "pin" ? pin() : tape(),
    pose({ shown, lift, target }: Pose) {
      item.dataset.shown = String(shown);
      flag(item, "lifted", lift !== null);
      flag(item, "target", target);
      item.style.rotate = lift ? "0deg" : `${shape.tilt}deg`;
      item.style.translate = lift ? `${nudge + lift.dx}px ${lift.dy}px` : `${nudge}px 0`;
    },
  };
}
