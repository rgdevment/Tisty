import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { use } from "../bridge";
import { simulate } from "../simulated";
import { perCount, t } from "../words";

describe("without a connection", () => {
  it("tells it on Today and still completes", async () => {
    const sim = simulate({ offline: true, pace: 0 });
    use(sim.bridge);
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText(t("mobileOfflineNote"))).toBeTruthy();
    const title = "Mandar el informe semanal";
    await user.click(await screen.findByRole("button", { name: t("mobileCheckDone", title) }));

    expect(await screen.findByRole("button", { name: t("mobileCheckOpen", title) })).toBeTruthy();
    expect(sim.tasks.get("t4")?.status).toBe("done");
    expect(sim.waiting()).toBe(1);
  });

  it("counts what is queued in Settings and cannot sync now", async () => {
    use(simulate({ offline: true, pace: 0 }).bridge);
    const user = userEvent.setup();
    render(<App />);

    await screen.findByText(t("mobileOfflineNote"));
    await user.click(
      await screen.findByRole("button", {
        name: t("mobileCheckDone", "Mandar el informe semanal"),
      }),
    );
    await user.click(screen.getByRole("button", { name: t("keeping") }));

    expect(await screen.findByText(perCount("mobileQueued", 1))).toBeTruthy();
    const sync = screen.getByRole("button", { name: t("syncNow") }) as HTMLButtonElement;
    expect(sync.disabled).toBe(true);
  });
});
