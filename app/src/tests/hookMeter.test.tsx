import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import {
  type Counts,
  countsSaid,
  lookMeters,
  type Meter,
  quiet,
  quieted,
  quietKey,
  timesSaid,
  unheard,
  warningSaid,
} from "../hookMeter";
import { adopt } from "../locales";
import HookMeterFacts, { MeterFact } from "../ui/HookMeterFacts";
import HooksAmiss from "../ui/HooksAmiss";
import HookTriggerFields from "../ui/HookTriggerFields";
import { type HookTrigger, shortOnEveryTool } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  meters: [] as unknown,
  gate: null as Promise<void> | null,
  fail: false,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (cmd: string) => {
    ipc.calls.push(cmd);
    if (ipc.gate) await ipc.gate;
    if (ipc.fail) throw new Error("gone");
    return ipc.meters;
  },
}));

const NONE: Counts = {
  timedOut: 0,
  cutByAgent: 0,
  failed: 0,
  changed: 0,
  noInterpreter: 0,
  notStarted: 0,
  unregistered: 0,
  distroUnread: 0,
  notAllowed: 0,
  turnedOff: 0,
  published: 0,
};

const meter = (more: Partial<Meter> = {}): Meter => ({
  hook: "guard.sh",
  file: "guard",
  calls: 12,
  timed: 12,
  typicalMs: 300,
  slowMs: 1200,
  slowShare: 0.2,
  timeoutS: 20,
  unchecked: 0,
  counts: NONE,
  tools: [],
  seats: [],
  versions: [],
  version: null,
  last: "2026-12-08T10:00:00Z",
  warning: null,
  ...more,
});

const warned = (more: Partial<Meter> = {}, last = "2026-12-07T10:00:00Z"): Meter =>
  meter({
    unchecked: 3,
    warning: { slow: false, unchecked: 3, most: "no-interpreter", last },
    ...more,
  });

const trigger = (more: Partial<HookTrigger> = {}): HookTrigger => ({
  event: "before-tool",
  tools: "any",
  timeout: 3,
  agents: [],
  ...more,
});

const again = async () => {
  await act(async () => {
    window.dispatchEvent(new Event(AGENTS_CHANGED));
  });
};

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
  ipc.meters = [];
  ipc.gate = null;
  ipc.fail = false;
  quieted.put({ said: [] });
});

afterEach(cleanup);

describe("what the meter says", () => {
  it("says the calls, the typical and slow times and the deadline", () => {
    expect(timesSaid(meter())).toBe("12 calls · typical 0.3 s, slow 1.2 s · deadline 20 s");
  });

  it("says one call in the singular and leaves out what it does not know", () => {
    const one = meter({ calls: 1, typicalMs: null, slowMs: null, timeoutS: null });
    expect(timesSaid(one)).toBe("1 call");
    expect(timesSaid(meter({ typicalMs: 300, slowMs: null, timeoutS: null }))).toBe("12 calls");
  });

  it("drops the decimals of a time past ten seconds", () => {
    expect(timesSaid(meter({ typicalMs: 12_400, slowMs: 30_000 }))).toContain(
      "typical 12 s, slow 30 s",
    );
  });

  it("says only the outcomes that happened, in a fixed order", () => {
    const counts = { ...NONE, noInterpreter: 1, timedOut: 2, published: 1 };
    expect(countsSaid(counts)).toEqual([
      "2 cut at their deadline",
      "1 with no interpreter",
      "1 unchecked that published",
    ]);
    expect(countsSaid(NONE)).toEqual([]);
  });

  it("says nothing without a warning", () => {
    expect(warningSaid(meter())).toEqual([]);
  });

  it("says how near the deadline a slow hook runs", () => {
    const slow = meter({
      slowShare: 0.85,
      warning: { slow: true, unchecked: 0, most: null, last: null },
    });
    expect(warningSaid(slow)).toEqual([
      "Its slow time reaches 85% of its deadline: on a busy computer it will be cut, and the call will go through unchecked.",
    ]);
    expect(warningSaid({ ...slow, slowShare: null })).toEqual([]);
  });

  it("says the unchecked calls with their usual reason", () => {
    expect(warningSaid(warned())).toEqual([
      "3 calls went through unchecked in the last 7 days, mostly because nothing here runs it",
    ]);
  });

  it("says the unchecked calls alone when the usual outcome has no reason", () => {
    const some = warned();
    const bare = { ...some, warning: { ...some.warning, unchecked: 1, most: "not-allowed" } };
    expect(warningSaid(bare as Meter)).toEqual([
      "1 call went through unchecked in the last 7 days",
    ]);
    const none = { ...some, warning: { ...some.warning, unchecked: 2, most: null } };
    expect(warningSaid(none as Meter)).toEqual([
      "2 calls went through unchecked in the last 7 days",
    ]);
  });

  it("says slow and unchecked together", () => {
    const both = warned({
      slowShare: 0.9,
      warning: { slow: true, unchecked: 2, most: "failed", last: "2026-12-07T10:00:00Z" },
    });
    expect(warningSaid(both)).toHaveLength(2);
  });
});

