import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_CHANGED } from "../agentsSync";
import {
  adviceSaid,
  type Counts,
  calendar,
  countsSaid,
  dayKey,
  factsSaid,
  gradeKey,
  lasted,
  lookMeters,
  lookSkillUse,
  lowGrade,
  type Meter,
  partSaid,
  quiet,
  quieted,
  quietKey,
  type Score,
  type ScorePart,
  type Signal,
  seconds,
  slowSaid,
  type Tool,
  unheard,
  waitSaid,
  warningSaid,
  weakestSaid,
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

const tool = (name: string | null, ran: number, totalMs: number, acted = 0): Tool => ({
  name,
  calls: ran,
  timed: ran,
  typicalMs: 100,
  slowMs: 200,
  slowShare: 0.1,
  timeoutS: 20,
  unchecked: 0,
  ran,
  totalMs,
  acted,
});

const day = (back: number, more: Record<string, number> = {}, from = new Date()) => ({
  day: dayKey(new Date(from.getFullYear(), from.getMonth(), from.getDate() - back)),
  calls: 2,
  unchecked: 0,
  acted: 0,
  ...more,
});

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

  it("says what each reason means", () => {
    const m = meter();
    const part = (more: Partial<ScorePart>): ScorePart => ({
      kind: "effect",
      grade: 3,
      why: "never",
      advice: null,
      ...more,
    });
    expect(partSaid(part({ kind: "reliable", why: "all" }), m)).toBe("Every call was checked.");
    expect(partSaid(part({ kind: "fits", why: "all" }), m)).toBe("It runs as it declares.");
    expect(partSaid(part({ kind: "reliable", why: "some", count: 2, of: 12 }), m)).toBe(
      "2 of 12 calls went through unchecked.",
    );
    expect(partSaid(part({ why: "never", count: 1 }), m)).toBe(
      "It ran 1 time and never changed anything.",
    );
    expect(partSaid(part({ why: "early" }), m)).toContain("too soon to tell");
    expect(partSaid(part({ why: "few" }), m)).toBeNull();
  });

  it("says the speed with its deadline only in full", () => {
    const fast = { kind: "fast", grade: 4, why: "said", advice: null } as const;
    const m = meter();
    expect(partSaid(fast, m)).toBe("It usually takes 0.3 s; one call in ten takes over 1.2 s.");
    expect(partSaid(fast, m, undefined, true)).toContain("Its deadline is 20 s.");
    expect(partSaid(fast, meter({ typicalMs: null }))).toBeNull();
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
    expect(partSaid(on, meter())).toBe("It stopped 3 calls, all on Bash.");
  });

  it("says what it did without a tool name, by the event", () => {
    const open = { kind: "effect", grade: 4, why: "on", advice: null, count: 3 } as const;
    expect(partSaid(open, meter())).toBe("It stopped 3 calls.");
    expect(partSaid(open, meter(), "stop")).toBe("It handed the turn back 3 times.");
    expect(partSaid({ ...open, count: 1 }, meter())).toBe("It stopped 1 call.");
    expect(partSaid({ ...open, count: 1 }, meter(), "stop")).toBe(
      "It handed the turn back 1 time.",
    );
  });

  it("tags the slowest call with what the hook did to it", () => {
    const now = new Date();
    const slow = { at: now.toISOString(), tool: "Bash", tookMs: 1200, acted: false };
    const plain = slowSaid(slow, undefined, now);
    expect(plain.startsWith("1.2 s · Bash")).toBe(true);
    expect(plain).not.toContain("stopped it");
    expect(plain).not.toContain("handed the turn back");
    expect(slowSaid({ ...slow, acted: true }, "before-tool", now)).toBe(`${plain} · stopped it`);
    expect(slowSaid({ ...slow, acted: true }, "stop", now)).toBe(`${plain} · handed the turn back`);
  });

  it("gives advice only when the component has some", () => {
    expect(adviceSaid(PARTS[0])).toBeNull();
    expect(adviceSaid(PARTS[1])).toContain("take it out of the agents");
    const narrow: ScorePart = { ...PARTS[3], advice: "narrow", to: "shell" };
    expect(adviceSaid(narrow)).toContain("Set its tools to");
    expect(adviceSaid({ ...narrow, to: undefined })).toBeNull();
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

  it("says the figures: calls, stops, the time added and since when", () => {
    const said = factsSaid(meter({ acted: 2 }));
    expect(said).toHaveLength(4);
    expect(said[0]).toBe("12 calls");
    expect(said[1]).toBe("2 stopped");
    expect(said[2]).toBe("4 s added to your agents");
    expect(said[3]).toMatch(/^since /);
    expect(factsSaid(meter({ acted: 2 }), "stop")[1]).toBe("2 turns handed back");
    expect(factsSaid(meter({ acted: 2, totalMs: 0 }))).toHaveLength(3);
    expect(factsSaid(meter())).not.toContain("0 stopped");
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

describe("the meter on a hook's card", () => {
  const facts = (value: Meter | undefined, more: Partial<Parameters<typeof MeterFact>[0]> = {}) =>
    render(
      <dl>
        <MeterFact meter={value} {...more} />
      </dl>,
    );
  const open = () => fireEvent.click(screen.getByRole("button", { name: "Details" }));
  const dots = (box: HTMLElement) => box.querySelectorAll("[data-on]").length;

  it("says there is no rating yet when there are no calls", () => {
    facts(undefined);
    expect(screen.getByText("Rating")).toBeTruthy();
    expect(screen.getByText("No rating yet")).toBeTruthy();
  });

  it("says nothing when it is not measured and has no calls", () => {
    const { container } = facts(undefined, { measured: false });
    expect(container.textContent).toBe("");
  });

  describe("without a grade", () => {
    const wait = (hours: number) =>
      scored({ grade: null, wait: { hours, ofHours: 8, calls: 30, ofCalls: 20 } });

    it("says the hours of use it waits for", () => {
      const { container } = facts(meter({ ran: 30, score: wait(3) }));
      expect(screen.getByText("No rating yet · 3 of 8 hours of use")).toBeTruthy();
      expect(dots(container)).toBe(0);
    });

    it("says only that there is no rating once the hours are met", () => {
      facts(meter({ ran: 30, score: wait(8) }));
      expect(screen.getByText("No rating yet")).toBeTruthy();
      expect(screen.queryByText(/hours of use/)).toBeNull();
    });

    it("says it is hardly used under twenty calls", () => {
      facts(meter({ ran: 5, score: wait(3) }));
      expect(screen.getByText("Hardly used: 5 calls in 30 days")).toBeTruthy();
      expect(screen.queryByText(/hours of use/)).toBeNull();
    });
  });

  describe("with a grade", () => {
    it("shows five dots, the grade and the line of its weakest component", () => {
      const { container } = facts(meter({ score: scored({ grade: 3 }) }));
      expect(container.querySelectorAll("[data-on]")).toHaveLength(3);
      expect(screen.getByText("3 of 5")).toBeTruthy();
      expect(screen.getByText(NEVER)).toBeTruthy();
      expect(screen.getByText(/^12 calls · /)).toBeTruthy();
    });

    it("lights as many dots as the grade", () => {
      for (const grade of [1, 2, 4, 5]) {
        const { container } = facts(meter({ score: scored({ grade }) }));
        expect(dots(container)).toBe(grade);
        expect(screen.getByText(`${grade} of 5`)).toBeTruthy();
        cleanup();
      }
    });

    it("says the grade it had before when it changed", () => {
      facts(meter({ score: scored({ grade: 4, before: 2 }) }));
      expect(screen.getByText("· before: 2")).toBeTruthy();
    });

    it("shows a secret signal as its line when it capped the grade", () => {
      const score = scored({
        grade: 2,
        cap: "secret",
        signals: [signal("secret", "critical")],
      });
      facts(meter({ score }));
      expect(screen.getAllByText(/holds a credential/)).toHaveLength(1);
      expect(screen.getByText("Its script reads like it holds a credential.")).toBeTruthy();
      expect(screen.queryByText(new RegExp(NEVER))).toBeNull();
    });

    it("notes a secret that did not cap the grade", () => {
      const score = scored({ grade: 3, signals: [signal("secret", "critical")] });
      facts(meter({ score }));
      expect(screen.getByRole("note").textContent).toBe(
        "Its script reads like it holds a credential.",
      );
    });

    it("says turns handed back for a stop event and stopped for the rest", () => {
      facts(meter({ acted: 2, score: scored() }), { event: "stop" });
      expect(screen.getByText(/2 turns handed back/)).toBeTruthy();
      expect(screen.queryByText(/2 stopped/)).toBeNull();
      cleanup();
      facts(meter({ acted: 2, score: scored() }), { event: "before-tool" });
      expect(screen.getByText(/2 stopped/)).toBeTruthy();
      expect(screen.queryByText(/turns handed back/)).toBeNull();
    });
  });

  describe("folded and open", () => {
    it("opens and folds under Details with the components, their grades and advice", () => {
      facts(meter({ score: scored() }));
      const button = screen.getByRole("button", { name: "Details" });
      expect(button.getAttribute("aria-expanded")).toBe("false");
      expect(screen.queryByText("Reliability")).toBeNull();
      fireEvent.click(button);
      expect(
        screen.getByRole("button", { name: "Hide details" }).getAttribute("aria-expanded"),
      ).toBe("true");
      for (const name of ["Reliability", "Effect", "Speed", "What it declares"])
        expect(screen.getByText(name)).toBeTruthy();
      expect(screen.getByText("Every call was checked.")).toBeTruthy();
      expect(screen.getByText(/It usually takes 0.3 s.*Its deadline is 20 s\./)).toBeTruthy();
      expect(screen.getAllByText(NEVER, { exact: false }).length).toBeGreaterThan(1);
      fireEvent.click(screen.getByRole("button", { name: "Hide details" }));
      expect(screen.queryByText("Reliability")).toBeNull();
      expect(screen.getByRole("button", { name: "Details" }).getAttribute("aria-expanded")).toBe(
        "false",
      );
    });

    it("gives advice only on the component that has some", () => {
      facts(meter({ score: scored() }));
      open();
      const advice = screen.getAllByText(/^→/);
      expect(advice).toHaveLength(1);
      expect(advice[0].textContent).toContain("take it out of the agents");
    });

    it("says what the script signals, or that nothing stands out and that this is no guarantee", () => {
      facts(meter({ score: scored({ signals: [] }) }));
      open();
      expect(screen.getByText("Script signals")).toBeTruthy();
      expect(
        screen.getByText("Nothing stands out in its script. That is not a guarantee."),
      ).toBeTruthy();
      cleanup();
      facts(meter({ score: scored({ signals: [signal("network"), signal("fetched")] }) }));
      open();
      expect(screen.getByText("Its script talks to the network.")).toBeTruthy();
      expect(screen.getByText("Its script downloads something and runs it.")).toBeTruthy();
      expect(screen.queryByText(/not a guarantee/)).toBeNull();
    });

    it("says nothing of signals when the script was not read", () => {
      facts(meter({ score: scored({ signals: null }) }));
      open();
      expect(screen.queryByText("Script signals")).toBeNull();
      expect(screen.queryByText(/not a guarantee/)).toBeNull();
    });

    it("lists where its time goes with the rest, and the slowest calls", () => {
      facts(
        meter({
          tools: [tool("Bash", 20, 12_000, 3), tool("Write", 5, 2000), tool(null, 2, 1000)],
          toolsRest: { tools: 2, calls: 10, totalMs: 5000 },
          slowest: [
            { at: "2026-12-08T10:00:00Z", tool: "Bash", tookMs: 4200, acted: false },
            { at: "2026-12-07T10:00:00Z", tool: null, tookMs: 3100, acted: true },
          ],
        }),
      );
      open();
      expect(screen.getByText("Where its time goes")).toBeTruthy();
      expect(screen.getByText("Bash · 20 calls · 12 s · 3 stopped")).toBeTruthy();
      expect(screen.getByText("Write · 5 calls · 2 s")).toBeTruthy();
      expect(screen.getByText("No tool · 2 calls · 1 s")).toBeTruthy();
      expect(screen.getByText("and 2 more tools (10 calls, 5 s)")).toBeTruthy();
      expect(screen.getByText("The slowest calls")).toBeTruthy();
      expect(screen.getByText(/^4\.2 s · Bash · /)).toBeTruthy();
      expect(screen.getByText(/^3\.1 s · No tool · /)).toBeTruthy();
    });

    it("says handed back on a tool's line for a stop event", () => {
      facts(meter({ tools: [tool("Bash", 20, 12_000, 3)] }), { event: "stop" });
      open();
      expect(screen.getByText("Bash · 20 calls · 12 s · 3 turns handed back")).toBeTruthy();
    });

    it("has no list of tools or slow calls when there are none", () => {
      facts(meter());
      open();
      expect(screen.queryByText("Where its time goes")).toBeNull();
      expect(screen.queryByText("The slowest calls")).toBeNull();
    });

    it("says what went through unchecked only when something did", () => {
      facts(meter({ score: scored() }));
      open();
      expect(screen.queryByText("What went through unchecked")).toBeNull();
      cleanup();
      facts(warned({ counts: { ...NONE, noInterpreter: 3, timedOut: 1 } }));
      open();
      expect(screen.getByText("What went through unchecked")).toBeTruthy();
      expect(screen.getByText("1 cut at its deadline · 3 with no interpreter")).toBeTruthy();
    });

    it("lists by place and by version only with two or more", () => {
      facts(meter({ seats: [{ ...tool(null, 12, 0) }] as never }));
      open();
      expect(screen.queryByText("By place")).toBeNull();
      expect(screen.queryByText("By version")).toBeNull();
      cleanup();
      facts(
        meter({
          seats: [
            { ...meter(), name: null },
            { ...meter({ calls: 2 }), name: "Ubuntu" },
          ] as never,
          versions: [
            { ...meter({ calls: 5 }), name: "aaaaaaaaaaaa" },
            { ...meter({ calls: 3 }), name: "bbbbbbbbbbbb" },
          ] as never,
          version: "bbbbbbbbbbbb",
        }),
        { print: "bbbbbbbbbbbb0123456789" },
      );
      open();
      expect(screen.getByText("By place")).toBeTruthy();
      expect(screen.getByText(/^This computer · 12 calls/)).toBeTruthy();
      expect(screen.getByText(/^Ubuntu · WSL · 2 calls/)).toBeTruthy();
      expect(screen.getByText("By version")).toBeTruthy();
      expect(screen.getByText(/^The one you see · 3 calls/)).toBeTruthy();
      expect(screen.getByText(/^An earlier one \(aaaaaaaaaaaa\) · 5 calls/)).toBeTruthy();
    });

    it("gives each version its grade, latest first, or no rating where it earned none", () => {
      const parts = [
        { ...meter({ calls: 3 }), name: "bbbbbbbbbbbb" },
        { ...meter({ calls: 140 }), name: "aaaaaaaaaaaa" },
        { ...meter({ calls: 2 }), name: "cccccccccccc" },
      ] as never;
      facts(
        meter({
          versions: parts,
          version: "bbbbbbbbbbbb",
          score: scored({
            grade: 4,
            before: 2,
            versions: [
              { version: "bbbbbbbbbbbb", grade: 4 },
              { version: "aaaaaaaaaaaa", grade: 2 },
              { version: "cccccccccccc", grade: null },
            ],
          }),
        }),
        { print: "bbbbbbbbbbbb0123456789" },
      );
      open();
      const rows = screen.getByRole("region", { name: "By version" }).querySelectorAll("p");
      expect([...rows].map((one) => one.textContent)).toEqual([
        "The one you see · 4 of 5 · 3 calls",
        "An earlier one (aaaaaaaaaaaa) · 2 of 5 · 140 calls",
        "An earlier one (cccccccccccc) · no rating · 2 calls",
      ]);
    });

    it("lists the versions without a grade when the hook is not graded", () => {
      facts(
        meter({
          versions: [
            { ...meter({ calls: 3 }), name: "bbbbbbbbbbbb" },
            { ...meter({ calls: 5 }), name: "aaaaaaaaaaaa" },
          ] as never,
          version: "bbbbbbbbbbbb",
        }),
        { print: "bbbbbbbbbbbb0123456789" },
      );
      open();
      expect(screen.getByText("The one you see · 3 calls")).toBeTruthy();
    });
  });

  describe("the month's sparkline", () => {
    const month = (days: Meter["days"], more: Partial<Meter> = {}) => meter({ days, ...more });
    const label = "Calls per day, last 30 days";

    it("hides with fewer than three days with calls", () => {
      facts(month([day(1), day(2), day(3, { calls: 0 })]));
      expect(screen.queryByRole("img", { name: label })).toBeNull();
    });

    it("shows thirty bars with three days with calls", () => {
      facts(month([day(1), day(2), day(3)]));
      const spark = screen.getByRole("img", { name: label });
      expect(spark.tagName.toLowerCase()).toBe("svg");
      expect(spark.querySelectorAll("rect")).toHaveLength(30);
      expect(spark.querySelectorAll("[data-day]")).toHaveLength(30);
    });

    it("marks the days that went unchecked in amber and the days it acted with a dot", () => {
      facts(month([day(1, { unchecked: 1 }), day(2, { acted: 2 }), day(3)]));
      const spark = screen.getByRole("img", { name: label });
      expect(spark.querySelectorAll("rect.text-hue-amber")).toHaveLength(1);
      expect(spark.querySelectorAll("[data-acted]")).toHaveLength(1);
      expect(spark.querySelectorAll("[data-starts]")).toHaveLength(0);
    });

    it("marks where this version starts", () => {
      const since = new Date(Date.now() - 10 * 86_400_000).toISOString();
      facts(month([day(20), day(2), day(1)], { score: scored({ since }) }));
      expect(
        screen.getByRole("img", { name: label }).querySelectorAll("[data-starts]"),
      ).toHaveLength(1);
    });
  });

  describe("with measuring off", () => {
    const rich = () =>
      meter({ acted: 2, days: [day(1), day(2), day(3)], score: scored({ grade: 2 }) });

    it("shows no grade, figures or sparkline, and still says the warning", () => {
      const { container } = facts(
        warned({ score: scored({ grade: 2 }), days: [day(1), day(2), day(3)] }),
        {
          measured: false,
        },
      );
      expect(dots(container)).toBe(0);
      expect(screen.queryByText(/of 5/)).toBeNull();
      expect(screen.queryByText(/12 calls/)).toBeNull();
      expect(screen.queryByRole("img")).toBeNull();
      expect(screen.queryByRole("button", { name: "Details" })).toBeNull();
      expect(screen.getByRole("note").textContent).toContain("3 calls went through unchecked");
    });

    it("shows nothing at all when it has no warning", () => {
      const { container } = facts(rich(), { measured: false });
      expect(container.textContent).toBe("");
    });

    it("still says that its latest call ran an earlier version", () => {
      facts(meter({ version: "aaaaaaaaaaaa", score: scored() }), {
        measured: false,
        print: "bbbbbbbbbbbb0123",
        waits: true,
      });
      expect(screen.getByRole("note").textContent).toMatch(/ran an earlier version/);
      expect(screen.queryByText(/of 5/)).toBeNull();
    });

    it("follows the setting the app keeps", async () => {
      ipc.meters = [rich()];
      ipc.use = false;
      await act(() => lookSkillUse());
      const { container } = render(
        <dl>
          <HookMeterFacts name="guard.sh" />
        </dl>,
      );
      await again();
      await waitFor(() => expect(ipc.calls).toContain("agent_hook_meters"));
      expect(container.textContent).toBe("");
      ipc.use = true;
      await again();
      expect(await screen.findByText("2 of 5")).toBeTruthy();
    });
  });

  it("says the warning in a note, with that Tisty only measures", () => {
    facts(warned({ counts: { ...NONE, noInterpreter: 3 } }));
    expect(screen.getByRole("note").textContent).toContain("3 calls went through unchecked");
    expect(screen.getByText(/Tisty only measures/)).toBeTruthy();
  });

  it("says nothing of the warning or its note for a hook that runs well", () => {
    facts(meter());
    expect(screen.queryByRole("note")).toBeNull();
    expect(screen.queryByText(/Tisty only measures/)).toBeNull();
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
    ipc.meters = [meter({ hook: "other.sh", ran: 99 }), meter({ ran: 7 })];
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
