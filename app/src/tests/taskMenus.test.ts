import { beforeEach, describe, expect, it, vi } from "vitest";

const link = vi.hoisted(() => ({ refuses: false, asked: [] as [string, string][] }));

vi.mock("../copying", () => ({
  asTaskLink: (id: string, title: string) => {
    link.asked.push([id, title]);
    return link.refuses ? Promise.reject({ code: "noClipboard" }) : Promise.resolve();
  },
}));

import { t } from "../locales";
import { copyTaskLink, taskChoices, taskLinkChoice } from "../taskMenus";

const task = { id: "01ABC", title: "Llamar al banco" };
const hands = () => ({ noted: vi.fn(), fail: vi.fn() });
const flush = () => new Promise((ready) => setTimeout(ready, 0));

beforeEach(() => {
  link.refuses = false;
  link.asked = [];
});

describe("copying a task's link from a menu", () => {
  it("copies that task and says the link was copied", async () => {
    const h = hands();

    await copyTaskLink(task, h);

    expect(link.asked).toEqual([["01ABC", "Llamar al banco"]]);
    expect(h.noted).toHaveBeenCalledWith(t("linkCopied"));
    expect(h.fail).not.toHaveBeenCalled();
  });

  it("hands the problem over when the copy fails, without saying it worked", async () => {
    link.refuses = true;
    const h = hands();

    await copyTaskLink(task, h);

    expect(h.fail).toHaveBeenCalledWith({ code: "noClipboard" });
    expect(h.noted).not.toHaveBeenCalled();
  });

  it("offers one Copy link choice that runs the copy when picked", async () => {
    const h = hands();
    const choices = taskChoices(task, h);

    expect(choices).toHaveLength(1);
    expect(choices[0].label).toBe(t("copyLink"));
    choices[0].onPick?.();
    await flush();

    expect(h.noted).toHaveBeenCalledWith(t("linkCopied"));
  });

  it("builds the bare choice around whatever is picked", () => {
    const picked = vi.fn();

    taskLinkChoice(picked).onPick?.();

    expect(picked).toHaveBeenCalled();
  });
});