describe("a quieted warning", () => {
  it("has a key that changes with the latest call and the usual outcome", () => {
    const base = warned();
    expect(quietKey(meter())).toBe("");
    expect(quietKey(base)).toBe("guard.sh||no-interpreter|2026-12-07T10:00:00Z");
    expect(quietKey(warned({}, "2026-12-08T09:00:00Z"))).not.toBe(quietKey(base));
    const other = { ...base, warning: { ...base.warning, most: "failed" } };
    expect(quietKey(other as Meter)).not.toBe(quietKey(base));
  });

  it("hides what was quieted and shows only what has a warning", () => {
    const one = warned();
    const two = warned({ hook: "other.sh" });
    const clean = meter({ hook: "fine.sh" });
    const all = [one, two, clean];
    expect(unheard(all, [])).toEqual([one, two]);
    quiet(all, [one]);
    expect(unheard(all, quieted.current().said)).toEqual([two]);
  });

  it("comes back when the latest call or the usual outcome changes", () => {
    const one = warned();
    quiet([one], [one]);
    const later = warned({}, "2026-12-08T09:00:00Z");
    expect(unheard([later], quieted.current().said)).toEqual([later]);
    const other = { ...one, warning: { ...one.warning, most: "failed" } } as Meter;
    expect(unheard([other], quieted.current().said)).toEqual([other]);
  });

  it("forgets the keys of warnings that no longer stand", () => {
    const one = warned();
    const two = warned({ hook: "other.sh" });
    quiet([one, two], [one, two]);
    expect(quieted.current().said).toHaveLength(2);
    quiet([two], [two]);
    expect(quieted.current().said).toEqual([quietKey(two)]);
    quiet([], []);
    expect(quieted.current().said).toEqual([]);
  });

  it("keeps a key only once", () => {
    const one = warned();
    quiet([one], [one]);
    quiet([one], [one]);
    expect(quieted.current().said).toEqual([quietKey(one)]);
  });
});

describe("looking at the meters", () => {
  it("shares one read between every caller while it is in flight", async () => {
    let open = () => {};
    ipc.gate = new Promise<void>((done) => {
      open = done;
    });
    const first = lookMeters();
    const second = lookMeters();
    expect(second).toBe(first);
    expect(ipc.calls).toEqual(["agent_hook_meters"]);
    open();
    await first;
    ipc.gate = null;
    await lookMeters();
    expect(ipc.calls).toHaveLength(2);
  });

  it("settles without a failure when the read fails", async () => {
    ipc.fail = true;
    await expect(lookMeters()).resolves.toBeUndefined();
    ipc.fail = false;
    await expect(lookMeters()).resolves.toBeUndefined();
  });
});

