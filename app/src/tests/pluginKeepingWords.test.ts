import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Asked, Card, Place } from "../api/pluginKeeping";
import { adopt, t } from "../locales";
import {
  canOf,
  firstPick,
  kept,
  mustPick,
  placed,
  reachSaid,
  refusedAs,
  taken,
  troubleOf,
  typeSaid,
  warningFor,
} from "../plugins/keeping";
import { saidPlainly } from "../refusal";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));

beforeEach(() => adopt("en"));

const asking = (over: Partial<Asked> = {}): Asked => {
  const made: Omit<Asked, "key"> = {
    id: "tasks.read",
    required: true,
    class: "minimal",
    changesTisty: false,
    reach: "everything",
    chosen: null,
    within: null,
    why: null,
    ...over,
  };
  return { key: `${made.id} ${JSON.stringify(made.reach)}`, ...made };
};

const places: Place[] = [
  { id: "a", name: "Work" },
  { id: "b", name: "Inbox" },
];

describe("the words a plugin permission is told in", () => {
  it("says what a known permission lets a plugin do", () => {
    expect(canOf("tasks.read")).toBe("Read your tasks");
    expect(canOf("processes.run")).toBe("Run programs on this computer");
  });

  it("says it in Spanish when the language is Spanish", () => {
    adopt("es");

    expect(canOf("tasks.read")).toBe("Leer tus tareas");
  });

  it("says what bringing libraries lets a plugin do, in English and in Spanish", () => {
    expect(canOf("libraries.bundled")).toBe(
      "Bring third-party libraries, each with its own license",
    );

    adopt("es");

    expect(canOf("libraries.bundled")).toBe(
      "Traer librerías de terceros, cada una con su propia licencia",
    );
  });

  it("names the field a manifest left out", () => {
    expect(refusedAs("missing", "license")).toBe(
      "Its manifest does not say license, and every plugin has to. It does not install.",
    );
  });

  it("names the license and the library it does not take", () => {
    expect(refusedAs("license", "Zlib")).toBe(
      "It is, or brings something, under a license Tisty does not take: Zlib.",
    );
    expect(refusedAs("library", "mermaid@11")).toBe(
      "It needs a library this Tisty does not bring: mermaid@11.",
    );
  });

  it("says in English and Spanish which systems and which Tisty a plugin runs on", () => {
    expect(refusedAs("systemOther", "macOS")).toBe("It runs on macOS, not on this system.");
    expect(refusedAs("tistyOther", ">=1.70.0")).toBe(
      "It runs on Tisty >=1.70.0, and yours is not in that range.",
    );

    adopt("es");

    expect(refusedAs("systemOther", "macOS")).toBe("Funciona en macOS, no en este sistema.");
    expect(refusedAs("tistyOther", ">=1.70.0")).toBe(
      "Funciona con Tisty >=1.70.0, y el tuyo no está en ese rango.",
    );
  });

  it("gives the id back when it does not know the permission", () => {
    expect(canOf("brand.new")).toBe("brand.new");
  });

  it("fills a refusal with the name it was about", () => {
    expect(refusedAs("overCeiling", "processes.run")).toBe(
      "It needs a permission its origin does not allow: Run programs on this computer. It does not install.",
    );
    expect(refusedAs("lookAgain")).toBe("The package changed since you chose it. Choose it again.");
  });

  it("says which of Tisty's own files a plugin may not ask for", () => {
    expect(refusedAs("ownFolder", "{home}/.tisty/**")).toBe(
      "It asks for files in Tisty's own folders ({home}/.tisty/**), and no plugin reaches them that way. It does not install.",
    );
  });

  it("falls back to the general refusal when the code is not a plugin one", () => {
    expect(refusedAs("nothingLikeIt")).toBe(saidPlainly({ code: "nothingLikeIt" }));
    expect(refusedAs("nothingLikeIt")).not.toContain("pluginNo");
  });

  it("reads the code out of a problem, or says it plainly", () => {
    expect(troubleOf({ code: "communityOff" })).toBe(t("pluginNoCommunityOff"));
    expect(troubleOf("boom")).toBe(saidPlainly("boom"));
    expect(troubleOf(undefined)).toBe(saidPlainly(undefined));
    expect(troubleOf({ code: 4 })).toBe(saidPlainly({ code: 4 }));
  });
});

describe("how far a permission reaches", () => {
  it("says nothing when it reaches everything", () => {
    expect(reachSaid(asking())).toBeUndefined();
  });

  it("lists the hosts it may call", () => {
    expect(reachSaid(asking({ reach: { hosts: ["a.com", "b.org"] } }))).toBe(
      "Only to: a.com, b.org",
    );
  });

  it("names the event it hears, or the raw name when it does not know it", () => {
    expect(reachSaid(asking({ reach: { event: "tasks" } }))).toBe("when you save tasks");
    expect(reachSaid(asking({ reach: { event: "sync" } }))).toBe("when a sync brings changes");
    expect(reachSaid(asking({ reach: { event: "weird" } }))).toBe("weird");
  });

  it("says the list or folder it suggests", () => {
    expect(reachSaid(asking({ reach: "diary" }))).toBe("Only your diary");
    expect(reachSaid(asking({ reach: { list: "Inbox" } }))).toBe("It suggests “Inbox”.");
    expect(reachSaid(asking({ reach: { folder: "Notes" } }))).toBe("It suggests “Notes”.");
  });
});

