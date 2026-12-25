import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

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
import { handOf } from "../plugins/gesture";
import { PROPOSE_METHOD, proposes } from "../plugins/linkedProposing";
import { forgetNoes, NOES_IN_A_ROW } from "../plugins/noes";
import { RUN_METHOD, runs } from "../plugins/processAsking";
import PluginAsking from "../ui/PluginAsking";
import { SETTLES_MS } from "../ui/settled";

const call = vi.mocked(pluginCall);
const yes = vi.mocked(pluginProcessYes);
const cancel = vi.mocked(pluginCancel);

const ARGS = { name: "tidy.sh", script: "echo hi >&2\nexit 3\n", timeoutMs: 20_000 };
const ENDED = { code: 3, error: { text: "hi", cut: false }, timedOut: false, tookMs: 12 };
const DECLINED = {
  answer: "declined",
  code: null,
  error: null,
  timedOut: false,
  tookMs: null,
};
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
) => runs(plugin(), handOf(allowed))[RUN_METHOD].run(args, signal);

const propose = () =>
  proposes(
    plugin(),
    handOf(() => true),
  )[PROPOSE_METHOD].run(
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

const screenful = { fits: true, watched: [] as { see: (ratio: number) => void; at: Element }[] };

class Watching {
  private readonly tell: (all: object[]) => void;
  constructor(tell: (all: object[]) => void) {
    this.tell = tell;
  }
  observe(at: Element) {
    const see = (ratio: number) =>
      this.tell([{ isIntersecting: ratio > 0, intersectionRatio: ratio }]);
    screenful.watched.push({ see, at });
    if (screenful.fits) see(1);
  }
  disconnect() {
    screenful.watched = [];
  }
}

const latest = () => screenful.watched[screenful.watched.length - 1];
const reachEnd = (ratio = 1) => act(() => latest()?.see(ratio));

beforeEach(() => {
  screenful.fits = true;
  screenful.watched = [];
  vi.stubGlobal("IntersectionObserver", Watching);
  call.mockReset();
  yes.mockReset();
  yes.mockResolvedValue(ENDED);
  cancel.mockClear();
  forgetNoes();
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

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
    expect(reply).toStrictEqual({
      answer: "done",
      code: 3,
      error: { text: "hi", cut: false },
      timedOut: false,
      tookMs: 12,
    });
    expect(JSON.stringify(reply)).not.toMatch(/ticket|print|bash|tidy|echo/);
    expect(yes).toHaveBeenCalledExactlyOnceWith("acme", "ticket-1", "token");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("tells the plugin a cut script ended with no code", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    yes.mockResolvedValue({
      code: null,
      error: { text: "", cut: false },
      timedOut: true,
      tookMs: 20000,
    });
    const answered = run();

    await answer("pluginRunYes");

    await expect(answered).resolves.toStrictEqual({
      answer: "done",
      code: null,
      error: { text: "", cut: false },
      timedOut: true,
      tookMs: 20000,
    });
  });

  it("answers declined to a no and runs nothing", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    await answer("pluginRunNo");

    await expect(answered).resolves.toStrictEqual(DECLINED);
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
    await expect(run()).resolves.toStrictEqual(DECLINED);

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

    await expect(second).resolves.toMatchObject({ answer: "done" });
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
    await expect(second).resolves.toMatchObject({ answer: "done" });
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
      await expect(answered).resolves.toMatchObject(
        ask === propose ? { answer: "declined", items } : { answer: "declined" },
      );
    }
    expect(call).toHaveBeenCalledTimes(NOES_IN_A_ROW);

    await expect(run({ ...ARGS, script: "other\n" })).resolves.toStrictEqual(DECLINED);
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

    await expect(gone).resolves.toStrictEqual(DECLINED);
    expect(screen.queryByRole("dialog")).toBeNull();
    const again = run();
    expect(await screen.findByRole("dialog")).toBeTruthy();
    await answer("pluginRunYes");
    await expect(again).resolves.toMatchObject({ answer: "done" });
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
    expect(document.activeElement).toBe(screen.getByRole("heading"));
    expect((button("pluginRunYes") as HTMLButtonElement).disabled).toBe(true);
    await userEvent.click(button("pluginRunYes"));
    await userEvent.click(button("pluginRunNo"));
    await userEvent.keyboard("{Escape}");
    expect(screen.getByRole("dialog")).toBeTruthy();
    expect(yes).not.toHaveBeenCalled();

    await settle();
    expect((button("pluginRunYes") as HTMLButtonElement).disabled).toBe(false);
    await userEvent.click(button("pluginRunYes"));
    await expect(answered).resolves.toMatchObject({ answer: "done" });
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
    end({ code: null, error: { text: "", cut: false }, timedOut: false, tookMs: 5 });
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
    const method = runs(
      plugin(),
      handOf(() => true),
    )[RUN_METHOD];

    expect(method.permission).toBe("processes.run");
    expect(method.patient).toBe(true);
  });
});

