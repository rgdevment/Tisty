import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { TistySkills } from "../agentsSync";
import type { Agent, Wired } from "../core";
import { adopt } from "../locales";
import { ownOf } from "../tistyOwn";
import { OwnDot, ownSaid, TistyOwnCard, TistyOwnEntry, TistyOwnRow } from "../ui/TistyOwn";
import { knownFor, skillsFor, wiredOne } from "./knownFor";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  answer: (_cmd: string, _args: Record<string, unknown>): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    return ipc.answer(cmd, args ?? {});
  },
}));

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);

const claudeAt = "/home/someone/.claude/settings.json";
const codexAt = "/home/someone/.codex/hooks.json";
const door: Agent = { on: true, called: "espino 3" };
const landing = [
  {
    assistant: "claude",
    at: "/h/.claude/skills/tisty/SKILL.md",
    standing: "write",
    readers: ["claude"],
  },
];

const claude = (on = false, more: Partial<Wired> = {}) =>
  wiredOne("claude-code", {
    name: "Claude Code",
    wired: true,
    hooks: { on, at: claudeAt },
    ...more,
  });

const codex = (on = false, more: Partial<Wired> = {}) =>
  wiredOne("codex", { name: "Codex", wired: true, hooks: { on, at: codexAt }, ...more });

const off = (more: Partial<TistySkills> = {}) => skillsFor({ on: false, landing, ...more });
const on = (more: Partial<TistySkills> = {}) => skillsFor({ on: true, ...more });

const answering = (skills: TistySkills, more: Record<string, unknown> = {}) => {
  ipc.answer = (cmd) => {
    if (cmd in more) return Promise.resolve(more[cmd]);
    if (cmd === "agents_tisty_skills") return Promise.resolve(skills);
    if (cmd === "agents_tisty_skills_take") return Promise.resolve({ ...skills, on: true });
    if (cmd === "wiring") return Promise.resolve([]);
    return Promise.resolve(null);
  };
};

const card = (
  agents: Wired[],
  skills: TistySkills | undefined,
  more: Partial<Parameters<typeof TistyOwnCard>[0]> = {},
  seen: Agent = door,
) => {
  const own = ownOf({ agent: seen, agents, skills });
  const props = {
    own,
    skills,
    known: knownFor({ agent: seen, agents }),
    onHooks: vi.fn(),
    onClose: vi.fn(),
    ...more,
  };
  render(<TistyOwnCard {...props} />);
  return props;
};

const button = (name: string | RegExp) => screen.getByRole("button", { name });

const footer = (name: string) => {
  const all = screen.getAllByRole("button", { name });
  return all[all.length - 1];
};

beforeEach(() => {
  adopt("en");
  ipc.calls = [];
  answering(off());
});

describe("the dot", () => {
  it.each([
    ["on", "bg-hue-green"],
    ["asks", "bg-hue-amber"],
    ["off", "bg-transparent"],
  ] as const)("draws %s as %s", (dot, colour) => {
    const { container } = render(<OwnDot dot={dot} />);
    const mark = container.querySelector(`[data-dot=${dot}]`);
    expect(mark?.className).toContain(colour);
    expect(mark?.getAttribute("aria-hidden")).toBe("true");
  });

  it("says the state in words, in both languages", () => {
    const all = (one: Wired[], skills: TistySkills) =>
      ownSaid(ownOf({ agent: door, agents: one, skills }));
    expect(all([claude(true)], on())).toBe("On");
    expect(all([claude(false)], off({ landing: [] }))).toBe("Off");
    expect(all([claude(false)], on())).toBe("On");
    expect(all([claude(true)], off())).toBe("On");
    expect(all([claude(true), codex(false)], on())).toBe("On");
    expect(all([claude(true), codex(true)], on())).toBe("Needs you: Codex");
    expect(all([claude(true, { astray: true }), codex(true)], on())).toBe(
      "Needs you: Claude Code, Codex",
    );
    expect(
      ownSaid(ownOf({ agent: { ...door, hooks: false }, agents: [claude(true)], skills: off() })),
    ).toBe("Off");
    adopt("es");
    expect(all([claude(true)], on())).toBe("Encendidos");
    expect(all([claude(false)], off({ landing: [] }))).toBe("Apagados");
    expect(all([claude(true), codex(true)], on())).toBe("Pide tu atención: Codex");
  });
});