describe("a hook that is short on every tool", () => {
  it("needs a tool event, any tool and under five seconds", () => {
    expect(shortOnEveryTool(trigger())).toBe(true);
    expect(shortOnEveryTool(trigger({ event: "after-tool", timeout: 4 }))).toBe(true);
    expect(shortOnEveryTool(trigger({ timeout: 5 }))).toBe(false);
    expect(shortOnEveryTool(trigger({ tools: "shell" }))).toBe(false);
    expect(shortOnEveryTool(trigger({ event: "start" }))).toBe(false);
    expect(shortOnEveryTool(trigger({ event: "stop" }))).toBe(false);
    expect(shortOnEveryTool(trigger({ event: "prompt" }))).toBe(false);
  });

  it("is said under the timeout field while it holds", () => {
    const shown = render(<HookTriggerFields trigger={trigger()} onChange={() => {}} homes={[]} />);
    expect(screen.getByText(/It runs around every tool call with under 5 s/)).toBeTruthy();
    shown.rerender(
      <HookTriggerFields trigger={trigger({ timeout: 20 })} onChange={() => {}} homes={[]} />,
    );
    expect(screen.queryByText(/It runs around every tool call/)).toBeNull();
    shown.rerender(
      <HookTriggerFields trigger={trigger({ tools: "write" })} onChange={() => {}} homes={[]} />,
    );
    expect(screen.queryByText(/It runs around every tool call/)).toBeNull();
  });
});

describe("the meter on a hook's card", () => {
  const facts = (value: Meter | undefined) =>
    render(
      <dl>
        <MeterFact meter={value} />
      </dl>,
    );

  it("says there are no calls yet", () => {
    facts(undefined);
    expect(screen.getByText("Last 30 days")).toBeTruthy();
    expect(screen.getByText("No calls yet")).toBeTruthy();
  });

  it("says the times, the counts and the warning, with the parts by tool and place", () => {
    facts(
      warned({
        counts: { ...NONE, noInterpreter: 3 },
        tools: [
          { ...meter(), name: null },
          { ...meter({ calls: 4 }), name: "Bash" },
        ] as never,
        seats: [
          { ...meter(), name: null },
          { ...meter({ calls: 2 }), name: "Ubuntu" },
        ] as never,
      }),
    );
    expect(screen.getByText("12 calls · typical 0.3 s, slow 1.2 s · deadline 20 s")).toBeTruthy();
    expect(screen.getByText("3 with no interpreter")).toBeTruthy();
    expect(screen.getByRole("note").textContent).toContain("3 calls went through unchecked");
    expect(screen.getByText("By tool")).toBeTruthy();
    expect(screen.getByText(/^No tool · 12 calls/)).toBeTruthy();
    expect(screen.getByText(/^Bash · 4 calls/)).toBeTruthy();
    expect(screen.getByText("By place")).toBeTruthy();
    expect(screen.getByText(/^This computer · 12 calls/)).toBeTruthy();
    expect(
      screen.getByText(/^Ubuntu · 2 calls|WSL.*Ubuntu.*· 2 calls|.*Ubuntu.* · 2 calls/),
    ).toBeTruthy();
    expect(screen.getByText(/Tisty only measures/)).toBeTruthy();
  });

  it("says nothing of the parts, the warning or its note for a hook that runs well", () => {
    facts(meter());
    expect(screen.queryByRole("note")).toBeNull();
    expect(screen.queryByText("By tool")).toBeNull();
    expect(screen.queryByText("By place")).toBeNull();
    expect(screen.queryByText(/Tisty only measures/)).toBeNull();
  });

  it("lists the calls by version, the one you see apart from the earlier ones", () => {
    render(
      <dl>
        <MeterFact
          meter={meter({
            versions: [
              { ...meter({ calls: 5 }), name: "aaaaaaaaaaaa" },
              { ...meter({ calls: 3 }), name: "bbbbbbbbbbbb" },
            ] as never,
            version: "bbbbbbbbbbbb",
          })}
          print="bbbbbbbbbbbb0123456789"
        />
      </dl>,
    );
    expect(screen.getByText("By version")).toBeTruthy();
    expect(screen.getByText(/^The one you see · 3 calls/)).toBeTruthy();
    expect(screen.getByText(/^An earlier one \(aaaaaaaaaaaa\) · 5 calls/)).toBeTruthy();
  });

  it("has no list by version when the meter has none", () => {
    facts(meter());
    expect(screen.queryByText("By version")).toBeNull();
  });

  describe("the note that its latest call ran an earlier version", () => {
    const older = meter({ version: "aaaaaaaaaaaa" });
    const note = /ran an earlier version than the one you see/;
    const shown = (value: Meter, print: string, waits: boolean) =>
      render(
        <dl>
          <MeterFact meter={value} print={print} waits={waits} />
        </dl>,
      );

    it("shows when it waits and the latest call ran another version", () => {
      shown(older, "bbbbbbbbbbbb0123", true);
      expect(screen.getByRole("note").textContent).toMatch(note);
    });

    it("stays hidden when nothing waits", () => {
      shown(older, "bbbbbbbbbbbb0123", false);
      expect(screen.queryByText(note)).toBeNull();
    });

    it("stays hidden when the latest call ran the version you see", () => {
      shown(older, "aaaaaaaaaaaa0123", true);
      expect(screen.queryByText(note)).toBeNull();
    });

    it("stays hidden when no call said its version", () => {
      shown(meter(), "bbbbbbbbbbbb0123", true);
      expect(screen.queryByText(note)).toBeNull();
    });
  });

  it("finds its meter by the hook's name", async () => {
    ipc.meters = [meter({ hook: "other.sh", calls: 99 }), meter({ calls: 7 })];
    render(
      <dl>
        <HookMeterFacts name="guard.sh" />
      </dl>,
    );
    expect(await screen.findByText(/^7 calls/)).toBeTruthy();
    expect(screen.queryByText(/99 calls/)).toBeNull();
  });
});

