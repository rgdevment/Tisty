import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginCancel: vi.fn(async () => undefined),
  pluginLinkedYes: vi.fn(async () => undefined),
  pluginAgentsYes: vi.fn(async () => undefined),
  pluginProcessYes: vi.fn(),
  callToken: () => "token",
}));

import { pluginCall, pluginCancel, pluginProcessYes } from "../api/plugins";
import { fill, t } from "../locales";
import { NUMBERS } from "../plugins/api";
import { PROPOSE_METHOD, proposes } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import { RUN_METHOD, runs } from "../plugins/processAsking";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginProcessYes);
const cancel = vi.mocked(pluginCancel);

const ARGS = { name: "tidy.sh", script: "echo hi >&2\nexit 3\n", seconds: 20 };
const ENDED = { code: 3, said: "hi", timedOut: false, tookMs: 12 };
const WITH = "C:/Program Files/Git/bin/bash.exe";

const looked = (over: Record<string, unknown> = {}) => ({
  ticket: "ticket-1",
  print: "print-1",
  name: "tidy.sh",
  with: WITH,
  script: "echo hi >&2\nexit 3\n",
  lines: 2,
  seconds: 20,
  ...over,
});

const written = (n: number) => ({
  kind: "ask",
  ticket: `ticket-${n}`,
  print: `written-${n}`,
  at: "C:/Users/me/.claude/skills/a.md",
  title: "Voice",
  does: "changes",
  lines: [{ side: "same", text: "kept line" }],
  onlyEndings: false,
});

const plugin = (): OpenPlugin =>
  ({
    id: "acme",
    name: "Acme",
    granted: ["processes.run", "linked.write"],
    hears: [],
  }) as unknown as OpenPlugin;

const run = (
  args: unknown = ARGS,
  { allowed = () => true, signal = undefined } = {} as {
    allowed?: () => boolean;
    signal?: AbortSignal;
  },
) => runs(plugin(), allowed)[RUN_METHOD].run(args, signal);

const propose = () =>
  proposes(plugin(), () => true)[PROPOSE_METHOD].run(
    { changes: [{ path: "{home}/.claude/skills/a.md", do: "write", doc: "doc-1" }] },
    undefined,
  );

const button = (word: Parameters<typeof t>[0]) => screen.getByRole("button", { name: t(word) });

const settle = () => act(() => new Promise((done) => setTimeout(done, SETTLES_MS + 50)));

// The person looks, waits for the buttons to count, and presses one.
async function answer(word: Parameters<typeof t>[0]) {
  await screen.findByRole("dialog");
  await settle();
  await userEvent.click(button(word));
}

beforeEach(() => {
  call.mockReset();
  yes.mockReset();
  yes.mockResolvedValue(ENDED);
  cancel.mockClear();
  forgetNoes();
});
afterEach(cleanup);

