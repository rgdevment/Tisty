import type { BlockDrawArgs, Drawing, Look } from "tisty-api";
import { beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), onLook: vi.fn(), draws: vi.fn() }));
const drawn = vi.hoisted(() => ({ drawing: vi.fn() }));
vi.mock("../src/bridge", () => bridge);
vi.mock("../src/drawing", () => drawn);

const NS = "http://www.w3.org/2000/svg";
const look = (dark: boolean) => ({ theme: {}, dark, language: "en" }) as unknown as Look;
const asked = (extra: Partial<BlockDrawArgs> = {}): BlockDrawArgs => ({
  source: "sequenceDiagram\n  A->>B: hola\n",
  dark: false,
  width: 600,
  language: "mermaid",
  ...extra,
});

let answer: (asked: BlockDrawArgs) => Promise<Drawing>;

beforeEach(async () => {
  vi.resetModules();
  for (const one of [...Object.values(bridge), ...Object.values(drawn)]) one.mockReset();
  bridge.hello.mockResolvedValue({ look: look(false) });
  document.body.style.fontSize = "20px";
  document.documentElement.removeAttribute("data-theme");
  await import("../src/picture");
  answer = bridge.draws.mock.calls[0][0];
});

const sized = async (svg: string, width = 600, dark = false) => {
  drawn.drawing.mockResolvedValue(svg);
  const picture = await answer(asked({ width, dark }));
  const root = new DOMParser().parseFromString(picture.svg, "image/svg+xml").documentElement;
  return {
    picture,
    sent: picture.svg,
    wide: Number(root.getAttribute("width")),
    tall: Number(root.getAttribute("height")),
    viewBox: root.getAttribute("viewBox"),
  };
};

const own = (ems: number, viewBox = "0 0 160 50") =>
  `<svg xmlns="${NS}" data-margined="" style="--diagram-wide:${ems}em" viewBox="${viewBox}"><rect/></svg>`;
const kind = (said: string) =>
  `<svg xmlns="${NS}" aria-roledescription="${said}" viewBox="0 0 160 50"><rect/></svg>`;

describe("the page that draws the picture", () => {
  it("answers for what Tisty asks of it, and wears the look Tisty gave", async () => {
    await vi.waitFor(() => expect(document.documentElement.dataset.theme).toBe("light"));

    expect(bridge.draws).toHaveBeenCalledTimes(1);
    expect(bridge.onLook).toHaveBeenCalledTimes(1);
    expect(typeof bridge.onLook.mock.calls[0][0]).toBe("function");
  });

  it("answers the drawing at the size its viewBox says, whatever the room or the page's words", async () => {
    const picture = await sized(own(10));

    expect(picture).toMatchObject({ wide: 160, tall: 50, viewBox: "0 0 160 50" });
    expect(drawn.drawing).toHaveBeenCalledWith(asked().source, false);

    document.body.style.fontSize = "10px";
    expect(await sized(own(10), 150)).toMatchObject({ wide: 160, tall: 50 });
  });

  it("says its width in the page's letters from what the drawing names, and none when it names none", async () => {
    expect((await sized(own(10))).picture.letters).toBe(10);
    expect((await sized(own(12.5), 100)).picture.letters).toBe(12.5);

    const plain = `<svg xmlns="${NS}" viewBox="0 0 320 80"><rect/></svg>`;
    const answered = await sized(plain);
    expect(answered).toMatchObject({ wide: 320, tall: 80 });
    expect(answered.picture).not.toHaveProperty("letters");
  });

  it("counts Mermaid's own letters, a pixel larger than the page's, and the room the page leaves over them", async () => {
    const mermaid = `<svg xmlns="${NS}" style="--diagram-wide:30em" viewBox="0 0 480 90"><rect/></svg>`;
    const { picture } = await sized(mermaid);

    expect((picture.letters ?? 0) * 15).toBeCloseTo(480, 5);
    document.documentElement.style.setProperty("--words", "16px");
    expect((await sized(mermaid)).picture.letters).toBe(30);
    document.documentElement.style.removeProperty("--words");
    expect(picture).toHaveProperty("above", 32);
    expect((await sized(own(10))).picture).not.toHaveProperty("above");
  });

  it.each(["gantt", "xychart", "radar", "sankey", "pie", "quadrantChart"])(
    "asks for a %s to be seen whole in a narrower room",
    async (said) => {
      expect((await sized(kind(said))).picture.whole).toBe(true);
    },
  );

  it("does not ask it of a sequence diagram or of a drawing of its own", async () => {
    expect((await sized(kind("sequence"))).picture.whole).toBe(false);
    expect((await sized(kind("flowchart-v2"))).picture.whole).toBe(false);
    expect((await sized(own(10))).picture.whole).toBe(false);
  });

  it("draws for the dark look when it is asked for", async () => {
    await sized(own(10), 600, true);

    expect(drawn.drawing).toHaveBeenCalledWith(asked().source, true);
  });

  it("sends back a drawing that has no size to read as it is", async () => {
    for (const svg of [
      `<svg xmlns="${NS}"><rect/></svg>`,
      `<svg xmlns="${NS}" viewBox="0 0 0 50"></svg>`,
    ]) {
      drawn.drawing.mockResolvedValue(svg);
      expect((await answer(asked())).svg).toBe(svg);
    }
  });

  it("refuses words that draw nothing, so the block leaves as its code", async () => {
    drawn.drawing.mockResolvedValue(null);

    await expect(answer(asked({ source: "" }))).rejects.toThrow("unreadable");
  });

  it("waits for Tisty's hello before it draws anything", async () => {
    let met: (one: { look: Look }) => void = () => {};
    bridge.hello.mockReturnValue(new Promise((done) => (met = done)));
    vi.resetModules();
    await import("../src/picture");
    const waiting = bridge.draws.mock.calls.at(-1)?.[0] as typeof answer;
    drawn.drawing.mockResolvedValue(own(10));

    const done = vi.fn();
    void waiting(asked()).then(done);
    await new Promise((later) => setTimeout(later, 20));
    expect(drawn.drawing).not.toHaveBeenCalled();

    met({ look: look(false) });
    await vi.waitFor(() => expect(done).toHaveBeenCalled());
  });
});
