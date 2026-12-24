// The frame takes the height Tisty gave it a moment after the answer.
const SETTLED_MS = 250;

export interface Room {
  /** Looks again at how tall the figure is, and asks for that. */
  measure(): void;
  /** Waits until the figure lies somewhere: Mermaid measures its words there, and with no room they all measure nothing. */
  given(): Promise<void>;
  /** Asks for at least this height, whatever the figure needs. */
  atLeast(height: number): void;
}

/** Keeps the page as tall as its figure, asking `fit` for it each time that changes. */
export function roomFor(figure: HTMLElement, fit: (height: number) => Promise<void>): Room {
  let least = 0;
  let wanted = 0;
  let waiting: (() => void)[] = [];
  const isThere = () => figure.getBoundingClientRect().width > 0;
  // Tisty may hold the frame shorter than its drawing, whose end is then reached by scrolling.
  const reach = () => {
    document.body.style.overflowY = innerHeight < wanted ? "auto" : "";
  };
  const measure = () => {
    if (!isThere()) return;
    for (const done of waiting) done();
    waiting = [];
    wanted = Math.ceil(Math.max(figure.getBoundingClientRect().height, least));
    fit(wanted).then(
      () => setTimeout(reach, SETTLED_MS),
      () => {},
    );
  };
  window.addEventListener("resize", reach);
  new ResizeObserver(measure).observe(figure);
  return {
    measure,
    given: () => (isThere() ? Promise.resolve() : new Promise((done) => waiting.push(done))),
    atLeast(height) {
      least = height;
      measure();
    },
  };
}
