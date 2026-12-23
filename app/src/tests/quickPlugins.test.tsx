import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fill, t } from "../locales";
import { unkept } from "../plugins/captures";
import Quick from "../Quick";

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));

interface Waiting {
  resolve: () => void;
  reject: (why: unknown) => void;
  stored: string | null;
}

const ipc = vi.hoisted(() => ({
  calls: [] as { cmd: string; args: Record<string, unknown> }[],
  locale: "en",
  modes: [] as unknown[] | "fail",
  // What `plugin_capture` does: answer at once, or wait to be settled by hand.
  capture: "ok" as "ok" | "wait" | { rejects: unknown },
  waiting: [] as Waiting[],
}));

const win = vi.hoisted(() => ({
  hidden: 0,
  told: [] as unknown[][],
  focus: null as ((state: { payload: boolean }) => void) | null,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: Record<string, unknown>) => {
    ipc.calls.push({ cmd, args: args ?? {} });
    switch (cmd) {
      case "snapshot":
        return Promise.resolve({
          tasks: [],
          lists: [],
          tags: [],
          counts: {},
          locale: ipc.locale,
        });
      case "plugin_captures":
        return ipc.modes === "fail" ? Promise.reject(new Error("no")) : Promise.resolve(ipc.modes);
      case "plugin_capture": {
        if (ipc.capture === "ok") return Promise.resolve(null);
        if (typeof ipc.capture === "object") return Promise.reject(ipc.capture.rejects);
        return new Promise<null>((resolve, reject) => {
          ipc.waiting.push({
            resolve: () => resolve(null),
            reject,
            stored: localStorage.getItem("tisty.captures"),
          });
        });
      }
      case "shortcut":
        return Promise.resolve("Ctrl+Shift+Space");
      case "read":
        return Promise.resolve({
          title: String(args?.text ?? ""),
          tags: [],
          spans: [],
          offers: [],
        });
      default:
        return Promise.resolve(null);
    }
  },
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    label: "quick",
    hide: () => {
      win.hidden += 1;
      return Promise.resolve();
    },
    onFocusChanged: (fn: (state: { payload: boolean }) => void) => {
      win.focus = fn;
      return Promise.resolve(() => {});
    },
  }),
}));

vi.mock("@tauri-apps/api/event", () => ({
  emit: (...said: unknown[]) => {
    win.told.push(said);
    return Promise.resolve();
  },
  listen: () => Promise.resolve(() => {}),
}));

const note = { id: "note", title: "Jot", icon: "pencil", hint: "Say it", to: "the notebook" };
const page = { id: "page", title: "Page", icon: "leaf", hint: "A page", to: "the diary" };

const community = (over: Record<string, unknown> = {}) => ({
  plugin: "notebook",
  name: "Notebook",
  official: false,
  captures: [note],
  locales: {},
  ...over,
});
const official = () => ({
  plugin: "diary",
  name: "Diario",
  official: true,
  captures: [page],
  locales: {},
});

beforeEach(() => {
  ipc.calls = [];
  ipc.locale = "en";
  ipc.modes = [community(), official()];
  ipc.capture = "ok";
  ipc.waiting = [];
  win.hidden = 0;
  win.told = [];
  win.focus = null;
  localStorage.clear();
  unkept.put({});
});

const sent = (cmd: string) => ipc.calls.filter((one) => one.cmd === cmd);
const pressed = () =>
  screen
    .getAllByRole("button")
    .filter((one) => one.getAttribute("aria-pressed") === "true")
    .map((one) => one.textContent);
const names = () =>
  screen
    .getAllByRole("button")
    .filter((one) => one.hasAttribute("aria-pressed"))
    .map((one) => one.textContent);
const jotMode = () => screen.findByRole("button", { name: "Jot" });
const heldNow = () => JSON.parse(localStorage.getItem("tisty.captures") ?? "{}");