describe("a plugin asks to run a script", () => {
  it("shows the person the file, the program, the lines, the seconds and the whole script", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    const dialog = await screen.findByRole("dialog", { name: fill("pluginRunTitle", "Acme") });

    expect(dialog.closest(".tisty-own")).not.toBeNull();
    expect(dialog.textContent).toContain("tidy.sh");
    expect(dialog.textContent).toContain(WITH);
    expect(dialog.textContent).toContain(t("pluginRunLines"));
    expect(dialog.textContent).toContain(t("pluginRunSeconds"));
    const facts = [...dialog.querySelectorAll("dd")].map((one) => one.textContent);
    expect(facts.slice(-2)).toStrictEqual(["2", "20"]);
    expect(dialog.querySelector("pre")?.textContent).toBe("echo hi >&2\nexit 3\n");
    expect(call).toHaveBeenCalledExactlyOnceWith("acme", RUN_METHOD, ARGS, "token");
    await answer("pluginRunNo");
    await answered;
  });

  it("runs on a yes and tells the plugin the result, and neither a script path nor the ticket", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    await answer("pluginRunYes");

    const reply = await answered;
    expect(reply).toStrictEqual({ answer: "ran", ...ENDED });
    expect(JSON.stringify(reply)).not.toMatch(/ticket|print|bash|tidy|echo/);
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", "token");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("tells the plugin a cut script ended with no code", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockResolvedValue({ code: null, said: "", timedOut: true, tookMs: 20000 });
    const answered = run();

    await answer("pluginRunYes");

    await expect(answered).resolves.toStrictEqual({
      answer: "ran",
      code: null,
      said: "",
      timedOut: true,
      tookMs: 20000,
    });
  });

  it("answers declined to a no and runs nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    await answer("pluginRunNo");

    await expect(answered).resolves.toStrictEqual({ answer: "declined" });
    expect(yes).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("does not ask again for the very script the person said no to", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = run();
    await answer("pluginRunNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    await expect(run()).resolves.toStrictEqual({ answer: "declined" });

    expect(call).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();
  });

  it("asks about another script even after a no", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = run();
    await answer("pluginRunNo");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2", print: "print-2" }));
    const second = run({ ...ARGS, script: "exit 0\n" });
    await answer("pluginRunYes");

    await expect(second).resolves.toMatchObject({ answer: "ran" });
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-2", "token");
  });

  it("does not remember a yes: the same script asks again", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = run();
    await answer("pluginRunYes");
    await first;

    call.mockResolvedValue(looked({ ticket: "ticket-2" }));
    const second = run();

    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginRunYes");
    await expect(second).resolves.toMatchObject({ answer: "ran" });
    expect(yes).toHaveBeenCalledTimes(2);
    expect(yes).toHaveBeenLastCalledWith("acme", "ticket-2", "token");
  });

  it("stops asking, here and in linked.propose, after so many noes in a row between the two", async () => {
    render(<PluginAsking />);
    let n = 0;
    call.mockImplementation(async (_id, method) => {
      n += 1;
      return method === RUN_METHOD ? looked({ print: `print-${n}` }) : written(n);
    });
    const asks = [run, propose, run];
    const items = [{ path: "{home}/.claude/skills/a.md", answer: "declined" }];
    expect(asks).toHaveLength(NOES_IN_A_ROW);
    for (const ask of asks) {
      const answered = ask();
      await answer(ask === propose ? "pluginWriteNo" : "pluginRunNo");
      await expect(answered).resolves.toStrictEqual(
        ask === propose ? { answer: "declined", items } : { answer: "declined" },
      );
    }
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);

    await expect(run({ ...ARGS, script: "other\n" })).resolves.toStrictEqual({
      answer: "declined",
    });
    await expect(propose()).resolves.toStrictEqual({ answer: "declined", items });

    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(yes).not.toHaveBeenCalled();
  });

  it("counts a yes as the end of the noes in a row", async () => {
    render(<PluginAsking />);
    let n = 0;
    call.mockImplementation(async () => looked({ print: `print-${++n}` }));
    for (const word of ["pluginRunNo", "pluginRunNo", "pluginRunYes", "pluginRunNo"] as const) {
      const answered = run();
      await answer(word);
      await answered;
    }

    const fifth = run();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginRunNo");
    await fifth;
    expect(call).toHaveBeenCalledTimes(5);
  });

  it("does not count a plugin that goes away as a no", async () => {
    render(<PluginAsking />);
    const halt = new AbortController();
    call.mockResolvedValue(looked());
    const gone = run(ARGS, { signal: halt.signal });
    await screen.findByRole("dialog");

    act(() => halt.abort());

    await expect(gone).resolves.toStrictEqual({ answer: "declined" });
    expect(screen.queryByRole("dialog")).toBeNull();
    const again = run();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginRunYes");
    await expect(again).resolves.toMatchObject({ answer: "ran" });
  });

  it("is denied while the plugin is out of sight, before Rust is asked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());

    await expect(run(ARGS, { allowed: () => false })).rejects.toMatchObject({ code: "denied" });

    expect(call).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("shows nothing when the command ended while Rust looked", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const allowed = vi.fn().mockReturnValueOnce(true).mockReturnValue(false);

    await expect(run(ARGS, { allowed })).rejects.toMatchObject({ code: "denied" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("takes no answer, yes or no, before the person could see the question", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    await screen.findByRole("dialog");
    expect(document.activeElement).toBe(button("pluginRunNo"));
    expect((button("pluginRunYes") as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(button("pluginRunYes"));
    await userEvent.click(button("pluginRunNo"));
    await userEvent.keyboard("{Escape}");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(yes).not.toHaveBeenCalled();

    await settle();
    expect((button("pluginRunYes") as HTMLButtonElement).disabled).toBe(false);
    await userEvent.click(button("pluginRunYes"));
    await expect(answered).resolves.toMatchObject({ answer: "ran" });
  });

  it("stops the run with the same token when the call is aborted while it runs", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    type Ended = Awaited<ReturnType<typeof pluginProcessYes>>;
    let end: (ended: Ended) => void = () => undefined;
    yes.mockReturnValue(
      new Promise<Ended>((done) => {
        end = done;
      }),
    );
    const halt = new AbortController();
    const answered = run(ARGS, { signal: halt.signal });

    await answer("pluginRunYes");
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", "token");
    expect(cancel).not.toHaveBeenCalled();
    act(() => halt.abort());

    expect(cancel).toHaveBeenCalledExactlyOnceWith("acme", "token");
    end({ code: null, said: "", timedOut: false, tookMs: 5 });
    await answered;
  });

  it("does not cancel a run that ended before the abort", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const halt = new AbortController();
    const answered = run(ARGS, { signal: halt.signal });
    await answer("pluginRunYes");
    await answered;

    act(() => halt.abort());

    expect(cancel).not.toHaveBeenCalled();
  });

  it("hands the plugin the code of a refusal from Rust when it is asked", async () => {
    render(<PluginAsking />);
    for (const code of ["missing", "denied", "invalid", "too-big", "busy"] as const) {
      call.mockRejectedValueOnce({ code: NUMBERS[code], message: code });
      await expect(run()).rejects.toMatchObject({ code });
    }
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("hands the plugin the code of a refusal from Rust when it is run", async () => {
    render(<PluginAsking />);
    for (const [said, code] of [
      [{ code: NUMBERS.missing, message: "missing" }, "missing"],
      [{ code: NUMBERS.denied, message: "denied" }, "denied"],
      [{ code: NUMBERS.failed, message: "failed" }, "failed"],
      [{ code: NUMBERS.timeout, message: "timeout" }, "timeout"],
      ["something odd", "failed"],
    ]) {
      call.mockResolvedValue(looked());
      yes.mockRejectedValueOnce(said);
      const answered = run().catch((problem: unknown) => problem);
      await answer("pluginRunYes");
      await expect(answered).resolves.toMatchObject({ code });
    }
  });

  it("refuses a second call of the plugin while one is open", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = run();
    await screen.findByRole("dialog");

    await expect(run()).rejects.toMatchObject({ code: "busy" });

    await answer("pluginRunNo");
    await first;
  });

  it("goes by the permission to run, and runs no clock", () => {
    const method = runs(plugin(), () => true)[RUN_METHOD];

    expect(method.permission).toBe("processes.run");
    expect(method.patient).toBe(true);
  });
});