describe("the row of the tree", () => {
  const row = (agents: Wired[], more: Partial<Parameters<typeof TistyOwnRow>[0]> = {}) =>
    render(
      <ul>
        <TistyOwnRow depth={1} step={12} known={knownFor({ agent: door, agents })} {...more} />
      </ul>,
    );

  it("is one row for skills and hooks, and no separate rows", async () => {
    answering(on());
    row([claude(true), codex(true)]);
    const one = await screen.findByRole("button", { name: /^Tisty's skills and hooks/ });
    expect(screen.getAllByRole("button")).toHaveLength(1);
    expect(one.textContent).toBe("Skills and hooks");
    expect(screen.queryByText("Tisty's skills")).toBeNull();
    expect(screen.queryByText("Tisty's hooks")).toBeNull();
  });

  it.each([
    ["on", [true, false], on(), "Tisty's skills and hooks: On", "bg-hue-green"],
    ["asks", [true, true], on(), "Tisty's skills and hooks: Needs you: Codex", "bg-hue-amber"],
    ["off", [false, false], off(), "Tisty's skills and hooks: Off", "bg-transparent"],
  ] as const)(
    "shows %s with a dot and says it in the label and the title",
    async (dot, hooks, skills, said, colour) => {
      answering(skills);
      row([claude(hooks[0]), codex(hooks[1])]);
      const one = await screen.findByRole("button", { name: said });
      expect(one.getAttribute("data-dot")).toBe(dot);
      expect(one.getAttribute("title")).toBe(said);
      expect(one.querySelector(`[data-dot=${dot}]`)?.className).toContain(colour);
    },
  );

  it("says it in Spanish", async () => {
    adopt("es");
    answering(on());
    row([claude(true)]);
    const one = await screen.findByRole("button", { name: "Skills y hooks de Tisty: Encendidos" });
    expect(one.textContent).toBe("Skills y hooks");
  });

  it("draws the wrapper around the row, and nothing when there is nothing to show", async () => {
    answering(on());
    const first = row([claude(true)], {
      within: (rows) => (
        <li>
          De Tisty lead<ul>{rows}</ul>
        </li>
      ),
    });
    await screen.findByText("De Tisty lead");
    first.unmount();

    answering(on({ skills: [] }));
    const { container } = row([], {
      within: (rows) => (
        <li>
          De Tisty lead<ul>{rows}</ul>
        </li>
      ),
    });
    await waitFor(() => expect(sent("agents_tisty_skills")).toHaveLength(2));
    await act(async () => undefined);
    expect(container.querySelectorAll("li")).toHaveLength(0);
    expect(screen.queryByText("De Tisty lead")).toBeNull();
  });

  it("draws nothing when the skills cannot be read and no agent has hooks", async () => {
    ipc.answer = () => Promise.reject(new Error("unreadable"));
    const { container } = row([claude(true, { hooks: null })]);
    await act(async () => undefined);
    expect(container.querySelectorAll("li")).toHaveLength(0);
  });

  it("shows the row for hooks alone and leaves the skills part out when it is told not to read them", async () => {
    answering(on());
    row([claude(true)], { skillsShown: false, onHooks: vi.fn() });
    const one = await screen.findByRole("button", { name: /^Tisty's skills and hooks/ });
    await userEvent.click(one);
    expect(screen.queryByText("Skills", { selector: "span" })).toBeNull();
    expect(screen.getByText("Hooks", { selector: "span" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "See in Agents" })).toBeTruthy();
  });

  it("passes what rowOf gives, keyed tisty-own", async () => {
    answering(on());
    const rowOf = vi.fn((key: string) => ({ "data-row": key, tabIndex: -1 }));
    row([claude(true)], { rowOf });
    const one = await screen.findByRole("button", { name: /^Tisty's skills and hooks/ });
    expect(one.getAttribute("data-row")).toBe("tisty-own");
    expect(one.tabIndex).toBe(-1);
    expect(rowOf).toHaveBeenCalledWith("tisty-own");
  });

  it("uses the agents it is given when there is no known list", async () => {
    answering(on());
    render(
      <ul>
        <TistyOwnRow depth={0} step={12} agents={[claude(false)]} />
      </ul>,
    );
    expect(
      await screen.findByRole("button", { name: "Tisty's skills and hooks: On" }),
    ).toBeTruthy();
  });

  it("opens the card when pressed and closes it with Close", async () => {
    answering(on());
    row([claude(true)]);
    await userEvent.click(await screen.findByRole("button", { name: /^Tisty's skills and hooks/ }));
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(screen.getByText("Tisty in your agents")).toBeTruthy();
    await userEvent.click(footer("Close"));
    expect(screen.queryByRole("dialog")).toBeNull();
  });
});

describe("the entry of the folder page", () => {
  it("is a list item with one button, the name and the dot, and opens the card", async () => {
    answering(on());
    render(
      <ul>
        <TistyOwnEntry
          className="entry"
          known={knownFor({ agent: door, agents: [claude(false)] })}
        />
      </ul>,
    );
    const one = await screen.findByRole("button", {
      name: "Tisty's skills and hooks: On",
    });
    expect(one.className).toBe("entry");
    expect(one.getAttribute("data-dot")).toBe("on");
    expect(one.textContent?.trim()).toBe("Skills and hooks");
    await userEvent.click(one);
    expect(screen.getByText("Tisty in your agents")).toBeTruthy();
  });
});

describe("the card", () => {
  it("says one What line and one Why line when both parts are there", () => {
    card([claude(false)], off());
    expect(
      screen.getByText(
        /Skills power your agent up to create tasks, documents, daily notes and ideas in Tisty, and hooks remind it on their own/,
      ),
    ).toBeTruthy();
    expect(screen.getByText(/We recommend both: your agent picks up/)).toBeTruthy();
    expect(screen.queryByText(/We recommend it:/)).toBeNull();
    expect(screen.getByText("Tisty in your agents")).toBeTruthy();
  });

  it("says the skills line and the one-part Why when only skills are there", () => {
    card([], off());
    expect(
      screen.getByText(
        "Skills power your agent up to create tasks, documents, daily notes and ideas in Tisty.",
      ),
    ).toBeTruthy();
    expect(screen.getByText(/We recommend it: your agent picks up/)).toBeTruthy();
    expect(screen.queryByText(/hooks remind it on their own/)).toBeNull();
    expect(screen.queryByText(/We recommend both/)).toBeNull();
  });

  it("says the hooks line and the one-part Why when only hooks are there", () => {
    card([claude(false)], undefined);
    expect(
      screen.getByText("Hooks remind your agent on their own where it left off and what to note."),
    ).toBeTruthy();
    expect(screen.getByText(/We recommend it: your agent picks up/)).toBeTruthy();
    expect(screen.queryByText(/Skills power your agent/)).toBeNull();
  });

  it("says the lines in Spanish", () => {
    adopt("es");
    card([claude(false)], off());
    expect(
      screen.getByText(
        /Las skills potencian a tu agente para crear tareas, documentos, diarios e ideas en Tisty, y los hooks/,
      ),
    ).toBeTruthy();
    expect(screen.getByText(/Te recomendamos los dos/)).toBeTruthy();
  });

  it("is a summary: it has nothing to turn on, whatever is missing", () => {
    card([claude(false)], off());
    expect(screen.queryByRole("button", { name: /Turn on/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Adjust/ })).toBeNull();
    expect(screen.queryByRole("checkbox")).toBeNull();
    expect(screen.queryByRole("switch")).toBeNull();
    expect(sent("hook")).toHaveLength(0);
    expect(sent("agents_tisty_skills_take")).toHaveLength(0);
  });

  it("has Close in the footer besides the corner one, and never Not now", async () => {
    const props = card([claude(false)], off());
    expect(screen.getAllByRole("button", { name: "Close" })).toHaveLength(2);
    expect(screen.queryByRole("button", { name: "Not now" })).toBeNull();
    await userEvent.click(footer("Close"));
    expect(props.onClose).toHaveBeenCalledTimes(1);
    expect(props.onHooks).not.toHaveBeenCalled();
  });

  it("says Cerrar and Ver en Agentes in Spanish", () => {
    adopt("es");
    card([claude(true)], on());
    expect(screen.getAllByRole("button", { name: "Cerrar" })).toHaveLength(2);
    expect(button("Ver en Agentes")).toBeTruthy();
  });

  it("closes and calls onHooks with See in Agents", async () => {
    const props = card([claude(false)], off());
    await userEvent.click(button("See in Agents"));
    expect(props.onClose).toHaveBeenCalledTimes(1);
    expect(props.onHooks).toHaveBeenCalledTimes(1);
  });

  it("closes before it calls onHooks", async () => {
    const order: string[] = [];
    card([claude(false)], off(), {
      onClose: () => order.push("close"),
      onHooks: () => order.push("hooks"),
    });
    await userEvent.click(button("See in Agents"));
    expect(order).toEqual(["close", "hooks"]);
  });

  it("has no See in Agents without a way to open Agents", () => {
    card([claude(false)], off(), { onHooks: undefined });
    expect(screen.queryByRole("button", { name: "See in Agents" })).toBeNull();
    expect(screen.getAllByRole("button", { name: "Close" })).toHaveLength(2);
  });

  it("says the dot of each part and what is lacking", () => {
    card([claude(true), codex(false)], on());
    const hooks = screen.getByText("Hooks", { selector: "span" }).closest("li") as HTMLElement;
    expect(hooks.querySelector("[data-dot=on]")).not.toBeNull();
    expect(within(hooks).getByText("In 1 of 2 agents")).toBeTruthy();
    const skills = screen.getByText("Skills", { selector: "span" }).closest("li") as HTMLElement;
    expect(skills.querySelector("[data-dot=on]")).not.toBeNull();
  });

  it("draws the hooks off, with no count, when none is on", () => {
    card([claude(false), codex(false)], on());
    const hooks = screen.getByText("Hooks", { selector: "span" }).closest("li") as HTMLElement;
    expect(hooks.querySelector("[data-dot=off]")).not.toBeNull();
    expect(within(hooks).queryByText(/agents$/)).toBeNull();
  });

  it("draws the hooks on with no count when they are in every agent", () => {
    const ran = { hooks: { on: true, at: codexAt, ran: "2026-11-20T10:00:00Z" } };
    card([claude(true), codex(true, ran)], on());
    const hooks = screen.getByText("Hooks", { selector: "span" }).closest("li") as HTMLElement;
    expect(hooks.querySelector("[data-dot=on]")).not.toBeNull();
    expect(within(hooks).queryByText(/agents$/)).toBeNull();
  });

  const three = () => [
    claude(true),
    wiredOne("cursor", { name: "Cursor", wired: true, hooks: { on: true, at: "/c.json" } }),
    wiredOne("gemini-cli", {
      name: "Gemini CLI",
      wired: true,
      hooks: { on: false, at: "/g.json" },
    }),
  ];

  it("says In 2 of 3 agents when the hooks are in some of them", () => {
    card(three(), on());
    expect(screen.getByText("In 2 of 3 agents")).toBeTruthy();
  });

  it("says En 2 de 3 agentes in Spanish", () => {
    adopt("es");
    card(three(), on());
    expect(screen.getByText("En 2 de 3 agentes")).toBeTruthy();
  });

  it("lists in amber each agent that asks for something", () => {
    card([claude(true, { astray: true }), codex(true)], on());
    const first = screen.getByText(/^Claude Code: its connection points somewhere else/);
    expect(first.closest("ul")?.className).toContain("text-hue-amber");
    expect(screen.getByText("Codex: approve its hooks in Codex with /hooks.")).toBeTruthy();
  });

  it("lists each kind of need with its own line", () => {
    const need = (id: string, more: Partial<Wired>, hooks: Partial<NonNullable<Wired["hooks"]>>) =>
      claude(true, {
        id,
        name: id.toUpperCase(),
        ...more,
        hooks: { on: true, at: claudeAt, ...hooks },
      });
    card(
      [
        need("a", { byPlugin: true }, {}),
        need("b", {}, { plugged: true }),
        need("c", {}, { stray: [{ said: "/x", gone: true }] }),
        need("d", {}, { lacksBefore: true }),
      ],
      on(),
    );
    expect(screen.getByText(/^A: it has two Tisty servers/)).toBeTruthy();
    expect(screen.getByText(/^B: it has Tisty's hooks twice/)).toBeTruthy();
    expect(screen.getByText(/^C: its hooks point to a file that is not Tisty/)).toBeTruthy();
    expect(screen.getByText(/^D: it lacks Tisty's newest hooks/)).toBeTruthy();
  });

  it("lists the agent that is not connected but keeps Tisty's hooks, in amber", () => {
    card(
      [claude(true), wiredOne("cursor", { name: "Cursor", hooks: { on: true, at: "/c.json" } })],
      on(),
    );
    const line = screen.getByText(
      "Cursor: it is not connected, but Tisty's hooks are still there. Remove them in Agents.",
    );
    expect(line.closest("ul")?.className).toContain("text-hue-amber");
  });

  it("says the hooks left behind in Spanish", () => {
    adopt("es");
    card([wiredOne("cursor", { name: "Cursor", hooks: { on: true, at: "/c.json" } })], on());
    expect(
      screen.getByText(
        "Cursor: no está conectado, pero los hooks de Tisty siguen ahí. Quítalos en Agentes.",
      ),
    ).toBeTruthy();
  });

  it("lists nothing when no agent asks", () => {
    card([claude(true)], on());
    expect(screen.queryByText(/^Claude Code:/)).toBeNull();
  });

  it("shows the skills as off, with no plugin line, when only the switch is off", () => {
    card([claude(true)], off());
    const row = screen.getByText("Skills", { selector: "span" }).closest("li") as HTMLElement;
    expect(row.querySelector("[data-dot=off]")).not.toBeNull();
    expect(row.textContent).not.toMatch(/plugin/i);
  });

  it("says the hooks are paused when the door muted them", () => {
    card([claude(true)], on(), {}, { ...door, hooks: false });
    expect(screen.getByText("Paused in Door")).toBeTruthy();
    expect(screen.queryByText(/Silenced/)).toBeNull();
  });

  it("says it in Spanish", () => {
    adopt("es");
    card([claude(false)], off());
    expect(screen.getByText("Tisty en tus agentes")).toBeTruthy();
    expect(button("Ver en Agentes")).toBeTruthy();
    expect(screen.queryByRole("button", { name: /Encender/ })).toBeNull();
  });
});

describe("the card looks at the agents when it opens", () => {
  it("calls lookAgents once on open and not again on re-renders", async () => {
    const lookAgents = vi.fn(() => Promise.resolve());
    const known = knownFor({ agent: door, agents: [claude(false)], lookAgents });
    const own = ownOf({ agent: door, agents: [claude(false)], skills: off() });
    const props = { own, skills: off(), known, onClose: vi.fn() };
    const view = render(<TistyOwnCard {...props} />);
    expect(lookAgents).toHaveBeenCalledTimes(1);
    view.rerender(<TistyOwnCard {...props} onHooks={vi.fn()} />);
    await userEvent.click(button("See in Agents"));
    expect(lookAgents).toHaveBeenCalledTimes(1);
  });

  it("does not throw without a known list", () => {
    expect(() => card([claude(false)], off(), { known: undefined })).not.toThrow();
    expect(screen.getByText("Tisty in your agents")).toBeTruthy();
  });

  it("swallows a lookAgents that is rejected", async () => {
    const lookAgents = vi.fn(() => Promise.reject(new Error("unreadable")));
    const unhandled = vi.fn();
    process.on("unhandledRejection", unhandled);
    card([claude(false)], off(), {
      known: knownFor({ agent: door, agents: [claude(false)], lookAgents }),
    });
    await act(async () => undefined);
    process.off("unhandledRejection", unhandled);
    expect(lookAgents).toHaveBeenCalledTimes(1);
    expect(unhandled).not.toHaveBeenCalled();
    expect(screen.getByText("Tisty in your agents")).toBeTruthy();
  });
});

describe("the Codex approval line", () => {
  const ran = { hooks: { on: true, at: codexAt, ran: "2026-11-20T10:00:00Z" } };

  it("lists it when its hooks are on and have not run yet", () => {
    card([claude(true), codex(true)], on());
    expect(screen.getByText(/Codex: approve its hooks in Codex with \/hooks/)).toBeTruthy();
  });

  it("lists none when its hooks ran", () => {
    card([codex(true, ran)], on());
    expect(screen.queryByText(/\/hooks/)).toBeNull();
  });

  it("lists none when its hooks come from the plugin", () => {
    card([codex(false, { hooks: { on: false, plugged: true, at: codexAt } })], on());
    expect(screen.queryByText(/\/hooks/)).toBeNull();
  });

  it("lists none when its hooks are off or Codex is not there", () => {
    card([claude(true), codex(false)], on());
    expect(screen.queryByText(/\/hooks/)).toBeNull();
  });

  it("lists it in Spanish too", () => {
    adopt("es");
    card(
      [wiredOne("openai-codex", { name: "Codex", wired: true, hooks: { on: true, at: codexAt } })],
      on(),
    );
    expect(screen.getByText(/Codex: aprueba sus hooks en Codex con \/hooks/)).toBeTruthy();
  });
});
