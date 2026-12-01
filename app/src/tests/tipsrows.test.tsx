import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Settings } from "../core";
import { adopt, t } from "../locales";
import type { Which } from "../ui/Card";
import Notices from "../ui/Notices";
import { IDLE } from "../ui/working";

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: Record<string, unknown> = {}) => {
    ipc.calls.push({ cmd, args });
    if (cmd === "shortcuts_offered") return Promise.resolve(["Ctrl+Alt+T"]);
    if (cmd === "urgent_offered") return Promise.resolve(true);
    return Promise.resolve(null);
  },
}));

const kept = (over: Partial<Settings> = {}): Settings => ({
  quiet: [],
  holds: "everywhere",
  shares: true,
  onlySharedAbove: 50,
  historyDays: 30,
  ...over,
});

const working = (...cards: Which[]) => new Map(cards.map((one) => [one, Date.now()]));

const rowOf = (id: string) => document.querySelector(`[data-setting=${id}]`) as HTMLElement;

type Run = (card: Which, work: Promise<unknown>, done: () => void) => void;

function notices(settings: Settings | null, over: { busy?: Map<Which, number>; run?: Run } = {}) {
  const remember = vi.fn();
  const tell = vi.fn();
  const run: Run = over.run ?? vi.fn();
  render(
    <Notices
      kept={settings}
      amend={() => {}}
      keys="Ctrl+Alt+T"
      setKeys={() => {}}
      busy={over.busy ?? IDLE}
      run={run as never}
      tell={tell}
      remember={remember}
    />,
  );
  return { remember, tell, run };
}

beforeEach(() => {
  adopt("en");
  ipc.calls.length = 0;
});

describe("the row that turns tips on and off", () => {
  it("is on while tips are not quiet, with its reason", () => {
    notices(kept());

    const row = within(rowOf("tips"));
    expect(row.getByText(t("tipsSettingWhy"))).toBeTruthy();
    expect(row.getByRole("switch").getAttribute("aria-checked")).toBe("true");
  });

  it("is off while tips are quiet", () => {
    notices(kept({ quiet: ["tips"] }));

    expect(within(rowOf("tips")).getByRole("switch").getAttribute("aria-checked")).toBe("false");
  });

  it("adds tips to what is quiet when pressed on", async () => {
    const { remember } = notices(kept({ quiet: ["chime"] }));

    await userEvent.click(within(rowOf("tips")).getByRole("switch"));

    expect(remember).toHaveBeenCalledWith(
      expect.objectContaining({ quiet: ["chime", "tips"] }),
      "tips",
    );
  });

  it("takes tips out of what is quiet when pressed off, and keeps the rest", async () => {
    const { remember } = notices(kept({ quiet: ["chime", "tips", "screen"] }));

    await userEvent.click(within(rowOf("tips")).getByRole("switch"));

    expect(remember).toHaveBeenCalledWith(
      expect.objectContaining({ quiet: ["chime", "screen"], historyDays: 30 }),
      "tips",
    );
  });

  it("waits while it saves", () => {
    notices(kept(), { busy: working("tips") });

    expect((within(rowOf("tips")).getByRole("switch") as HTMLButtonElement).disabled).toBe(true);
  });

  it("stays free while another card saves", () => {
    notices(kept(), { busy: working("chime") });

    expect((within(rowOf("tips")).getByRole("switch") as HTMLButtonElement).disabled).toBe(false);
  });

  it("is not there before the settings are known, and the reset still is", () => {
    notices(null);

    expect(rowOf("tips")).toBeNull();
    expect(rowOf("tipsAgain")).not.toBeNull();
  });
});

describe("the row that shows the tips again", () => {
  it("says what it does and offers its button", () => {
    notices(kept());

    const row = within(rowOf("tipsAgain"));
    expect(row.getByText(t("tipsAgainWhy"))).toBeTruthy();
    expect(row.getByRole("button", { name: t("tipsAgainGo") })).toBeTruthy();
  });

  it("asks the core to forget what was seen, and then says so", async () => {
    const run: Run = (_card, work, finished) => {
      void work.then(finished);
    };
    const { tell } = notices(kept(), { run });

    await userEvent.click(screen.getByRole("button", { name: t("tipsAgainGo") }));

    await vi.waitFor(() =>
      expect(tell).toHaveBeenCalledWith({ card: "tipsAgain", text: t("tipsAgainDone") }),
    );
    expect(ipc.calls.filter((one) => one.cmd === "tips_again")).toHaveLength(1);
  });

  it("names its card when it runs", async () => {
    const run = vi.fn();
    notices(kept(), { run });

    await userEvent.click(screen.getByRole("button", { name: t("tipsAgainGo") }));

    expect(run).toHaveBeenCalledTimes(1);
    expect(run.mock.calls[0][0]).toBe("tipsAgain");
  });

  it("waits while it runs", () => {
    notices(kept(), { busy: working("tipsAgain") });

    expect(
      (screen.getByRole("button", { name: t("tipsAgainGo") }) as HTMLButtonElement).disabled,
    ).toBe(true);
  });

  it("speaks Spanish when that is adopted", () => {
    adopt("es");
    notices(kept());

    expect(screen.getByRole("button", { name: "Mostrarlos otra vez" })).toBeTruthy();
    expect(screen.getByText("Consejos ya vistos")).toBeTruthy();
  });
});
