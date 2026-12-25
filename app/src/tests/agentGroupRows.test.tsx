import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Wired } from "../core";
import { adopt } from "../locales";
import { AddMenu, AgentHeading, TistySection } from "../ui/AgentGroupRows";
import type { Sections } from "../ui/TreeSection";

const ONE = vi.hoisted(() => ({
  name: "tisty",
  label: "tisty",
  about: null,
  files: ["tisty/SKILL.md"],
  yours: false,
}));

const ipc = vi.hoisted(() => ({
  skills: (): Promise<unknown> =>
    Promise.resolve({
      version: "1.50.0",
      on: true,
      leftover: [],
      skills: [ONE],
      landing: [],
    }),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    return cmd === "agents_tisty_skills" ? ipc.skills() : Promise.resolve(null);
  },
}));

const agent = (id: string, name: string, more: Partial<Wired> = {}): Wired => ({
  id,
  name,
  at: `/home/${id}`,
  wired: true,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: `${id}.json`, snippet: "{}" },
  hooks: { on: true, at: `/home/${id}/hooks.json` },
  ...more,
});

type Seeing = Omit<
  Parameters<typeof TistySection>[0],
  "sections" | "id" | "depth" | "step" | "rowOf"
>;

const rowOf = (key: string) => ({ "data-row": key }) as never;

function Held(props: Readonly<Seeing>) {
  const [shut, setShut] = useState<Set<string>>(new Set());
  const sections: Sections = {
    shut: (key) => shut.has(key),
    turn: (key) =>
      setShut((were) => {
        const next = new Set(were);
        if (!next.delete(key)) next.add(key);
        return next;
      }),
  };
  return (
    <TistySection
      {...props}
      id="section:here:tisty"
      depth={0}
      step={12}
      rowOf={rowOf}
      sections={sections}
    />
  );
}

const drawn = (more: Partial<Seeing> = {}) =>
  render(
    <ul>
      <Held tistySkills={false} agents={[]} {...more} />
    </ul>,
  );

const follows = (a: Node, b: Node) =>
  Boolean(a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING);

beforeEach(() => {
  adopt("en");
  ipc.skills = () =>
    Promise.resolve({
      version: "1.50.0",
      on: true,
      leftover: [],
      skills: [ONE],
      landing: [],
    });
});

const added = (keys: readonly string[], onPick = vi.fn()) =>
  render(
    <AddMenu
      label="New rule"
      rowKey="rules:new"
      rowOf={rowOf}
      choices={keys.map((key) => ({ key, label: key, onPick: () => onPick(key) }))}
    />,
  );

describe("the plus with options", () => {
  it("goes straight to the only choice", () => {
    const onPick = vi.fn();
    added(["Codex"], onPick);
    const plus = screen.getByRole("button", { name: "New rule" });
    expect(plus.getAttribute("data-row")).toBe("rules:new");
    fireEvent.click(plus);
    expect(onPick).toHaveBeenCalledExactlyOnceWith("Codex");
    expect(screen.queryByRole("menu")).toBeNull();
  });

  it("opens a menu of them by name when there are several, and picks one", async () => {
    const onPick = vi.fn();
    added(["Claude", "Codex"], onPick);
    fireEvent.click(screen.getByRole("button", { name: "New rule" }));
    expect(onPick).not.toHaveBeenCalled();
    await screen.findByRole("menu", { name: "New rule" });
    expect(screen.getAllByRole("menuitem").map((one) => one.textContent)).toEqual([
      "Claude",
      "Codex",
    ]);
    fireEvent.click(screen.getByRole("menuitem", { name: "Codex" }));
    expect(onPick).toHaveBeenCalledExactlyOnceWith("Codex");
  });
});

describe("the heading of an agent", () => {
  it("is a name and not a row", () => {
    render(
      <ul>
        <AgentHeading named="Codex" depth={1} step={12} />
      </ul>,
    );
    const sub = screen.getByText("Codex", { selector: "li" });
    expect(sub.closest("[data-row]")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });
});

describe("the From Tisty section", () => {
  const lone = { agents: [agent("claude", "Claude")], onHooks: vi.fn() };

  it("draws From Tisty for Tisty's skills alone, or for Tisty's hooks alone", async () => {
    const skills = drawn({ tistySkills: true });
    await screen.findByText("Skills and hooks");
    expect(screen.getByText("From Tisty")).toBeTruthy();
    skills.unmount();
    drawn(lone);
    expect(screen.getByText("From Tisty")).toBeTruthy();
    expect(screen.getByText("Skills and hooks")).toBeTruthy();
  });

  it("holds the From Tisty heading back until the skills row has an answer", async () => {
    let answer: (now: unknown) => void = () => undefined;
    ipc.skills = () => new Promise((done) => (answer = done));
    drawn({ tistySkills: true });
    expect(screen.queryByText("From Tisty")).toBeNull();
    expect(screen.queryByText("Skills and hooks")).toBeNull();
    answer({
      version: "1.50.0",
      on: true,
      leftover: [],
      skills: [ONE],
      landing: [],
    });
    const row = await screen.findByText("Skills and hooks");
    expect(follows(screen.getByText("From Tisty"), row)).toBe(true);
  });

  it("draws no From Tisty when the skills cannot be read", async () => {
    ipc.skills = () => Promise.reject(new Error("unreadable"));
    drawn({ tistySkills: true });
    await new Promise((done) => setTimeout(done, 20));
    expect(screen.queryByText("From Tisty")).toBeNull();
    expect(screen.queryByText("Skills and hooks")).toBeNull();
  });

  it("draws no From Tisty when Tisty has neither skills nor hooks to show", () => {
    drawn({ agents: [agent("claude", "Claude", { hooks: null })], onHooks: vi.fn() });
    expect(screen.queryByText("From Tisty")).toBeNull();
  });

  it("draws no Tisty hooks row without a way to open them", () => {
    drawn({ agents: [agent("claude", "Claude")] });
    expect(screen.queryByText("From Tisty")).toBeNull();
    expect(screen.queryByText("Skills and hooks")).toBeNull();
  });

  it("says From Tisty in Spanish", () => {
    adopt("es");
    drawn(lone);
    expect(screen.getByText("De Tisty")).toBeTruthy();
    expect(screen.getByText("Skills y hooks")).toBeTruthy();
  });

  it("is one row for Tisty's skills and hooks, and it closes and opens", async () => {
    drawn({ tistySkills: true, ...lone });
    const row = await screen.findByText("Skills and hooks");
    expect(follows(screen.getByText("From Tisty"), row)).toBe(true);
    expect(row.closest("button")?.getAttribute("data-row")).toBe("tisty-own");
    expect(document.querySelectorAll("[data-row=tisty-own]")).toHaveLength(1);
    fireEvent.click(screen.getByRole("button", { name: "Close From Tisty" }));
    expect(screen.queryByText("Skills and hooks")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Open From Tisty" }));
    expect(screen.getByText("Skills and hooks")).toBeTruthy();
  });
});
