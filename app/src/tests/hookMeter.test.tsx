import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import {
  type Counts,
  calendar,
  dayKey,
  gradeKey,
  lasted,
  lookMeters,
  lookSkillUse,
  lowGrade,
  type Meter,
  quiet,
  quieted,
  quietKey,
  type Score,
  type ScorePart,
  type Signal,
  seconds,
  unheard,
  waitSaid,
  warningSaid,
  weakestSaid,
} from "../hookMeter";
import { adopt } from "../locales";
import HooksAmiss from "../ui/HooksAmiss";
import HookTriggerFields from "../ui/HookTriggerFields";
import { type HookTrigger, shortOnEveryTool } from "../userHooks";

const ipc = vi.hoisted(() => ({
  calls: [] as string[],
  meters: [] as unknown,
  gate: null as Promise<void> | null,
  fail: false,
  use: true,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (cmd: string) => {
    ipc.calls.push(cmd);
    if (cmd === "agent_skill_use") return ipc.use;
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
  ran: 12,
  totalMs: 4000,
  acted: 0,
  first: "2026-11-20T10:00:00Z",
  days: [],
  slowest: [],
  tools: [],
  toolsRest: null,
  seats: [],
  versions: [],
  version: null,
  last: "2026-12-08T10:00:00Z",
  warning: null,
  score: null,
  ...more,
});

const warned = (more: Partial<Meter> = {}, last = "2026-12-07T10:00:00Z"): Meter =>
  meter({
    unchecked: 3,
    warning: { slow: false, unchecked: 3, most: "no-interpreter", last },
    ...more,
  });

const PARTS: ScorePart[] = [
  { kind: "reliable", grade: 5, why: "all", advice: null },
  { kind: "effect", grade: 3, why: "never", advice: "leave", count: 12 },
  { kind: "fast", grade: 4, why: "said", advice: null },
  { kind: "fits", grade: 4, why: "all", advice: null },
];

const scored = (more: Partial<Score> = {}): Score => ({
  grade: 3,
  wait: null,
  before: null,
  cap: null,
  since: null,
  parts: PARTS,
  signals: null,
  versions: [],
  ...more,
});

const NEVER = "It ran 12 times and never changed anything.";

const signal = (kind: Signal["kind"], level: Signal["level"] = "high"): Signal => ({
  kind,
  level,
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

beforeEach(async () => {
  adopt("en");
  ipc.meters = [];
  ipc.gate = null;
  ipc.fail = false;
  ipc.use = true;
  quieted.put({ said: [] });
  // The meters and the setting are state the module keeps, so the last test's would answer here.
  await lookMeters();
  await lookSkillUse();
  ipc.calls.length = 0;
});

afterEach(cleanup);

describe("what the meter says", () => {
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

describe("what the score says", () => {
  it("says the weakest component, or the signal that capped the grade", () => {
    expect(weakestSaid(meter({ score: scored() }))).toBe(NEVER);
    expect(weakestSaid(meter())).toBeNull();
    const capped = scored({ grade: 2, cap: "secret", signals: [signal("secret", "critical")] });
    expect(weakestSaid(meter({ score: capped }))).toBe(
      "Its script reads like it holds a credential.",
    );
    expect(weakestSaid(meter({ score: { ...capped, signals: [] } }))).toBeNull();
  });

  it("skips a component with no grade and says nothing when none has one", () => {
    const parts: ScorePart[] = PARTS.map((one) => ({ ...one, grade: null }));
    expect(weakestSaid(meter({ score: scored({ parts }) }))).toBeNull();
  });

  const alone = (part: ScorePart, more: Partial<Meter> = {}, event?: HookTrigger["event"]) =>
    weakestSaid(meter({ score: scored({ parts: [part] }), ...more }), event);

  it("says what each reason means", () => {
    const part = (more: Partial<ScorePart>): ScorePart => ({
      kind: "effect",
      grade: 3,
      why: "never",
      advice: null,
      ...more,
    });
    expect(alone(part({ kind: "reliable", why: "all" }))).toBe("Every call was checked.");
    expect(alone(part({ kind: "fits", why: "all" }))).toBe("It runs as it declares.");
    expect(alone(part({ kind: "reliable", why: "some", count: 2, of: 12 }))).toBe(
      "2 of 12 calls went through unchecked.",
    );
    expect(alone(part({ why: "never", count: 1 }))).toBe(
      "It ran 1 time and never changed anything.",
    );
    expect(alone(part({ why: "early" }))).toContain("too soon to tell");
    expect(alone(part({ why: "few" }))).toBeNull();
  });

  it("says how long it takes", () => {
    const fast = { kind: "fast", grade: 4, why: "said", advice: null } as const;
    expect(alone(fast)).toBe("It usually takes 0.3 s; one call in ten takes over 1.2 s.");
    expect(alone(fast, { typicalMs: null })).toBeNull();
  });

  it("says what it stopped by the event: stopped, or turns handed back", () => {
    const on = {
      kind: "effect",
      grade: 4,
      why: "on",
      advice: null,
      count: 3,
      name: "Bash",
    } as const;
    expect(alone(on)).toBe("It stopped 3 calls, all on Bash.");
  });

  it("says what it did without a tool name, by the event", () => {
    const open = { kind: "effect", grade: 4, why: "on", advice: null, count: 3 } as const;
    expect(alone(open)).toBe("It stopped 3 calls.");
    expect(alone(open, {}, "stop")).toBe("It handed the turn back 3 times.");
    expect(alone({ ...open, count: 1 })).toBe("It stopped 1 call.");
    expect(alone({ ...open, count: 1 }, {}, "stop")).toBe("It handed the turn back 1 time.");
  });

  it("says no rating yet, with the hours of use it waits for", () => {
    const wait = (hours: number) =>
      scored({ grade: null, wait: { hours, ofHours: 8, calls: 30, ofCalls: 20 } });
    expect(waitSaid(meter({ ran: 30, score: wait(3) }))).toBe(
      "No rating yet · 3 of 8 hours of use",
    );
    expect(waitSaid(meter({ ran: 30, score: wait(8) }))).toBe("No rating yet");
    expect(waitSaid(meter({ ran: 30 }))).toBe("No rating yet");
    expect(waitSaid(meter({ ran: 5, score: wait(3) }))).toBe("Hardly used: 5 calls in 30 days");
    expect(waitSaid(meter({ ran: 1 }))).toBe("Hardly used: 1 call in 30 days");
  });

  it("drops the decimals of a time past ten seconds", () => {
    expect(seconds(1200)).toBe("1.2 s");
    expect(seconds(12_400)).toBe("12 s");
  });

  it("says a time in seconds, minutes or hours", () => {
    expect(lasted(4000)).toBe("4 s");
    expect(lasted(125_000)).toMatch(/2.*min.*5.*s/);
    expect(lasted(3_660_000)).toMatch(/1.*h.*1.*min/);
    expect(lasted(7_200_000)).toMatch(/^2.*h/);
  });

  it("has a low grade only at two or under, with its own key by version", () => {
    const low = (grade: number, version: string | null = null) =>
      meter({ score: scored({ grade }), version });
    expect(lowGrade(low(2))).toBe(2);
    expect(lowGrade(low(1))).toBe(1);
    expect(lowGrade(low(3))).toBeNull();
    expect(lowGrade(meter())).toBeNull();
    expect(gradeKey(low(3))).toBe("");
    expect(gradeKey(low(2, "aaa"))).toBe("guard.sh|grade:2|aaa");
    expect(gradeKey(low(2, "bbb"))).not.toBe(gradeKey(low(2, "aaa")));
    expect(gradeKey(low(1, "aaa"))).not.toBe(gradeKey(low(2, "aaa")));
  });
});

describe("the month in thirty days", () => {
  const now = new Date(2026, 11, 9, 15, 0);

  it("has thirty local days, ending today", () => {
    const bars = calendar(meter(), now);
    expect(bars).toHaveLength(30);
    expect(bars[0].day).toBe("2026-11-10");
    expect(bars[29].day).toBe("2026-12-09");
    expect(dayKey(new Date(2026, 0, 5))).toBe("2026-01-05");
    expect(bars.every((one) => one.calls === 0 && !one.starts)).toBe(true);
  });

  it("puts a day's calls on its day", () => {
    const bars = calendar(
      meter({ days: [{ day: "2026-12-01", calls: 4, unchecked: 1, acted: 2 }] }),
      now,
    );
    expect(bars.find((one) => one.day === "2026-12-01")).toMatchObject({
      calls: 4,
      unchecked: 1,
      acted: 2,
    });
  });

  it("marks where this version starts only when an earlier one ran before it in the window", () => {
    const since = new Date(2026, 11, 1, 12).toISOString();
    const days = [{ day: "2026-11-15", calls: 3, unchecked: 0, acted: 0 }];
    const starts = (m: Meter) =>
      calendar(m, now)
        .filter((one) => one.starts)
        .map((one) => one.day);
    expect(starts(meter({ days, score: scored({ since }) }))).toEqual(["2026-12-01"]);
    expect(starts(meter({ days: [], score: scored({ since }) }))).toEqual([]);
    expect(
      starts(meter({ days, score: scored({ since: new Date(2026, 9, 1).toISOString() }) })),
    ).toEqual([]);
    expect(starts(meter({ days, score: scored({ since: null }) }))).toEqual([]);
  });
});

describe("a quieted warning", () => {
  const amiss = (one: Meter, grade: number | null = null) => ({ meter: one, warned: true, grade });
  const lowOne = (more: Partial<Meter> = {}) =>
    meter({ version: "aaaaaaaaaaaa", score: scored({ grade: 2 }), ...more });

  it("has a key that changes with the latest call and the usual outcome", () => {
    const base = warned();
    expect(quietKey(meter())).toBe("");
    expect(quietKey(base)).toBe("guard.sh||no-interpreter|2026-12-07T10:00:00Z");
    expect(quietKey(warned({}, "2026-12-08T09:00:00Z"))).not.toBe(quietKey(base));
    const other = { ...base, warning: { ...base.warning, most: "failed" } };
    expect(quietKey(other as Meter)).not.toBe(quietKey(base));
  });

  it("keeps its key when the meter also has a score", () => {
    expect(quietKey(warned({ score: scored({ grade: 1 }) }))).toBe(quietKey(warned()));
  });

  it("hides what was quieted and shows only what has a warning", () => {
    const one = warned();
    const two = warned({ hook: "other.sh" });
    const clean = meter({ hook: "fine.sh" });
    const all = [one, two, clean];
    expect(unheard(all, [])).toEqual([amiss(one), amiss(two)]);
    quiet(all, [amiss(one)]);
    expect(unheard(all, quieted.current().said)).toEqual([amiss(two)]);
  });

  it("comes back when the latest call or the usual outcome changes", () => {
    const one = warned();
    quiet([one], [amiss(one)]);
    const later = warned({}, "2026-12-08T09:00:00Z");
    expect(unheard([later], quieted.current().said)).toEqual([amiss(later)]);
    const other = { ...one, warning: { ...one.warning, most: "failed" } } as Meter;
    expect(unheard([other], quieted.current().said)).toEqual([amiss(other)]);
  });

  it("forgets the keys of warnings that no longer stand", () => {
    const one = warned();
    const two = warned({ hook: "other.sh" });
    quiet([one, two], [amiss(one), amiss(two)]);
    expect(quieted.current().said).toHaveLength(2);
    quiet([two], [amiss(two)]);
    expect(quieted.current().said).toEqual([quietKey(two)]);
    quiet([], []);
    expect(quieted.current().said).toEqual([]);
  });

  it("keeps a key only once", () => {
    const one = warned();
    quiet([one], [amiss(one)]);
    quiet([one], [amiss(one)]);
    expect(quieted.current().said).toEqual([quietKey(one)]);
  });

  it("shows a low grade only when graded, with a page, and not quieted", () => {
    const one = lowOne();
    expect(unheard([one], [])).toEqual([]);
    expect(unheard([one], [], true)).toEqual([{ meter: one, warned: false, grade: 2 }]);
    expect(unheard([lowOne({ file: null })], [], true)).toEqual([]);
    expect(unheard([meter({ score: scored({ grade: 3 }) })], [], true)).toEqual([]);
    expect(unheard([one], [gradeKey(one)], true)).toEqual([]);
  });

  it("tells the warning from the grade of a hook that has both", () => {
    const both = warned({ score: scored({ grade: 1 }), version: "aaaaaaaaaaaa" });
    const [first] = unheard([both], [], true);
    expect(first).toEqual({ meter: both, warned: true, grade: 1 });
    expect(unheard([both], [quietKey(both)], true)).toEqual([
      { meter: both, warned: false, grade: 1 },
    ]);
    expect(unheard([both], [gradeKey(both)], true)).toEqual([
      { meter: both, warned: true, grade: null },
    ]);
  });

  it("quiets the grade key and forgets it when the grade no longer stands", () => {
    const one = lowOne();
    quiet([one], [{ meter: one, warned: false, grade: 2 }]);
    expect(quieted.current().said).toEqual([gradeKey(one)]);
    expect(
      unheard([lowOne({ version: "bbbbbbbbbbbb" })], quieted.current().said, true),
    ).toHaveLength(1);
    quiet([meter({ score: scored({ grade: 4 }) })], []);
    expect(quieted.current().said).toEqual([]);
  });

  it("quiets both keys of a hook that has both", () => {
    const both = warned({ score: scored({ grade: 1 }), version: "aaaaaaaaaaaa" });
    quiet([both], [{ meter: both, warned: true, grade: 1 }]);
    expect(quieted.current().said).toEqual([quietKey(both), gradeKey(both)]);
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

describe("the block of hooks worth a look", () => {
  const title = "One of your hooks is worth a look";
  const low = (more: Partial<Meter> = {}) =>
    meter({
      version: "aaaaaaaaaaaa",
      score: scored({
        grade: 2,
        parts: PARTS.map((one) => (one.kind === "effect" ? { ...one, grade: 2 } : one)),
      }),
      ...more,
    });

  it("shows nothing when no hook has a warning or a low grade", async () => {
    ipc.meters = [meter(), meter({ hook: "ok.sh", score: scored({ grade: 3 }) })];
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

  it("shows a hook with a grade of two or under even without a warning, with its line", async () => {
    ipc.meters = [low()];
    render(<HooksAmiss onDoc={() => {}} />);
    const region = await screen.findByRole("region", { name: title });
    expect(within(region).getByText("guard.sh")).toBeTruthy();
    expect(
      within(region).getByText(/2 of 5 · It ran 12 times and never changed anything\./),
    ).toBeTruthy();
  });

  it("says the warning first and the grade after it", async () => {
    ipc.meters = [warned({ score: scored({ grade: 1 }), version: "aaaaaaaaaaaa" })];
    render(<HooksAmiss onDoc={() => {}} />);
    const region = await screen.findByRole("region", { name: title });
    expect(region.textContent).toMatch(/unchecked in the last 7 days.* 1 of 5/);
  });

  it("does not show a low grade of a hook without a page, nor a grade of three", async () => {
    ipc.meters = [low({ file: null }), low({ hook: "ok.sh", score: scored({ grade: 3 }) })];
    render(<HooksAmiss onDoc={() => {}} />);
    await again();
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("does not show a low grade when measuring is off", async () => {
    ipc.use = false;
    await act(() => lookSkillUse());
    ipc.meters = [low()];
    render(<HooksAmiss onDoc={() => {}} />);
    await waitFor(() => expect(ipc.calls).toContain("agent_hook_meters"));
    await again();
    expect(screen.queryByRole("region")).toBeNull();
  });

  it("still shows a warning when measuring is off", async () => {
    ipc.use = false;
    await act(() => lookSkillUse());
    ipc.meters = [warned({ score: scored({ grade: 1 }) })];
    render(<HooksAmiss onDoc={() => {}} />);
    await screen.findByRole("region", { name: title });
    expect(screen.queryByText(/1 of 5/)).toBeNull();
  });

  it("quiets a low grade by its key and brings it back with another version", async () => {
    ipc.meters = [low()];
    render(<HooksAmiss onDoc={() => {}} />);
    await screen.findByRole("region", { name: title });
    fireEvent.click(screen.getByRole("button", { name: "Not now" }));
    expect(screen.queryByRole("region")).toBeNull();
    expect(quieted.current().said).toEqual([gradeKey(low())]);
    await again();
    expect(screen.queryByRole("region")).toBeNull();
    ipc.meters = [low({ version: "bbbbbbbbbbbb" })];
    await again();
    expect(await screen.findByRole("region", { name: title })).toBeTruthy();
  });

  it("keeps the quieted grade while measuring is off", async () => {
    ipc.meters = [low()];
    render(<HooksAmiss onDoc={() => {}} />);
    await screen.findByRole("region", { name: title });
    fireEvent.click(screen.getByRole("button", { name: "Not now" }));
    ipc.use = false;
    await act(() => lookSkillUse());
    await again();
    expect(quieted.current().said).toEqual([gradeKey(low())]);
  });
});
