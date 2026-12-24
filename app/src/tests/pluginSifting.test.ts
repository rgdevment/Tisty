import { beforeEach, describe, expect, it } from "vitest";
import type { Row, Shelved } from "../api/pluginKeeping";
import { adopt, t } from "../locales";
import {
  filedUnder,
  installedFor,
  NOTHING_SOUGHT,
  type Sought,
  shelvedFor,
} from "../plugins/sifting";

const entry = (id: string, over: Partial<Shelved> = {}): Shelved => ({
  id,
  name: id,
  version: "1.0.0",
  on: "2026-12-01",
  description: null,
  author: "Ana Rojas",
  categories: [],
  keywords: [],
  also: [],
  official: false,
  carried: false,
  permissions: [],
  installed: null,
  another: null,
  opens: true,
  newest: null,
  ...over,
});

const all = [
  entry("Tablero", {
    description: "Tus tareas en columnas",
    categories: ["planning"],
    keywords: ["Árbol"],
    also: ["Board", "columns"],
    on: "2026-12-10",
  }),
  entry("Diario de viaje", { categories: ["personal", "writing"], author: "Leo Paz" }),
  entry("Apuntes", { description: "Va con tu diario", categories: ["writing"], on: "2026-12-20" }),
];

const ids = (sought: Partial<Sought>) =>
  shelvedFor(all, { ...NOTHING_SOUGHT, ...sought }).map((one) => one.id);

beforeEach(() => adopt("es"));

describe("what is sought in the community", () => {
  it("comes whole and by name while nothing is asked", () => {
    expect(ids({ asked: "  " })).toEqual(["Apuntes", "Diario de viaje", "Tablero"]);
  });

  it("is found by its keywords, category, description, author and the words it has in English", () => {
    expect(ids({ asked: "arbol" })).toEqual(["Tablero"]);
    expect(ids({ asked: "planificacion" })).toEqual(["Tablero"]);
    expect(ids({ asked: "COLUMNAS" })).toEqual(["Tablero"]);
    expect(ids({ asked: "leo" })).toEqual(["Diario de viaje"]);
    expect(ids({ asked: "board" })).toEqual(["Tablero"]);
  });

  it("needs every word, wherever each one is", () => {
    expect(ids({ asked: "tablero ana" })).toEqual(["Tablero"]);
    expect(ids({ asked: "tablero leo" })).toEqual([]);
  });

  it("puts first the ones found by their name", () => {
    expect(ids({ asked: "diario" })).toEqual(["Diario de viaje", "Apuntes"]);
  });

  it("is held to one category, and put the newest first when asked", () => {
    expect(ids({ category: "writing" })).toEqual(["Apuntes", "Diario de viaje"]);
    expect(ids({ order: "recent" })).toEqual(["Apuntes", "Tablero", "Diario de viaje"]);
  });

  it("offers only the categories that hold something, and none it does not know", () => {
    expect(filedUnder([...all, entry("x", { categories: ["weather", "toString"] })])).toEqual([
      ["writing", 2],
      ["planning", 1],
      ["personal", 1],
    ]);
    expect(ids({ asked: "x" })).toEqual([]);
    expect(shelvedFor([entry("x", { categories: ["toString"] })], NOTHING_SOUGHT)).toHaveLength(1);
  });
});

describe("what is sought among the installed", () => {
  const row = (name: string, says: Partial<NonNullable<Row["says"]>> | null) =>
    ({
      id: name,
      name,
      says: says && { description: "", author: "Ana", icon: null, ...says },
    }) as Row;
  const rows = [
    row("Clima", { categories: ["personal"], keywords: ["lluvia"] }),
    row("Reloj", { description: "Mide el tiempo" }),
    row("Perdido", null),
  ];
  const names = (sought: Partial<Sought>) =>
    installedFor(rows, { ...NOTHING_SOUGHT, ...sought }).map((one) => one.name);

  it("is found by what its package says, and by its name when the package says nothing", () => {
    expect(names({ asked: "lluvia" })).toEqual(["Clima"]);
    expect(names({ asked: "tiempo" })).toEqual(["Reloj"]);
    expect(names({ asked: "perdido" })).toEqual(["Perdido"]);
    expect(names({ category: "personal" })).toEqual(["Clima"]);
  });

  it("finds one of Tisty's own by the words its row shows", () => {
    const own = { ...rows[0], id: "brainsty", name: "Brainsty", official: true };
    const shown = t("welcomePluginBrainWhy").split(" ").slice(0, 4).join(" ");

    const found = installedFor([own], { ...NOTHING_SOUGHT, asked: shown });
    expect(found.map((one) => one.name)).toEqual(["Brainsty"]);
  });
});