describe("the block of hooks worth a look", () => {
  const title = "One of your hooks is worth a look";

  it("shows nothing when no hook has a warning", async () => {
    ipc.meters = [meter()];
    const { container } = render(<HooksAmiss onDoc={() => {}} />);
    await waitFor(() => expect(ipc.calls).toContain("agent_hook_meters"));
    await again();
    expect(container.textContent).toBe("");
  });

  it("names each hook with what it saw and opens its document", async () => {
    ipc.meters = [warned(), meter({ hook: "fine.sh" })];
    const onDoc = vi.fn();
    render(<HooksAmiss onDoc={onDoc} />);
    expect(await screen.findByRole("region", { name: title })).toBeTruthy();
    expect(screen.getByText("guard.sh")).toBeTruthy();
    expect(screen.queryByText("fine.sh")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Open" }));
    expect(onDoc).toHaveBeenCalledWith("guard");
  });

  it("counts several hooks in its title", async () => {
    ipc.meters = [warned(), warned({ hook: "other.sh", file: "other" })];
    render(<HooksAmiss onDoc={() => {}} />);
    expect(
      await screen.findByRole("region", { name: "2 of your hooks are worth a look" }),
    ).toBeTruthy();
  });

  it("leaves out a hook whose page is gone, and offers no Open without a way to open", async () => {
    ipc.meters = [warned({ file: null })];
    render(<HooksAmiss onDoc={() => {}} />);
    await again();
    expect(screen.queryByRole("region")).toBeNull();
    cleanup();
    ipc.meters = [warned()];
    render(<HooksAmiss />);
    await screen.findByRole("region", { name: title });
    expect(screen.queryByRole("button", { name: "Open" })).toBeNull();
  });

  it("hides on Not now and returns only with a new warning", async () => {
    ipc.meters = [warned()];
    render(<HooksAmiss onDoc={() => {}} />);
    await screen.findByRole("region", { name: title });
    fireEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("region")).toBeNull();
    await again();
    expect(screen.queryByRole("region")).toBeNull();
    ipc.meters = [warned({}, "2026-12-08T09:30:00Z")];
    await again();
    expect(await screen.findByRole("region", { name: title })).toBeTruthy();
  });
});
