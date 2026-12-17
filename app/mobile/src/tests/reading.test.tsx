import { configure, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../App";
import { use } from "../bridge";
import { simulate } from "../simulated";
import { t } from "../words";

// The reading screen is a lazy chunk: its first load can take longer than the default wait.
configure({ asyncUtilTimeout: 10_000 });

const read = async (options: Parameters<typeof simulate>[0]) => {
  use(simulate(options).bridge);
  const user = userEvent.setup();
  const view = render(<App />);
  await user.click(await screen.findByRole("button", { name: t("docs") }));
  await user.click(await screen.findByText("Reforma del baño"));
  return { user, view };
};

describe("Reading", () => {
  it("draws the pieces of the document in its frame", async () => {
    const { view } = await read({ pace: 0 });

    const frame = (await waitFor(() => {
      const one = view.container.querySelector("iframe");
      if (!one) throw new Error("no frame");
      return one;
    })) as HTMLIFrameElement;
    await waitFor(() =>
      expect(frame.contentDocument?.body.textContent).toContain("Dos cotizaciones"),
    );
    expect(frame.contentDocument?.querySelector("table")).not.toBeNull();
    expect(screen.getByText(t("mobileReadOnly"))).toBeTruthy();
  });

  it("downloads an attachment that is not saved, through the progress bar", async () => {
    await read({ pace: 20 });
    const user = userEvent.setup();
    const saved = await screen.findByText(t("mobileAttachSaved", "420 kB"));
    expect(saved).toBeTruthy();
    const away = await screen.findByRole("button", { name: /Muro de la ducha/ });
    expect(screen.getByText(t("mobileAttachTap", "2,4 MB"))).toBeTruthy();

    await user.click(away);

    expect(await screen.findByRole("progressbar")).toBeTruthy();
    expect(await screen.findByText(t("mobileAttachSaved", "2,4 MB"))).toBeTruthy();
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  it("says it could not download without a connection", async () => {
    const { user } = await read({ offline: true, pace: 0 });

    await user.click(await screen.findByRole("button", { name: /Muro de la ducha/ }));

    expect(await screen.findByText(t("mobileAttachFailed"))).toBeTruthy();
  });
});