// Opens the capture on the plugin's mode, with the field ready.
async function inJot() {
  render(<Quick />);
  await screen.findByRole("textbox");
  await userEvent.click(await jotMode());
  return screen.findByRole("textbox", { name: "Say it" });
}

describe("the modes plugins add to the quick capture", () => {
  it("come after Task, Idea and Diary, and Tab goes through them and comes round", async () => {
    render(<Quick />);
    await screen.findByRole("textbox");
    await jotMode();

    expect(names()).toEqual(["Task", "Idea", "Diary", "Jot", "Page"]);
    expect(pressed()).toEqual(["Task"]);
    for (const next of ["Idea", "Diary", "Jot", "Page", "Task"]) {
      await userEvent.keyboard("{Tab}");
      expect(pressed()).toEqual([next]);
    }
    await userEvent.keyboard("{Shift>}{Tab}{/Shift}");
    expect(pressed()).toEqual(["Page"]);
  });

  it("are said in the spoken language, then in English, then in the manifest's words", async () => {
    ipc.locale = "es";
    ipc.modes = [
      community({
        locales: {
          es: { name: "Cuaderno", captures: { note: { title: "Anotar", to: "el cuaderno" } } },
          en: { captures: { note: { title: "Jot in english", hint: "In English" } } },
        },
      }),
    ];

    render(<Quick />);

    const mode = await screen.findByRole("button", { name: "Anotar" });
    await userEvent.click(mode);
    // The hint was not translated to Spanish, so English's comes before the manifest's.
    expect(await screen.findByRole("textbox", { name: "In English" })).toBeTruthy();
    expect(screen.getByText("Cuaderno · el cuaderno")).toBeTruthy();
  });

  it("show a community plugin's name and where the words go, and a Tisty one none", async () => {
    render(<Quick />);
    await userEvent.click(await jotMode());
    expect(screen.getByText("Notebook · the notebook")).toBeTruthy();

    await userEvent.click(screen.getByRole("button", { name: "Page" }));

    expect(screen.queryByText(/Diario/)).toBeNull();
    expect(screen.queryByText(/the diary/)).toBeNull();
    expect(screen.queryByText(/Notebook ·/)).toBeNull();
  });

  it("are the three of today when no plugin adds one", async () => {
    ipc.modes = [];

    render(<Quick />);
    await screen.findByRole("textbox");

    await waitFor(() => expect(sent("plugin_captures").length).toBe(1));
    expect(names()).toEqual(["Task", "Idea", "Diary"]);
  });

  it("are the three of today when the plugins cannot be asked", async () => {
    ipc.modes = "fail";

    render(<Quick />);
    await screen.findByRole("textbox");

    await waitFor(() => expect(sent("plugin_captures").length).toBe(1));
    expect(names()).toEqual(["Task", "Idea", "Diary"]);
  });
});