describe("the yes to a script waits for its end", () => {
  const isOff = () => (button("pluginRunYes") as HTMLButtonElement).disabled;
  const said = () => screen.getByRole("status").textContent;

  it("counts at once when the script fits whole", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();
    await screen.findByRole("dialog");
    expect(said()).toBe(t("pluginRunSeen"));

    await answer("pluginRunYes");

    await expect(answered).resolves.toMatchObject({ answer: "done" });
  });

  it("stays off, and says why, until the end was on screen, and on once it was", async () => {
    screenful.fits = false;
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();
    await screen.findByRole("dialog");
    await settle();

    expect(isOff()).toBe(true);
    expect(said()).toBe(t("pluginRunUnseen"));
    const why = button("pluginRunYes").getAttribute("aria-describedby");
    expect(document.getElementById(why ?? "")).toBe(screen.getByRole("status"));
    await userEvent.click(button("pluginRunYes"));
    expect(yes).not.toHaveBeenCalled();

    reachEnd(0.4);
    expect(isOff()).toBe(true);
    reachEnd();
    expect(isOff()).toBe(false);
    expect(said()).toBe(t("pluginRunSeen"));
    reachEnd(0);
    expect(isOff()).toBe(false);

    await userEvent.click(button("pluginRunYes"));
    await expect(answered).resolves.toMatchObject({ answer: "done" });
  });

  it("watches what stands after the whole script, inside what scrolls", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();
    const dialog = await screen.findByRole("dialog");

    const end = latest()?.at;
    expect(end?.textContent).toBe(t("pluginRunEnd"));
    expect(end?.previousElementSibling).toBe(dialog.querySelector("pre"));
    expect(end?.parentElement).toBe(screen.getByRole("region", { name: t("pluginRunScript") }));

    await answer("pluginRunNo");
    await answered;
  });

  it("can be refused without reading it", async () => {
    screenful.fits = false;
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();

    await answer("pluginRunNo");

    await expect(answered).resolves.toMatchObject({ answer: "declined", code: null });
  });

  it("is asked again for the next script, however the last one was read", async () => {
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const first = run();
    await answer("pluginRunYes");
    await first;

    screenful.fits = false;
    call.mockResolvedValue(looked({ ticket: "ticket-2", print: "print-2" }));
    const second = run();
    await screen.findByRole("dialog");
    await settle();

    expect(isOff()).toBe(true);
    await answer("pluginRunNo");
    await second;
  });

  it("reaches the script and its end by the keyboard, then the yes", async () => {
    screenful.fits = false;
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();
    await screen.findByRole("dialog");
    await settle();
    expect(document.activeElement).toBe(screen.getByRole("heading"));

    await userEvent.tab();
    expect(document.activeElement).toBe(screen.getByRole("region", { name: t("pluginRunScript") }));
    await userEvent.tab();
    expect(document.activeElement?.textContent).toBe(t("pluginRunEnd"));
    reachEnd();
    await userEvent.tab();
    await userEvent.tab();
    expect(document.activeElement).toBe(button("pluginRunYes"));
    await userEvent.keyboard("{Enter}");

    await expect(answered).resolves.toMatchObject({ answer: "done" });
  });

  it("never comes on where nothing can tell what is on screen", async () => {
    vi.stubGlobal("IntersectionObserver", undefined);
    render(<PluginAsking />);
    call.mockResolvedValue(looked());
    const answered = run();
    await screen.findByRole("dialog");
    await settle();

    expect(isOff()).toBe(true);
    await answer("pluginRunNo");
    await answered;
  });
});
