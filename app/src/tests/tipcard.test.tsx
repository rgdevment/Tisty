import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { adopt, t } from "../locales";
import type { Shown } from "../tipping";
import Tip from "../ui/Tip";

const clip = vi.hoisted(() => ({ taken: [] as string[], refuse: false }));

vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeText: (text: string) => {
    if (clip.refuse) return Promise.reject(new Error("no clipboard"));
    clip.taken.push(text);
    return Promise.resolve();
  },
}));

const skill: Shown = {
  id: "skill-task",
  title: [{ text: "Your idea already has a place" }],
  body: "Tell your agent what you want.",
  example: {
    label: "Type it like this in Claude Code:",
    command: "/tisty-task",
    say: "Let's build it",
    line: "/tisty-task Let's build it",
    hint: [{ text: "Start with " }, { code: "/tisty-task" }],
  },
  how: [
    [{ text: "Start with " }, { code: "/tisty-task" }],
    [{ text: "Press " }, { keys: ["Ctrl", "P"] }],
  ],
  why: "Because it saves you the setup.",
  go: { label: "Open Brainsty", to: "brainsty" },
};

const typed: Shown = {
  id: "natural",
  title: [{ text: "Write it as you say it" }],
  body: "Dates are understood.",
  example: { label: "For example, type:", say: "Call the bank tomorrow", line: "Call the bank" },
  how: [],
  why: "Less clicking.",
};

const bare: Shown = {
  id: "earlier",
  title: [{ text: "Earlier versions" }, { keys: ["Ctrl", "Shift", "T"] }],
  body: "Open the document.",
  how: [],
  why: "Nothing is lost.",
};

const calls = () => ({
  onOk: vi.fn(),
  onNever: vi.fn(),
  onOff: vi.fn(),
  onGo: vi.fn(),
  onShown: vi.fn(),
  onError: vi.fn(),
});

function shown(tip: Shown, over: Partial<ReturnType<typeof calls>> = {}) {
  const fns = { ...calls(), ...over };
  render(<Tip apart="right-3" tip={tip} {...fns} />);
  return fns;
}

beforeEach(() => {
  adopt("en");
  clip.taken = [];
  clip.refuse = false;
});