describe("keeping words in a plugin's mode", () => {
  it("says the plugin is coming when its mode is chosen, and says nothing for Tisty's own", async () => {
    render(<Quick />);
    await screen.findByRole("textbox");
    await jotMode();
    const coming = () => win.told.filter(([word]) => word === "capturing");

    await userEvent.keyboard("{Tab}{Tab}");
    expect(coming()).toEqual([]);
    await userEvent.keyboard("{Tab}");
    expect(coming()).toEqual([["capturing", "notebook"]]);

    await act(async () => win.focus?.({ payload: true }));
    await waitFor(() => expect(coming()).toHaveLength(2));
  });

  it("hands them to that plugin and shows them kept", async () => {
    const field = await inJot();

    await userEvent.type(field, "remember the milk{Enter}");

    await waitFor(() => expect(sent("plugin_capture").length).toBe(1));
    expect(sent("plugin_capture")[0].args).toEqual({
      plugin: "notebook",
      mode: "note",
      text: "remember the milk",
    });
    expect(await screen.findByText("✓")).toBeTruthy();
    expect(screen.getByText(/remember the milk/)).toBeTruthy();
    expect(sent("capture")).toEqual([]);
    expect(sent("jot")).toEqual([]);
  });

  it("holds the words on this computer before the call, and lets them go once it answers", async () => {
    ipc.capture = "wait";
    const field = await inJot();

    await userEvent.type(field, "mine{Enter}");
    await waitFor(() => expect(ipc.waiting.length).toBe(1));

    expect(JSON.parse(ipc.waiting[0].stored ?? "{}")["plugin:notebook/note"].text).toBe("mine");
    expect(heldNow()["plugin:notebook/note"].text).toBe("mine");
    await act(async () => ipc.waiting[0].resolve());

    expect(await screen.findByText("✓")).toBeTruthy();
    expect(heldNow()).toEqual({});
  });

  it("shows them as on their way while the plugin has not answered", async () => {
    ipc.capture = "wait";
    const field = await inJot();

    await userEvent.type(field, "on its way{Enter}");

    expect(await screen.findByText("…")).toBeTruthy();
    expect(screen.getByText("on its way")).toBeTruthy();
    expect(screen.queryByText("✓")).toBeNull();
  });

  it("keeps the words in the field, with a notice, when the plugin could not keep them", async () => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    const field = await inJot();

    await userEvent.type(field, "still mine{Enter}");

    expect(await screen.findByText(t("captureFailed"))).toBeTruthy();
    const back = await screen.findByRole("textbox", { name: "Say it" });
    expect((back as HTMLInputElement).value).toBe("still mine");
    expect(heldNow()["plugin:notebook/note"].text).toBe("still mine");
    expect(screen.queryByText("✓")).toBeNull();
  });

  it("says the words were not kept, once the notice is gone, and Enter sends them again", async () => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    const field = await inJot();
    await userEvent.type(field, "again please{Enter}");
    await screen.findByText(t("captureFailed"));

    // Round the modes and back to this one.
    await userEvent.keyboard("{Tab}{Tab}{Tab}{Tab}{Tab}");
    expect(pressed()).toEqual(["Jot"]);
    expect(screen.getByText(t("captureHeld"))).toBeTruthy();
    ipc.capture = "ok";
    await userEvent.type(screen.getByRole("textbox", { name: "Say it" }), "{Enter}");

    expect(await screen.findByText("✓")).toBeTruthy();
    expect(sent("plugin_capture").map((one) => one.args.text)).toEqual([
      "again please",
      "again please",
    ]);
    expect(heldNow()).toEqual({});
  });

  it("says what the plugin said under its name, and never notes it down as a trouble", async () => {
    ipc.capture = { rejects: { code: "captureSaid", name: "The book is full" } };
    const field = await inJot();

    await userEvent.type(field, "private words{Enter}");

    expect(await screen.findByText(fill("captureSaid", "Notebook: The book is full"))).toBeTruthy();
    expect(sent("note_trouble")).toEqual([]);
  });

  it("notes down a refusal of Tisty's own, as it does for the rest", async () => {
    ipc.capture = { rejects: { code: "captureSlow" } };
    const field = await inJot();

    await userEvent.type(field, "words{Enter}");

    expect(await screen.findByText(t("captureSlow"))).toBeTruthy();
    await waitFor(() => expect(sent("note_trouble").length).toBe(1));
    expect(sent("note_trouble")[0].args).toMatchObject({ code: "captureSlow" });
  });

  it("holds them to the most the mode takes", async () => {
    ipc.modes = [community({ captures: [{ ...note, most: 12 }] })];

    const field = await inJot();

    expect(field.getAttribute("maxlength")).toBe("12");
  });

  it("sends nothing for an empty field", async () => {
    const field = await inJot();

    await userEvent.type(field, "   {Enter}");

    expect(sent("plugin_capture")).toEqual([]);
  });

  it("finds the words back after the window lost the focus and came back, when the plugin failed meanwhile", async () => {
    ipc.capture = "wait";
    const field = await inJot();
    await userEvent.type(field, "do not lose me{Enter}");
    await waitFor(() => expect(ipc.waiting.length).toBe(1));

    act(() => win.focus?.({ payload: false }));
    act(() => win.focus?.({ payload: true }));
    await act(async () => ipc.waiting[0].reject({ code: "captureFailed" }));

    const back = await screen.findByRole("textbox", { name: "Say it" });
    await waitFor(() => expect((back as HTMLInputElement).value).toBe("do not lose me"));
    expect(heldNow()["plugin:notebook/note"].text).toBe("do not lose me");
  });

  it("does not trample what is written in another mode when the plugin answers late", async () => {
    ipc.capture = "wait";
    const field = await inJot();
    await userEvent.type(field, "for the plugin{Enter}");
    await waitFor(() => expect(ipc.waiting.length).toBe(1));

    await userEvent.keyboard("{Shift>}{Tab}{/Shift}{Shift>}{Tab}{/Shift}{Shift>}{Tab}{/Shift}");
    expect(pressed()).toEqual(["Task"]);
    await userEvent.type(screen.getByRole("textbox"), "buy milk");
    await act(async () => ipc.waiting[0].resolve());

    await waitFor(() => expect(heldNow()).toEqual({}));
    expect((screen.getByRole("textbox") as HTMLInputElement).value).toBe("buy milk");
    expect(screen.queryByText("✓")).toBeNull();
    expect(win.hidden).toBe(0);
  });

  it("tells from Task that words were left unkept, and goes back to them", async () => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    const field = await inJot();
    await userEvent.type(field, "left behind{Enter}");
    await screen.findByText(t("captureFailed"));

    await userEvent.keyboard("{Tab}{Tab}");
    expect(pressed()).toEqual(["Task"]);
    const left = await screen.findByRole("button", { name: fill("captureLeft", "Jot") });
    expect(screen.queryByText(t("hintDates"))).toBeNull();
    await userEvent.click(left);

    expect(pressed()).toEqual(["Jot"]);
    expect(
      ((await screen.findByRole("textbox", { name: "Say it" })) as HTMLInputElement).value,
    ).toBe("left behind");
  });

  it("clears the plugin's notice when another mode is chosen with the mouse, as Tab does", async () => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    const field = await inJot();
    await userEvent.type(field, "left behind{Enter}");
    await screen.findByText(t("captureFailed"));

    await userEvent.click(screen.getByRole("button", { name: "Task" }));

    expect(screen.queryByText(t("captureFailed"))).toBeNull();
    expect(await screen.findByRole("button", { name: fill("captureLeft", "Jot") })).toBeTruthy();
  });

  it("keeps a mode whose plugin went away while it holds unkept words, and drops it once they are cleared", async () => {
    ipc.capture = { rejects: { code: "captureOff" } };
    const field = await inJot();
    await userEvent.type(field, "orphan{Enter}");
    await screen.findByText(t("captureOff"));

    ipc.modes = [];
    act(() => win.focus?.({ payload: true }));
    await waitFor(() => expect(sent("plugin_captures").length).toBe(2));

    expect(names()).toContain("Jot");
    const back = await screen.findByRole("textbox", { name: "Say it" });
    expect((back as HTMLInputElement).value).toBe("orphan");
    expect(pressed()).toEqual(["Jot"]);

    await userEvent.clear(back);

    await waitFor(() => expect(names()).not.toContain("Jot"));
    expect(heldNow()).toEqual({});
    expect(pressed()).toEqual(["Task"]);
  });

  it("offers the mode again from the plugin if it comes back while the words are held", async () => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    const field = await inJot();
    await userEvent.type(field, "kept{Enter}");
    await screen.findByText(t("captureFailed"));

    act(() => win.focus?.({ payload: true }));

    await waitFor(() => expect(sent("plugin_captures").length).toBe(2));
    expect(names().filter((one) => one === "Jot")).toHaveLength(1);
    expect(within(document.body).getAllByRole("textbox")).toHaveLength(1);
  });
});
