import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { pictureOf, STARTS, startOf } from "../src/studio/read";

const LENT = () => new URL("@uses/mermaid@12/library.js", document.baseURI).href;

const SAMPLES = {
  flow: "flowchart LR\n  A[Start] --> B{OK?}\n  B -->|yes| C((End))\n  B -.-> D[(Base)]\n",
  mind: "mindmap\n  root((Idea))\n    One\n      Leaf\n    Two\n",
  er: "erDiagram\n  cliente {\n    int id PK\n    string nombre\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n",
  classes:
    "classDiagram\n  class Animal {\n    <<abstract>>\n    +String name\n  }\n  class Duck\n  Animal <|-- Duck : inherits\n",
};

let drawing: typeof import("../src/drawing").drawing;

beforeEach(async () => {
  vi.resetModules();
  drawing = (await import("../src/drawing")).drawing;
});

afterEach(() => {
  vi.doUnmock(LENT());
  vi.restoreAllMocks();
});

describe("what the plugin draws by hand", () => {
  const cases = [
    ...Object.entries(SAMPLES),
    ...STARTS.filter((kind) => pictureOf(startOf(kind, "en"))).map(
      (kind) => [`start ${kind}`, startOf(kind, "en")] as const,
    ),
  ];

  it("covers the four kinds the window works on, and leaves the other four starts to Mermaid", () => {
    expect(cases.filter(([name]) => name.startsWith("start ")).map(([name]) => name)).toEqual([
      "start mindmap",
      "start erDiagram",
      "start flowchart",
      "start classDiagram",
    ]);
    for (const kind of STARTS.filter((one) => !pictureOf(startOf(one, "en"))))
      expect(["bars", "pie", "gantt", "other"]).toContain(kind);
  });

  it("asks nothing of Mermaid for them", async () => {
    const lent = vi.fn(() => ({ default: { initialize: vi.fn(), render: vi.fn() } }));
    vi.doMock(LENT(), lent);

    for (const source of Object.values(SAMPLES)) await drawing(source, false);

    expect(lent).not.toHaveBeenCalled();
  });

  it("asks the lent Mermaid and gives its drawing when its own reader or drawing throws", async () => {
    vi.resetModules();
    vi.doMock("../src/studio/read", async (original) => ({
      ...(await original<typeof import("../src/studio/read")>()),
      svgOf: () => {
        throw new Error("cannot draw");
      },
    }));
    const lent = {
      default: {
        initialize: vi.fn(),
        render: vi.fn(async () => ({ svg: '<svg viewBox="0 0 160 50"></svg>' })),
      },
    };
    vi.doMock(LENT(), () => lent);

    const own = (await import("../src/drawing")).drawing;

    expect(await own(SAMPLES.flow, false)).toBe(
      '<svg style="--diagram-wide:10em" viewBox="0 0 160 50"></svg>',
    );
    expect(lent.default.render).toHaveBeenCalledWith(
      expect.stringMatching(/^diagram-\d+$/),
      SAMPLES.flow,
    );
    vi.doUnmock("../src/studio/read");
  });

  it("names its markers apart from one drawing to the next", async () => {
    const one = await drawing(SAMPLES.flow, false);
    const another = await drawing(SAMPLES.flow, false);

    expect(one?.match(/id="(diagram-\d+-[^"]+)"/)?.[1]).not.toBe(
      another?.match(/id="(diagram-\d+-[^"]+)"/)?.[1],
    );
  });
});