describe("picking a place for a permission", () => {
  it("asks for a pick only when a place was chosen and the reach is not everything", () => {
    expect(mustPick(asking({ chosen: "list", reach: { list: "Inbox" } }))).toBe(true);
    expect(mustPick(asking({ chosen: "folder", reach: { folder: "Notes" } }))).toBe(true);
    expect(mustPick(asking({ chosen: "list", reach: "everything" }))).toBe(false);
    expect(mustPick(asking({ chosen: null, reach: { list: "Inbox" } }))).toBe(false);
  });

  it("matches the suggested place by name, ignoring case", () => {
    expect(firstPick(asking({ chosen: "list", reach: { list: "inbox" } }), places)).toBe("b");
    expect(firstPick(asking({ chosen: "list", reach: { list: "WORK" } }), places)).toBe("a");
  });

  it("picks nothing when the name matches no place or nothing was suggested", () => {
    expect(firstPick(asking({ chosen: "list", reach: { list: "Elsewhere" } }), places)).toBe(
      undefined,
    );
    expect(firstPick(asking({ chosen: "list", reach: "everything" }), places)).toBe(undefined);
    expect(firstPick(asking({ chosen: "list", reach: { hosts: ["a.com"] } }), places)).toBe(
      undefined,
    );
  });

  it("is placed when every permission that needs a place has one", () => {
    const needs = asking({ id: "tasks.write", chosen: "list", reach: { list: "Inbox" } });

    expect(placed([asking(), needs], { [needs.key]: "b" })).toBe(true);
    expect(placed([asking(), needs], {})).toBe(false);
    expect(placed([asking()], {})).toBe(true);
  });

  it("finds a suggested folder by the last part of its path, only when one alone matches", () => {
    const notes = asking({ id: "docs.read", chosen: "folder", reach: { folder: "Notes" } });

    expect(firstPick(notes, [{ id: "a", name: "Work / Notes" }])).toBe("a");
    expect(
      firstPick(notes, [
        { id: "a", name: "Work / Notes" },
        { id: "b", name: "Home / Notes" },
      ]),
    ).toBeUndefined();
    expect(
      firstPick(notes, [
        { id: "a", name: "Work / Notes" },
        { id: "c", name: "Notes" },
      ]),
    ).toBe("c");
  });

  it("names the type of document it reads and asks no place for it", () => {
    const diary = asking({ id: "docs.private", chosen: null, reach: { type: "diary" } });
    const theirs = asking({ id: "docs.private", chosen: null, reach: { type: "acme/diary" } });

    expect(reachSaid(diary)).toBe("Only those of type “Diary”");
    expect(reachSaid(theirs)).toBe("Only those of type “acme/diary”");
    expect(typeSaid("constructor")).toBe("constructor");
    expect(mustPick(diary)).toBe(false);
    expect(firstPick(diary, [{ id: "a", name: "diary" }])).toBeUndefined();
  });

  it("says the AGENTS root reach in words and asks no place for it", () => {
    const agents = asking({ id: "docs.read", chosen: null, reach: { root: "agents" } });

    expect(reachSaid(agents)).toBe(t("pluginReachAgents"));
    expect(mustPick(agents)).toBe(false);
    expect(firstPick(agents, [{ id: "a", name: "AGENTS" }])).toBeUndefined();
  });

  it("keeps a pick for each reach of one permission asked twice", () => {
    const work = asking({ chosen: "list", reach: { list: "Work" } });
    const home = asking({ chosen: "list", reach: { list: "Home" } });

    expect(work.key).not.toBe(home.key);
    expect(placed([work, home], { [work.key]: "a" })).toBe(false);
    expect(kept([work, home], { [work.key]: "a", [home.key]: "b" })).toEqual({
      [work.key]: "a",
      [home.key]: "b",
    });
  });

  it("keeps only the picks of permissions that choose a place", () => {
    const needs = asking({ id: "tasks.write", chosen: "list", reach: { list: "Inbox" } });
    const loose = asking({ id: "docs.read" });

    expect(kept([needs, loose], { [needs.key]: "b", [loose.key]: "x" })).toEqual({
      [needs.key]: "b",
    });
    expect(kept([needs], {})).toEqual({});
  });
});

describe("what a way of installing takes", () => {
  const card = {
    required: [asking({ id: "tasks.read" })],
    optional: [asking({ id: "docs.read", required: false })],
    warnedRequired: null,
  } as unknown as Card;

  it("takes beside the required only what was marked, or every one", () => {
    const [docs] = card.optional;
    expect(taken(card, "chosen", [])).toEqual([]);
    expect(taken(card, "chosen", [docs.key])).toEqual([docs]);
    expect(taken(card, "all", [])).toEqual([docs]);
  });
});

describe("the warning on a single permission", () => {
  it("warns for a risky or critical one of a community plugin", () => {
    expect(warningFor(false, asking({ id: "network", class: "risky" }))).toEqual({
      class: "risky",
      ids: ["network"],
    });
    expect(warningFor(false, asking({ id: "processes.run", class: "critical" }))?.class).toBe(
      "critical",
    );
  });

  it("does not warn for an official plugin", () => {
    expect(warningFor(true, asking({ class: "critical" }))).toBeNull();
  });

  it("does not warn for a minimal or medium permission", () => {
    expect(warningFor(false, asking({ class: "minimal" }))).toBeNull();
    expect(warningFor(false, asking({ class: "medium" }))).toBeNull();
  });
});
