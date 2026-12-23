import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/documents", () => ({ docAddress: vi.fn() }));
vi.mock("../api/attachments", () => ({ opened: vi.fn(), shownInFolder: vi.fn() }));
vi.mock("../api/tasks", () => ({
  taskOf: vi.fn(),
  taskAddress: (id: string) => `tisty://task?id=${id}`,
}));
vi.mock("../desk", () => ({
  seeing: vi.fn((task: { id: string }) => ({ named: "task", id: task.id })),
}));
vi.mock("../refusal", () => ({ saidPlainly: (e: unknown) => `said ${String(e)}` }));

import { opened, shownInFolder } from "../api/attachments";
import { docAddress } from "../api/documents";
import { taskOf } from "../api/tasks";
import { finderOf } from "../plugins/finding";

const hands = () => ({
  papers: {
    docs: [
      { id: "d1", file: "dev_a-12" },
      { id: "d2", file: "dev_b-3" },
    ],
  },
  openDoc: vi.fn(),
  setChosen: vi.fn(),
  opening: vi.fn(),
  setError: vi.fn(),
  choose: vi.fn(),
});
const finder = (desk = hands()) => ({ desk, find: finderOf(desk as never) });

beforeEach(() => {
  vi.mocked(taskOf).mockReset();
  vi.mocked(docAddress).mockReset().mockResolvedValue("tisty://doc?file=x");
});

describe("finderOf", () => {
  it("reads a tag through links.getCard and opens the tags view", () => {
    const { desk, find } = finder();
    const found = find({ kind: "tag", id: "work" });
    expect(found?.read).toEqual(["links.getCard", "#work"]);
    found?.open();
    expect(desk.choose).toHaveBeenCalledWith({ named: "tags", tags: ["work"] });
    expect(found?.address).toBeUndefined();
  });

  it("finds a doc by its file and reads it by that file", () => {
    const { desk, find } = finder();
    const found = find({ kind: "doc", id: "dev_b-3" });
    expect(found?.read).toEqual(["docs.get", "dev_b-3"]);
    found?.open();
    expect(desk.openDoc).toHaveBeenCalledWith("dev_b-3");
  });

  it("does not take a doc's inner id for its name", () => {
    expect(finder().find({ kind: "doc", id: "d2" })).toBeUndefined();
  });

  it("finds nothing for a doc it does not know", () => {
    expect(finder().find({ kind: "doc", id: "nope" })).toBeUndefined();
  });

  it("gives a doc the address of its file", async () => {
    const found = finder().find({ kind: "doc", id: "dev_a-12" });
    await expect(found?.address?.()).resolves.toBe("tisty://doc?file=x");
    expect(docAddress).toHaveBeenCalledWith("dev_a-12");
  });

  it("reads a task through tasks.get and gives its address", async () => {
    const found = finder().find({ kind: "task", id: "t1" });
    expect(found?.read).toEqual(["tasks.get", "t1"]);
    await expect(found?.address?.()).resolves.toBe("tisty://task?id=t1");
  });

  it("opens a task by choosing and opening what it read", async () => {
    const task = { id: "t1" };
    vi.mocked(taskOf).mockResolvedValue(task as never);
    const { desk, find } = finder();
    find({ kind: "task", id: "t1" })?.open();
    await vi.waitFor(() => expect(desk.opening).toHaveBeenCalledWith(task));
    expect(taskOf).toHaveBeenCalledWith("t1");
    expect(desk.setChosen).toHaveBeenCalledWith({ named: "task", id: "t1" });
    expect(desk.setError).not.toHaveBeenCalled();
  });

  it("says plainly when the task cannot be read", async () => {
    vi.mocked(taskOf).mockRejectedValue("gone");
    const { desk, find } = finder();
    find({ kind: "task", id: "t1" })?.open();
    await vi.waitFor(() => expect(desk.setError).toHaveBeenCalledWith("said gone"));
    expect(desk.opening).not.toHaveBeenCalled();
    expect(desk.setChosen).not.toHaveBeenCalled();
  });

  it("reads a file through links.getFile and opens it in its own app", async () => {
    vi.mocked(opened).mockResolvedValue();
    const found = finder().find({ kind: "file", id: "kept/a.png" });
    expect(found?.read).toEqual(["links.getFile", "kept/a.png"]);
    expect(found?.address).toBeUndefined();
    found?.open();
    await vi.waitFor(() => expect(opened).toHaveBeenCalledWith("kept/a.png"));
    expect(shownInFolder).not.toHaveBeenCalled();
  });

  it("shows a file in its folder when asked, and says plainly when it cannot", async () => {
    vi.mocked(shownInFolder).mockRejectedValue("gone");
    const { desk, find } = finder();
    find({ kind: "file", id: "kept/a.png", inFolder: true })?.open();
    await vi.waitFor(() => expect(desk.setError).toHaveBeenCalledWith("said gone"));
    expect(shownInFolder).toHaveBeenCalledWith("kept/a.png");
  });
});