describe("the card of a tip", () => {
  it("announces itself with its label, title, body and reason", () => {
    shown(skill);

    expect(screen.getByRole("status", { name: t("tipsLabel") })).toBeTruthy();
    expect(screen.getByText("Your idea already has a place")).toBeTruthy();
    expect(screen.getByText("Tell your agent what you want.")).toBeTruthy();
    expect(screen.getByText("Because it saves you the setup.")).toBeTruthy();
    expect(screen.getByText(t("tipsLocal"))).toBeTruthy();
  });

  it("shows the example with its command, its words and its hint", () => {
    shown(skill);

    expect(screen.getByText("Type it like this in Claude Code:")).toBeTruthy();
    expect(screen.getAllByText("/tisty-task").length).toBe(2);
    expect(screen.getByText(/Let's build it/)).toBeTruthy();
  });

  it("shows keys as keys in the title", () => {
    shown(bare);

    expect(screen.getAllByText("Ctrl").length).toBe(1);
    expect(document.querySelectorAll("kbd")).toHaveLength(3);
  });

  it("offers no copy when the example has no command", () => {
    shown(typed);

    expect(screen.getByText("Call the bank tomorrow")).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("tipsCopy") })).toBeNull();
  });

  it("shows no example, no steps and no go when the tip has none", () => {
    shown(bare);

    expect(screen.queryByRole("button", { name: t("tipsCopy") })).toBeNull();
    expect(screen.queryByRole("button", { name: t("tipsHow") })).toBeNull();
    expect(screen.queryByRole("button", { name: skill.go?.label ?? "" })).toBeNull();
  });

  it("says it was shown once, when it appears", () => {
    const fns = shown(skill);

    expect(fns.onShown).toHaveBeenCalledTimes(1);
  });

  it("does not say it was shown again when it redraws or is used", async () => {
    const fns = calls();
    const view = render(<Tip apart="right-3" tip={skill} {...fns} />);

    view.rerender(<Tip apart="right-3" tip={{ ...skill }} {...fns} onShown={vi.fn()} />);
    await userEvent.click(screen.getByRole("button", { name: t("tipsHow") }));

    expect(fns.onShown).toHaveBeenCalledTimes(1);
  });

  it("says it was shown once even when it is gone at once", () => {
    const fns = calls();
    const view = render(<Tip apart="right-3" tip={skill} {...fns} />);
    view.unmount();

    expect(fns.onShown).toHaveBeenCalledTimes(1);
  });

  it("settles with OK from the OK button, once", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getAllByRole("button", { name: t("tipsOk") })[1]);

    expect(fns.onOk).toHaveBeenCalledTimes(1);
    expect(fns.onNever).not.toHaveBeenCalled();
    expect(fns.onOff).not.toHaveBeenCalled();
  });

  it("settles with OK from the close mark too", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getAllByRole("button", { name: t("tipsOk") })[0]);

    expect(fns.onOk).toHaveBeenCalledTimes(1);
  });

  it("settles with OK on Escape pressed inside the card, and keeps the key from reaching anything beneath", async () => {
    const fns = shown(skill);
    const beneath = vi.fn();
    window.addEventListener("keydown", beneath);
    screen.getByRole("button", { name: t("tipsNever") }).focus();

    await userEvent.keyboard("{Escape}");
    window.removeEventListener("keydown", beneath);

    expect(fns.onOk).toHaveBeenCalledTimes(1);
    expect(beneath).not.toHaveBeenCalled();
  });

  it("leaves Escape pressed elsewhere in the window alone", async () => {
    const fns = shown(skill);
    const beneath = vi.fn();
    window.addEventListener("keydown", beneath);
    const box = document.createElement("input");
    document.body.append(box);
    box.focus();

    await userEvent.keyboard("{Escape}");
    window.removeEventListener("keydown", beneath);
    box.remove();

    expect(fns.onOk).not.toHaveBeenCalled();
    expect(beneath).toHaveBeenCalledTimes(1);
  });

  it("leaves Escape alone when nothing has the focus", async () => {
    const fns = shown(skill);

    await userEvent.keyboard("{Escape}");

    expect(fns.onOk).not.toHaveBeenCalled();
  });

  it("ignores every other key", async () => {
    const fns = shown(skill);

    await userEvent.keyboard("a{Enter}{Tab}");

    expect(fns.onOk).not.toHaveBeenCalled();
  });

  it("stops listening for Escape once it is gone", async () => {
    const fns = calls();
    const view = render(<Tip apart="right-3" tip={skill} {...fns} />);
    view.unmount();

    await userEvent.keyboard("{Escape}");

    expect(fns.onOk).not.toHaveBeenCalled();
  });

  it("never shows it again from its own button", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: t("tipsNever") }));

    expect(fns.onNever).toHaveBeenCalledTimes(1);
    expect(fns.onOk).not.toHaveBeenCalled();
  });

  it("turns every tip off from its own link", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: t("tipsOff") }));

    expect(fns.onOff).toHaveBeenCalledTimes(1);
    expect(fns.onOk).not.toHaveBeenCalled();
  });

  it("goes where the tip says", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: "Open Brainsty" }));

    expect(fns.onGo).toHaveBeenCalledWith("brainsty");
  });

  it("copies the whole line and says it was copied", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: t("tipsCopy") }));

    expect(clip.taken).toEqual(["/tisty-task Let's build it"]);
    expect(await screen.findByRole("button", { name: t("tipsCopied") })).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("tipsCopy") })).toBeNull();
    expect(fns.onError).not.toHaveBeenCalled();
  });

  it("reports a clipboard that refuses and does not say it copied", async () => {
    clip.refuse = true;
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: t("tipsCopy") }));

    await vi.waitFor(() => expect(fns.onError).toHaveBeenCalledTimes(1));
    expect(screen.getByRole("button", { name: t("tipsCopy") })).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("tipsCopied") })).toBeNull();
  });

  it("keeps the steps closed until asked, then opens and closes them", async () => {
    shown(skill);
    const toggle = screen.getByRole("button", { name: t("tipsHow") });

    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("list")).toBeNull();

    await userEvent.click(toggle);

    expect(toggle.getAttribute("aria-expanded")).toBe("true");
    expect(screen.getAllByRole("listitem")).toHaveLength(2);
    expect(toggle.getAttribute("aria-controls")).toBe(screen.getByRole("list").id);

    await userEvent.click(toggle);

    expect(toggle.getAttribute("aria-expanded")).toBe("false");
    expect(screen.queryByRole("list")).toBeNull();
  });

  it("settles nothing by opening the steps", async () => {
    const fns = shown(skill);

    await userEvent.click(screen.getByRole("button", { name: t("tipsHow") }));

    expect(fns.onOk).not.toHaveBeenCalled();
    expect(fns.onNever).not.toHaveBeenCalled();
  });

  it("draws a mark for every kind of tip without failing", () => {
    for (const id of ["skill-define", "quick-capture", "palette", "brainsty", "natural", "other"]) {
      const view = render(<Tip apart="right-3" tip={{ ...bare, id }} {...calls()} />);
      expect(view.container.querySelector("svg path")).not.toBeNull();
      view.unmount();
    }
  });

  it("speaks Spanish when that is adopted", () => {
    adopt("es");
    shown(bare);

    expect(screen.getByRole("status", { name: "¿Sabías que…?" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "No volver a mostrar" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Apagar los consejos" })).toBeTruthy();
  });
});