describe("what it leaves to the Mermaid Tisty lends", () => {
  const SEQUENCE = "sequenceDiagram\n  A->>B: hola\n";
  const mermaid = (render = vi.fn(async () => ({ svg: '<svg viewBox="0 0 160 50"></svg>' }))) => {
    const lent = { default: { initialize: vi.fn(), render } };
    vi.doMock(LENT(), () => lent);
    return lent.default;
  };

  it("asks for the lent address, draws with the look asked, and sizes the drawing in the page's words", async () => {
    const lent = mermaid();

    const light = await drawing(SEQUENCE, false);
    const dark = await drawing(SEQUENCE, true);

    expect(light).toBe('<svg style="--diagram-wide:10em" viewBox="0 0 160 50"></svg>');
    expect(dark).toBe(light);
    expect(lent.initialize).toHaveBeenCalledTimes(2);
    const [first, second] = lent.initialize.mock.calls.map(([settings]) => settings);
    expect(first).toMatchObject({
      startOnLoad: false,
      securityLevel: "strict",
      suppressErrorRendering: true,
      maxTextSize: 32 * 1024,
      theme: "default",
      darkMode: false,
      htmlLabels: false,
    });
    expect(second).toMatchObject({ theme: "dark", darkMode: true });
    expect(lent.render).toHaveBeenNthCalledWith(
      1,
      expect.stringMatching(/^diagram-\d+$/),
      SEQUENCE,
    );
  });

  it("brings the words as they were written, not shrunk to a room", async () => {
    mermaid(
      vi.fn(async () => ({ svg: '<svg style="max-width: 160px" viewBox="0 0 320 80"></svg>' })),
    );

    expect(await drawing(SEQUENCE, false)).toBe(
      '<svg style="--diagram-wide:20em" viewBox="0 0 320 80"></svg>',
    );
  });

  it("draws nothing for empty words, words too long or naming too many parts, and never asks for Mermaid", async () => {
    const lent = mermaid();
    const links = `sequenceDiagram\n${"  A->>B: hola\n".repeat(600)}`;

    expect(await drawing("", false)).toBeNull();
    expect(await drawing(" \n\t ", true)).toBeNull();
    expect(await drawing(`sequenceDiagram\n  A->>B: ${"x".repeat(32 * 1024)}`, false)).toBeNull();
    expect(await drawing(links, false)).toBeNull();

    expect(lent.render).not.toHaveBeenCalled();
    expect(lent.initialize).not.toHaveBeenCalled();
  });

  it("draws words right at the caps and none past them", async () => {
    const lent = mermaid();
    const lines = (count: number) => `sequenceDiagram\n${"A->>B: x\n".repeat(count)}`;
    const head = "sequenceDiagram\n  A->>B: ";
    const long = (size: number) => head + "x".repeat(size - head.length);

    // A thousand parts are the lines and the links together.
    expect(await drawing(lines(499), false)).not.toBeNull();
    expect(await drawing(lines(500), false)).toBeNull();
    expect(await drawing(long(32 * 1024), false)).not.toBeNull();
    expect(await drawing(long(32 * 1024 + 1), false)).toBeNull();
    expect(lent.render).toHaveBeenCalledTimes(2);
  });

  it("answers null when Mermaid cannot be reached or cannot read the words, and tries again after", async () => {
    const render = vi
      .fn()
      .mockRejectedValueOnce(new Error("Parse error"))
      .mockResolvedValue({ svg: '<svg viewBox="0 0 160 50"></svg>' });
    mermaid(render);

    expect(await drawing("sequenceDiagram\n  A->>", false)).toBeNull();
    expect(await drawing(SEQUENCE, false)).not.toBeNull();
  });

  it("answers null when the lent address does not answer, and asks for it again the next time", async () => {
    vi.doMock(LENT(), () => {
      throw new Error("not lent");
    });
    expect(await drawing(SEQUENCE, false)).toBeNull();

    mermaid();
    expect(await drawing(SEQUENCE, false)).not.toBeNull();
  });

  it("draws one at a time, since Mermaid keeps a single configuration", async () => {
    const order: string[] = [];
    const holds: (() => void)[] = [];
    const render = vi.fn(
      (name: string) =>
        new Promise<{ svg: string }>((done) => {
          order.push(`start ${name}`);
          holds.push(() => {
            order.push(`end ${name}`);
            done({ svg: '<svg viewBox="0 0 160 50"></svg>' });
          });
        }),
    );
    mermaid(render);

    const first = drawing(SEQUENCE, false);
    const second = drawing("sequenceDiagram\n  B->>A: adios\n", true);
    await vi.waitFor(() => expect(holds).toHaveLength(1));
    await new Promise((done) => setTimeout(done, 20));
    expect(render).toHaveBeenCalledTimes(1);

    holds[0]();
    await first;
    await vi.waitFor(() => expect(holds).toHaveLength(2));
    holds[1]();
    await second;

    expect(order.map((one) => one.split(" ")[0])).toEqual(["start", "end", "start", "end"]);
  });

  it("does not let a drawing that failed stop the ones behind it", async () => {
    const render = vi
      .fn()
      .mockRejectedValueOnce(new Error("Parse error"))
      .mockResolvedValue({ svg: '<svg viewBox="0 0 160 50"></svg>' });
    mermaid(render);

    const [one, another] = await Promise.all([
      drawing("sequenceDiagram\n  A->>", false),
      drawing(SEQUENCE, false),
    ]);

    expect(one).toBeNull();
    expect(another).not.toBeNull();
  });
});
