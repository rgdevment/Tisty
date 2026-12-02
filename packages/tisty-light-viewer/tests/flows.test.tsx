import { cleanup, render, screen, waitFor } from "@solidjs/testing-library";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../src/App";
import type { Opened } from "../src/host";
import { dictionaryFor } from "../src/words";

const host = vi.hoisted(() => ({
  opened: vi.fn(),
  theRest: vi.fn(),
  source: vi.fn(),
  facts: vi.fn(),
  editCopy: vi.fn(),
  editAsked: vi.fn(),
  shown: vi.fn(),
  openLink: vi.fn(),
  reveal: vi.fn(),
  themed: vi.fn(),
  pictureNear: vi.fn(),
  pictureFar: vi.fn(),
  follow: vi.fn(),
  cardsOf: vi.fn(),
  showDoc: vi.fn(),
  showTask: vi.fn(),
  openAttached: vi.fn(),
  plain: vi.fn(),
  address: vi.fn(),
  copied: vi.fn(),
  drawsHeic: vi.fn(),
}));
const drawing = vi.hoisted(() => ({ diagrams: vi.fn(), readAs: vi.fn() }));

vi.mock("../src/host", () => host);
vi.mock("../src/drawing", () => drawing);

const PATH = "C:/Descargas/notas.md";
const jumped: string[] = [];

const drawn = (first = '<h2 id="one">One</h2><h2 id="two">Two</h2><p>all</p>'): Opened => ({
  kind: "drawn",
  name: "notas.md",
  place: "Descargas",
  path: PATH,
  own: false,
  first,
  more: false,
  heads: [
    { level: 2, said: "One", id: "one" },
    { level: 2, said: "Two", id: "two" },
  ],
});

const button = (name: string | RegExp) => screen.findByRole("button", { name });
const menuItem = (name: RegExp) => screen.findByRole("menuitem", { name });
const pressed = (init: KeyboardEventInit) =>
  window.dispatchEvent(new KeyboardEvent("keydown", init));

const open = async (one: Opened = drawn()) => {
  host.opened.mockResolvedValue(one);
  const close = vi.fn();
  render(() => <App asked="es" dictionary={SPANISH} close={close} />);
  await waitFor(() => expect(host.shown).toHaveBeenCalled());
  return close;
};

const page = () => document.querySelector(".page") as HTMLElement;

const placedAt = (id: string, top: number) => {
  (document.getElementById(id) as HTMLElement).getBoundingClientRect = () => ({ top }) as DOMRect;
};

beforeEach(() => {
  vi.clearAllMocks();
  localStorage.clear();
  sessionStorage.clear();
  host.facts.mockResolvedValue({ wrote: 1_700_000_000, bytes: 3 * 1024 * 1024 });
  host.editAsked.mockResolvedValue(() => {});
  host.themed.mockResolvedValue(undefined);
  host.shown.mockResolvedValue(undefined);
  host.theRest.mockResolvedValue([]);
  host.reveal.mockResolvedValue(undefined);
  host.follow.mockResolvedValue(undefined);
  host.drawsHeic.mockResolvedValue(false);
  drawing.diagrams.mockResolvedValue(undefined);
  drawing.readAs.mockReturnValue({ kept: [], drawn: Promise.resolve() });
  window.print = vi.fn();
  jumped.length = 0;
  Element.prototype.scrollIntoView = function (this: Element) {
    jumped.push(this.id);
  };
});

afterEach(() => {
  cleanup();
  document.documentElement.classList.remove("dark");
  delete document.documentElement.dataset.theme;
  vi.unstubAllGlobals();
});

const SPANISH = await dictionaryFor("es");

