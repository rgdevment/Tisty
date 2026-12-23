import { createRoot } from "react-dom/client";
import type { Hello, Look } from "tisty-api";
import "./card.css";
import { call, hear, hello } from "./bridge";
import Card from "./card/Card";
import { wear } from "./look";
import { CARD_CHANGED, CARD_RESIZE, type CardTold } from "./provisional";

const TALLEST = 2400;
const UNSAID = -1;

type Met = Hello & { readonly card?: CardTold };

export async function start(into: HTMLElement): Promise<void> {
  const met: Met = await hello();
  let look: Look = met.look;
  let card = met.card;
  let turn = 0;
  const root = createRoot(into);
  let height = UNSAID;
  const measure = () => {
    const whole = Math.ceil(into.getBoundingClientRect().height);
    const now = Math.min(whole, TALLEST);
    document.body.classList.toggle("taller", whole > TALLEST);
    if (now === height) return;
    height = now;
    call(CARD_RESIZE, { height: now }).catch(() => {
      if (height === now) height = UNSAID;
    });
  };
  const draw = () => {
    if (!card) return;
    root.render(
      <Card
        told={card}
        turn={turn}
        permissions={met.permissions}
        language={look.language}
        onDrawn={measure}
      />,
    );
  };
  hear<Look>("look.changed", (next) => {
    look = next;
    wear(look);
    draw();
  });
  hear<CardTold>(CARD_CHANGED, (next) => {
    card = next;
    turn += 1;
    height = UNSAID;
    draw();
  });
  // A page with no height is slowed down, so its first size is measured as it is drawn and not told by this.
  new ResizeObserver(() => height !== UNSAID && measure()).observe(into);
  wear(look);
  draw();
}

const into = document.getElementById("root");
if (into) void start(into);
