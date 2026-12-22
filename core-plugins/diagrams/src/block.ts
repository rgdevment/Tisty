import "./page.css";
import { call, hello, onChanged, onLook } from "./bridge";
import { drawing } from "./drawing";
import { exportChoices } from "./exports";
import { wear } from "./look";
import { menu } from "./menu";
import { t } from "./own";

const TOLD_MS = 2_500;
// The frame takes the height Tisty gave it a moment after the answer.
const SETTLED_MS = 250;

const isDark = () => document.documentElement.dataset.theme === "dark";

const codeOf = (source: string) => {
  const pre = document.createElement("pre");
  const code = document.createElement("code");
  code.textContent = source;
  pre.append(code);
  return pre;
};

// What it shows, for Tisty to show large. It lies on white there, so a dark drawing brings its sheet under it.
const shotOf = (svg: SVGSVGElement, dark: boolean): string => {
  const shot = svg.cloneNode(true) as SVGSVGElement;
  const [x, y, wide, tall] = (svg.getAttribute("viewBox") ?? "0 0 800 600").trim().split(/[\s,]+/);
  shot.setAttribute("width", wide);
  shot.setAttribute("height", tall);
  if (dark) {
    const under = document.createElementNS("http://www.w3.org/2000/svg", "rect");
    const ground = getComputedStyle(document.documentElement).getPropertyValue("--tisty-sheet");
    for (const [name, value] of Object.entries({ x, y, width: wide, height: tall }))
      under.setAttribute(name, value);
    under.setAttribute("fill", ground.trim() || "#232326");
    shot.prepend(under);
  }
  return new XMLSerializer().serializeToString(shot);
};

async function start() {
  const met = await hello();
  wear(met.look);
  const read = await call("block.get", {});
  let { source } = read;
  const figure = document.createElement("figure");
  figure.className = "diagram fresh";
  // Tisty opens this page once the pointer is over it, so its buttons already come late and do not fade in that first time.
  document.documentElement.addEventListener(
    "pointerleave",
    () => figure.classList.remove("fresh"),
    { once: true },
  );
  const sheet = document.createElement("div");
  sheet.className = "diagram-sheet";
  const bar = document.createElement("div");
  bar.className = "diagram-bar";
  const said = document.createElement("output");
  const button = (press: (one: HTMLButtonElement) => void) => {
    const one = document.createElement("button");
    one.type = "button";
    one.addEventListener("click", () => press(one));
    return one;
  };
  let telling = 0;
  const tell = (words: string) => {
    said.textContent = words;
    clearTimeout(telling);
    telling = window.setTimeout(() => said.replaceChildren(), TOLD_MS);
  };
  let tallest = 0;
  let wanted = 0;
  // Tisty may hold the frame shorter than its drawing, whose end is then reached by scrolling.
  const reached = () => {
    document.body.style.overflowY = innerHeight < wanted ? "auto" : "";
  };
  window.addEventListener("resize", reached);
  const hasRoom = () => figure.getBoundingClientRect().width > 0;
  let waiting: (() => void)[] = [];
  // Mermaid measures its words where they lie, and in a page not laid out they all measure nothing.
  const room = () => new Promise<void>((done) => waiting.push(done));
  const measured = () => {
    if (!hasRoom()) return;
    for (const done of waiting) done();
    waiting = [];
    wanted = Math.ceil(Math.max(figure.getBoundingClientRect().height, tallest));
    void call("block.resize", { height: wanted }).then(
      () => setTimeout(reached, SETTLED_MS),
      () => {},
    );
  };
  const exporting = button((one) => {
    const card = menu(one, t("export"), exportChoices(source, isDark(), tell), () => {
      tallest = 0;
      measured();
    });
    // A menu cannot leave its frame, so the frame makes room for it while it is open.
    tallest = card.offsetTop + card.offsetHeight + 8;
    measured();
  });
  exporting.setAttribute("aria-haspopup", "menu");
  const opening = button(() => void call("block.open", {}).catch(() => {}));
  bar.append(said, exporting, ...(read.opens ? [opening] : []));

  const named = () => {
    exporting.textContent = t("export");
    opening.textContent = t("open");
  };
  let asked = 0;
  const draw = async (writing = false) => {
    asked += 1;
    const mine = asked;
    named();
    if (!hasRoom()) await room();
    if (mine !== asked) return;
    const svg = await drawing(source, isDark());
    // Words half written that draw nothing leave the last drawing.
    if (mine !== asked || (writing && svg === null)) return;
    figure.classList.toggle("drawn", svg !== null);
    if (svg === null) sheet.replaceChildren(codeOf(source));
    else sheet.innerHTML = svg;
    // The engine tells no change of size in a frame out of sight.
    measured();
    const there = sheet.querySelector("svg");
    await call("block.setDrawing", { svg: there && shotOf(there, isDark()) }).catch(() => {});
  };
  // Tisty answers a press as it does on its own drawings, so the page tells it and does nothing itself.
  const press = (clicks: 1 | 2) => void call("block.open", { clicks }).catch(() => {});
  sheet.addEventListener("click", (event) => {
    if (event.detail === 1 && getSelection()?.isCollapsed !== false) press(1);
  });
  sheet.addEventListener("dblclick", () => {
    getSelection()?.removeAllRanges();
    press(2);
  });
  onChanged((now) => {
    source = now;
    void draw(true);
  });
  figure.append(sheet, bar);
  document.body.append(figure);
  new ResizeObserver(measured).observe(figure);
  onLook((look) => {
    wear(look);
    void draw();
  });
  await draw();
}

void start();