describe("the menu", () => {
  it("sizes the text each way and back, within its limits", async () => {
    await open();
    const size = async (name: RegExp) => {
      (await button("Más")).click();
      (await menuItem(name)).click();
      return page().style.getPropertyValue("zoom");
    };
    expect(await size(/más grande/)).toBe("1.1");
    expect(await size(/normal/)).toBe("1");
    expect(await size(/más pequeño/)).toBe("0.9");
    for (let at = 0; at < 8; at++) pressed({ key: "-", ctrlKey: true });
    await waitFor(() => expect(page().style.getPropertyValue("zoom")).toBe("0.8"));
  });

  it("copies what was written through the app, as a packaged window has no browser clipboard", async () => {
    vi.stubGlobal("navigator", {});
    host.copied.mockResolvedValue(undefined);
    host.plain.mockResolvedValue("# written");
    await open();
    (await button("Más")).click();
    (await menuItem(/Copiar/)).click();
    await waitFor(() => expect(host.copied).toHaveBeenCalledWith("# written"));
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("offers no search where nothing was drawn to search", async () => {
    await open({
      kind: "missed",
      name: "notas.md",
      place: "Descargas",
      path: PATH,
      own: false,
      refusal: { code: "cannotRead" },
    });
    (await button("Más")).click();
    await menuItem(/Imprimir/);
    expect(screen.queryByRole("menuitem", { name: /Buscar/ })).toBeNull();
    cleanup();
    await open(drawn(""));
    await screen.findByText("Este archivo está vacío.");
    (await button("Más")).click();
    await menuItem(/Imprimir/);
    expect(screen.queryByRole("menuitem", { name: /Buscar/ })).toBeNull();
    pressed({ key: "f", ctrlKey: true });
    await new Promise((settle) => setTimeout(settle, 50));
    expect(screen.queryByRole("searchbox")).toBeNull();
  });

  it("offers no link to a stranger's file, which Tisty has no address for", async () => {
    await open();
    (await button("Más")).click();
    await menuItem(/Imprimir/);
    expect(screen.queryByRole("menuitem", { name: /Copiar enlace/ })).toBeNull();
    expect(host.address).not.toHaveBeenCalled();
  });

  it("shows the folder, and says so when it cannot", async () => {
    await open();
    (await button("Más")).click();
    (await menuItem(/carpeta/)).click();
    await waitFor(() => expect(host.reveal).toHaveBeenCalledWith(PATH));
    host.reveal.mockRejectedValue({ code: "internal" });
    (await button("Más")).click();
    (await menuItem(/carpeta/)).click();
    expect((await screen.findByRole("alert")).textContent).toContain("No se pudo hacer");
  });

  it("prints, and finds from itself", async () => {
    await open();
    (await button("Más")).click();
    (await menuItem(/Imprimir/)).click();
    await waitFor(() => expect(window.print).toHaveBeenCalled());
    (await button("Más")).click();
    (await menuItem(/Buscar/)).click();
    expect(await screen.findByRole("searchbox")).toBeTruthy();
  });

  it("goes away when pressed outside, and stays when pressed inside", async () => {
    await open();
    (await button("Más")).click();
    const menu = await screen.findByRole("menu");
    menu.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    expect(screen.queryByRole("menu")).not.toBeNull();
    page().dispatchEvent(new MouseEvent("pointerdown", { bubbles: true }));
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
  });
});

describe("Escape", () => {
  it("leaves what is on top, one thing at a time", async () => {
    host.source.mockResolvedValue("# written");
    await open();
    (await button("Ver Markdown")).click();
    await waitFor(() => expect(document.querySelector(".written")).not.toBeNull());
    pressed({ key: "f", ctrlKey: true });
    await screen.findByRole("searchbox");
    (await button("Más")).click();
    await screen.findByRole("menu");

    pressed({ key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("menu")).toBeNull());
    expect(screen.queryByRole("searchbox")).not.toBeNull();
    pressed({ key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("searchbox")).toBeNull());
    expect(document.querySelector(".written")).not.toBeNull();
    pressed({ key: "Escape" });
    await waitFor(() => expect(document.querySelector(".written")).toBeNull());
  });

  it("folds the panels that came over the page", async () => {
    await open();
    (await button("Índice y detalles")).click();
    await waitFor(() =>
      expect(document.querySelector(".panels")?.hasAttribute("data-open")).toBe(true),
    );
    pressed({ key: "Escape" });
    await waitFor(() =>
      expect(document.querySelector(".panels")?.hasAttribute("data-open")).toBe(false),
    );
  });
});

describe("the bar", () => {
  it("leaves the window's buttons to the system, and still closes by keys", async () => {
    const close = await open();
    await button("Editar");
    expect(screen.queryByRole("button", { name: "Minimizar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Maximizar" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Cerrar" })).toBeNull();
    pressed({ key: "w", ctrlKey: true });
    expect(close).toHaveBeenCalled();
  });

  it("changes the theme, remembers it and draws the diagrams again once the page is whole", async () => {
    await open();
    await waitFor(() => expect(drawing.readAs).toHaveBeenCalled());
    (await button("Cambiar el tema")).click();
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(localStorage.getItem("tisty.viewer.theme")).toBe("dark");
    expect(host.themed).toHaveBeenLastCalledWith(true);
    await waitFor(() => expect(drawing.diagrams).toHaveBeenCalled());
    pressed({ key: "L", ctrlKey: true, shiftKey: true });
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("offers the way back only when there is one", async () => {
    await open();
    await button("Editar");
    expect(screen.queryByRole("button", { name: "Volver" })).toBeNull();
    cleanup();
    vi.stubGlobal("location", { reload: vi.fn(), search: "" });
    sessionStorage.setItem("tisty.viewer.behind", JSON.stringify(["C:/antes.md"]));
    await open();
    (await button("Volver")).click();
    await waitFor(() => expect(host.follow).toHaveBeenCalledWith("C:/antes.md"));
    await waitFor(() => expect(location.reload).toHaveBeenCalled());
  });
});

describe("the index", () => {
  it("jumps at once, leaving what was written if it was showing", async () => {
    host.source.mockResolvedValue("# written");
    await open();
    (await button("Ver Markdown")).click();
    await waitFor(() => expect(document.querySelector(".written")).not.toBeNull());
    (await button("Two")).click();
    await waitFor(() => expect(document.querySelector(".written")).toBeNull());
    await waitFor(() => expect(jumped).toContain("two"));
  });

  it("marks the section being read as the page scrolls", async () => {
    await open();
    placedAt("one", -100);
    placedAt("two", 50);
    window.dispatchEvent(new Event("scroll"));
    window.dispatchEvent(new Event("scroll"));
    const two = await button("Two");
    await waitFor(() => expect(two.getAttribute("aria-current")).toBe("location"));
    placedAt("two", 5000);
    window.dispatchEvent(new Event("scroll"));
    await waitFor(() => expect(two.getAttribute("aria-current")).toBeNull());
  });

  it("marks the last section at the very end of the page", async () => {
    await open();
    placedAt("one", 5000);
    placedAt("two", 5000);
    vi.spyOn(window, "scrollY", "get").mockReturnValue(100);
    Object.defineProperty(document.documentElement, "scrollHeight", {
      configurable: true,
      value: 100,
    });
    window.dispatchEvent(new Event("scroll"));
    const two = await button("Two");
    await waitFor(() => expect(two.getAttribute("aria-current")).toBe("location"));
    delete (document.documentElement as unknown as Record<string, unknown>).scrollHeight;
    vi.restoreAllMocks();
  });

  it("keeps the section being read in sight inside its own list", async () => {
    await open();
    const list = document.querySelector(".index") as HTMLElement;
    Object.defineProperty(list, "clientHeight", { configurable: true, value: 100 });
    Object.defineProperty(list.children[1], "offsetTop", { configurable: true, value: 300 });
    placedAt("one", -500);
    placedAt("two", 0);
    window.dispatchEvent(new Event("scroll"));
    await waitFor(() => expect(list.scrollTop).toBe(250));
    list.scrollTop = 40;
    window.dispatchEvent(new Event("scroll"));
    await new Promise((done) => requestAnimationFrame(done));
    expect(list.scrollTop).toBe(40);
  });

  it("goes from heading to heading by keys", async () => {
    await open();
    await waitFor(() => expect(drawing.readAs).toHaveBeenCalled());
    placedAt("one", 40);
    placedAt("two", 500);
    pressed({ key: "ArrowDown", altKey: true });
    expect(jumped).toContain("two");
    pressed({ key: "ArrowUp", altKey: true });
    expect(jumped).toContain("one");
  });
});

describe("the height of the page", () => {
  it("stops being a guess for every block, without blocking on a long page", async () => {
    const blocks = Array.from({ length: 450 }, (_, at) => `<p>${at}</p>`).join("");
    await open(drawn(blocks));
    await waitFor(() => {
      const all = Array.from(page().children) as HTMLElement[];
      expect(all).toHaveLength(450);
      expect(all.every((one) => one.style.contentVisibility === "visible")).toBe(true);
    });
  });
});

describe("the details", () => {
  it("say the folder, the size, the date and the file's own properties", async () => {
    await open(
      drawn(
        '<dl class="front"><div><dt>title</dt><dd>Mi nota</dd></div></dl><h2 id="one">One</h2>',
      ),
    );
    expect(await screen.findByText("3.0 MB")).toBeTruthy();
    expect(screen.getByText("Descargas", { selector: "dd" })).toBeTruthy();
    expect(screen.getByText("Mi nota", { selector: ".facts dd" })).toBeTruthy();
    expect(screen.getByText(new Date(1_700_000_000_000).toLocaleDateString("es"))).toBeTruthy();
  });

  it("say a small file's size in its own unit", async () => {
    host.facts.mockResolvedValue({ wrote: null, bytes: 512 });
    await open();
    expect(await screen.findByText("512 B")).toBeTruthy();
    host.facts.mockResolvedValue({ wrote: null, bytes: 2048 });
    cleanup();
    await open();
    expect(await screen.findByText("2 KB")).toBeTruthy();
  });
});

describe("coming back to a file", () => {
  it("returns to the block it was left at", async () => {
    localStorage.setItem("tisty.viewer.places", JSON.stringify({ [PATH]: 1 }));
    await open();
    await waitFor(() => expect(jumped).toContain("two"));
  });

  it("goes to the anchor a link asked for before the place it was left at", async () => {
    localStorage.setItem("tisty.viewer.places", JSON.stringify({ [PATH]: 1 }));
    sessionStorage.setItem("tisty.viewer.arriving", "one");
    await open();
    await waitFor(() => expect(jumped).toContain("one"));
    expect(jumped).not.toContain("two");
  });

  it("writes down where the reading is, but not while the source is showing", async () => {
    host.source.mockResolvedValue("# written");
    await open();
    await waitFor(() => expect(drawing.readAs).toHaveBeenCalled());
    (document.querySelector("#two + p") as HTMLElement).getBoundingClientRect = () =>
      ({ bottom: 500 }) as DOMRect;
    placedAt("one", -50);
    (document.getElementById("one") as HTMLElement).getBoundingClientRect = () =>
      ({ bottom: 10 }) as DOMRect;
    (document.getElementById("two") as HTMLElement).getBoundingClientRect = () =>
      ({ bottom: 200 }) as DOMRect;
    window.dispatchEvent(new Event("scroll"));
    await waitFor(
      () =>
        expect(JSON.parse(localStorage.getItem("tisty.viewer.places") ?? "{}")).toEqual({
          [PATH]: 1,
        }),
      { timeout: 1500 },
    );
    (await button("Ver Markdown")).click();
    await waitFor(() => expect(document.querySelector(".written")).not.toBeNull());
    localStorage.clear();
    window.dispatchEvent(new Event("scroll"));
    await new Promise((done) => setTimeout(done, 400));
    expect(localStorage.getItem("tisty.viewer.places")).toBeNull();
  });
});

describe("a file that did not open", () => {
  const missed: Opened = {
    kind: "missed",
    name: "notas.md",
    place: "Descargas",
    path: PATH,
    own: false,
    refusal: { code: "cannotRead" },
  };

  it("says so, shows its folder and tries again", async () => {
    const reload = vi.fn();
    vi.stubGlobal("location", { reload, search: "" });
    await open(missed);
    expect(await screen.findByText(/No se pudo leer/)).toBeTruthy();
    (await button("Mostrar en la carpeta")).click();
    await waitFor(() => expect(host.reveal).toHaveBeenCalledWith(PATH));
    (await button("Intentar de nuevo")).click();
    expect(reload).toHaveBeenCalled();
  });
});

describe("searching", () => {
  it("steps through what it found, around and back", async () => {
    const painted = new Map<string, unknown>();
    vi.stubGlobal("CSS", { highlights: painted });
    vi.stubGlobal(
      "Highlight",
      class {
        ranges: unknown[];
        constructor(...ranges: unknown[]) {
          this.ranges = ranges;
        }
      },
    );
    await open(drawn("<p>dos y dos</p><p>tres</p>"));
    pressed({ key: "f", ctrlKey: true });
    const field = (await screen.findByRole("searchbox")) as HTMLInputElement;
    const typed = (said: string) => {
      field.value = said;
      field.dispatchEvent(new InputEvent("input", { bubbles: true }));
    };
    const count = () => screen.findByRole("status");

    typed("dos");
    await waitFor(async () => expect((await count()).textContent).toBe("1 / 2"));
    expect((painted.get("tisty-found") as { ranges: unknown[] }).ranges).toHaveLength(2);
    (await button("Siguiente")).click();
    await waitFor(async () => expect((await count()).textContent).toBe("2 / 2"));
    field.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    await waitFor(async () => expect((await count()).textContent).toBe("1 / 2"));
    (await button("Anterior")).click();
    await waitFor(async () => expect((await count()).textContent).toBe("2 / 2"));
    field.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Enter", shiftKey: true, bubbles: true }),
    );
    await waitFor(async () => expect((await count()).textContent).toBe("1 / 2"));

    typed("nada");
    await waitFor(async () => expect((await count()).textContent).toBe("Sin resultados"));
    (await button("Siguiente")).click();
    typed("");
    await waitFor(() => expect(screen.queryByRole("status")).toBeNull());
    (document.querySelector('.finder [aria-label="Cerrar"]') as HTMLElement).click();
    await waitFor(() => expect(screen.queryByRole("searchbox")).toBeNull());
    expect(painted.size).toBe(0);
  });
});

describe("a document of one's own", () => {
  const FILE = "ab12-0001";
  const own = (first = "<h1>Riego</h1><p>all</p>"): Opened => ({
    ...drawn(first),
    name: "Riego",
    place: "Casa",
    path: FILE,
    own: true,
  });

  it("is drawn as a document, and edited in the main window rather than copied", async () => {
    host.showDoc.mockResolvedValue(undefined);
    await open(own());
    expect(page().classList.contains("as-written")).toBe(false);
    expect(screen.queryByText(/Editas una copia/)).toBeNull();
    (await button("Editar")).click();
    await waitFor(() => expect(host.showDoc).toHaveBeenCalledWith(FILE));
    expect(host.editCopy).not.toHaveBeenCalled();
  });

  it("offers no folder to show it in, as it lives in Tisty", async () => {
    await open(own());
    (await button("Más")).click();
    await menuItem(/Imprimir/);
    expect(screen.queryByRole("menuitem", { name: /carpeta/ })).toBeNull();
  });

  it("copies its own link from the menu, exactly as the app gives it", async () => {
    vi.stubGlobal("navigator", {});
    host.copied.mockResolvedValue(undefined);
    host.address.mockResolvedValue("tisty://doc/casa/riego?id=ab12-0001");
    await open(own());
    (await button("Más")).click();
    (await menuItem(/Copiar enlace/)).click();
    await waitFor(() =>
      expect(host.copied).toHaveBeenCalledWith("tisty://doc/casa/riego?id=ab12-0001"),
    );
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("says so when its link could not be had", async () => {
    host.address.mockRejectedValue({ code: "internal" });
    await open(own());
    (await button("Más")).click();
    (await menuItem(/Copiar enlace/)).click();
    expect((await screen.findByRole("alert")).textContent).toContain("No se pudo hacer");
  });

  it("hands the address of another document to the app when it is pressed in the page", async () => {
    host.openLink.mockResolvedValue(undefined);
    const href = "tisty://doc/casa/huerta?id=ab12-0009";
    await open(own(`<p><a href="${href}">Huerta</a> <a href="tisty://open?path=x">Otra</a></p>`));
    (await screen.findByText("Huerta")).click();
    await waitFor(() => expect(host.openLink).toHaveBeenCalledWith(href));
    (await screen.findByText("Otra")).click();
    expect(host.openLink).toHaveBeenCalledTimes(1);
    expect(host.showDoc).not.toHaveBeenCalled();
    expect(host.openAttached).not.toHaveBeenCalled();
  });

  it("lays its document cards as the core draws them, and leaves a cited task as its words", async () => {
    host.cardsOf.mockImplementation(async (asked: { id: string }[]) =>
      asked.map(
        (one) => `<span class="doc-card is-doc" data-doc="${one.id}">${one.id} dibujada</span>`,
      ),
    );
    await open(
      own(
        '<p><a class="card" data-doc="f2">x</a></p><p><a class="card" data-task="T1">y</a></p>' +
          '<p>Ver <a class="card" data-doc="f3">z</a> hoy</p>',
      ),
    );
    await waitFor(() =>
      expect(document.querySelector(".page > p > .doc-card")?.textContent).toBe("f2 dibujada"),
    );
    expect(host.cardsOf).toHaveBeenCalledWith([
      { kind: "doc", id: "f2", words: "x" },
      { kind: "doc", id: "f3", words: "z" },
    ]);
    expect(document.querySelectorAll(".doc-card")).toHaveLength(1);
    expect(document.querySelector('a.card[data-task="T1"]')?.textContent).toBe("y");
    const reading = drawing.readAs.mock.calls.at(-1)?.[1];
    expect(reading.sites).toEqual({});
    expect(reading.brought).toBeTypeOf("function");
  });

  it("from a stranger's file, hands the address of a document to the app and leaves the rest", async () => {
    host.openLink.mockResolvedValue(undefined);
    const href = "tisty://doc/casa/huerta?id=ab12-0009";
    await open(drawn(`<p><a href="${href}">Huerta</a> <a href="tisty://open?path=x">Otra</a></p>`));
    (await screen.findByText("Huerta")).click();
    await waitFor(() => expect(host.openLink).toHaveBeenCalledWith(href));
    (await screen.findByText("Otra")).click();
    expect(host.openLink).toHaveBeenCalledTimes(1);
    expect(host.showDoc).not.toHaveBeenCalled();
    expect(host.follow).not.toHaveBeenCalled();
  });

  it("from a stranger's file, draws no web card, attachment card or widget", async () => {
    await open();
    await waitFor(() => expect(drawing.readAs).toHaveBeenCalled());
    const reading = drawing.readAs.mock.calls.at(-1)?.[1];
    expect(reading.sites).toBeUndefined();
    expect(reading.brought).toBeUndefined();
  });

  it("is read again on coming back only when it was edited meanwhile", async () => {
    const reload = vi.fn();
    vi.stubGlobal("location", { reload, search: "" });
    await open(own());
    await waitFor(() => expect(host.facts).toHaveBeenCalledTimes(1));
    await screen.findByText("Modificado");
    window.dispatchEvent(new FocusEvent("focus"));
    await waitFor(() => expect(host.facts).toHaveBeenCalledTimes(2));
    expect(reload).not.toHaveBeenCalled();
    host.facts.mockResolvedValue({ wrote: 1_700_000_100, bytes: 10 });
    window.dispatchEvent(new FocusEvent("focus"));
    await waitFor(() => expect(reload).toHaveBeenCalled());
  });

  it("is never read again on coming back to a stranger's file", async () => {
    await open();
    await screen.findByText("Modificado");
    window.dispatchEvent(new FocusEvent("focus"));
    expect(host.facts).toHaveBeenCalledTimes(1);
  });

  it("says an empty document is empty, not a file", async () => {
    await open(own(""));
    expect(await screen.findByText("Este documento está vacío.")).toBeTruthy();
  });
});
