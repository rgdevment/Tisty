import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { fill, t } from "../locales";
import { unkept } from "../plugins/captures";
import { tellWent } from "../plugins/went";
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
  went: [] as string[],
  modes: [] as unknown[] | Promise<unknown[]> | "fail",
  // What `plugin_capture` does: answer at once, or wait to be settled by hand.
  capture: "ok" as "ok" | "wait" | { rejects: unknown },
  waiting: [] as Waiting[],
  jot: "ok" as "ok" | { rejects: unknown },
  // The words of the newest idea on the sheet, and null with no idea on any.
  newest: null as string | null | "fail",
}));

const win = vi.hoisted(() => ({
  hidden: 0,
  told: [] as unknown[][],
  focus: null as ((state: { payload: boolean }) => void) | null,
  heard: {} as Record<string, (event: { payload: unknown }) => void>,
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
      case "officials_went":
        return Promise.resolve(ipc.went);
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
      case "jot":
        return ipc.jot === "ok" ? Promise.resolve(null) : Promise.reject(ipc.jot.rejects);
      case "brainstorm_of":
        return ipc.newest === "fail"
          ? Promise.reject(new Error("no"))
          : Promise.resolve({ file: "s", ideas: 1, marked: 0, newest: ipc.newest });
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

const clipboard = vi.hoisted(() => [] as string[]);

vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeText: async (text: string) => void clipboard.push(text),
  writeHtml: async () => undefined,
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
  listen: (name: string, hear: (event: { payload: unknown }) => void) => {
    win.heard[name] = hear;
    return Promise.resolve(() => {});
  },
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
  tellWent([]);
  ipc.went = [];
  ipc.calls = [];
  ipc.locale = "en";
  ipc.modes = [community(), official()];
  ipc.capture = "ok";
  ipc.waiting = [];
  ipc.jot = "ok";
  ipc.newest = null;
  clipboard.length = 0;
  win.hidden = 0;
  win.told = [];
  win.focus = null;
  win.heard = {};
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

    const left = fill("captureUnsaved", "Jot");
    await waitFor(() => expect(names()).toContain(left));
    const back = await screen.findByRole("textbox", { name: "Say it" });
    expect((back as HTMLInputElement).value).toBe("orphan");
    expect(pressed()).toEqual([left]);
    expect(await screen.findByText(t("captureWasHeld"))).toBeTruthy();
    expect(screen.getByRole("button", { name: t("copyIt") })).toBeTruthy();
    expect(screen.queryByRole("button", { name: fill("captureToOwn", t("modeIdea")) })).toBeNull();

    await userEvent.clear(back);

    await waitFor(() => expect(names()).not.toContain(left));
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

describe("the mode of an official plugin that stands for one of Tisty's", () => {
  const idea = {
    id: "idea",
    title: "Idea",
    icon: "pencil",
    hint: "Its idea",
    to: "Ideas",
    most: 9,
  };
  const day = { id: "day", title: "Diary", icon: "leaf", hint: "Its day", to: "today" };
  const ideas = (over: Record<string, unknown> = {}) =>
    community({ plugin: "ideas", name: "Ideas", official: true, captures: [idea], ...over });
  const diary = () =>
    community({ plugin: "diary", name: "Diary", official: true, captures: [day] });
  const door = (named: string, again = false) =>
    act(() => win.heard.door?.({ payload: { door: named, again } }));
  const opened = () => act(() => win.focus?.({ payload: true }));
  const asked = (times: number) =>
    waitFor(() => expect(sent("plugin_captures").length).toBe(times));

  beforeEach(() => {
    ipc.modes = [diary(), ideas(), community()];
  });

  it("is shown once, in the place of Tisty's own", async () => {
    render(<Quick />);
    await jotMode();

    expect(names()).toEqual(["Task", "Idea", "Diary", "Jot"]);
    for (const [name, hint] of [
      ["Idea", "Its idea"],
      ["Diary", "Its day"],
    ]) {
      await userEvent.keyboard("{Tab}");
      expect(pressed()).toEqual([name]);
      expect(screen.getByRole("textbox", { name: hint })).toBeTruthy();
    }
  });

  it("is opened and closed by the shortcut of an idea, with the keys the person chose", async () => {
    render(<Quick />);
    await jotMode();

    door("idea");
    const field = await screen.findByRole("textbox", { name: "Its idea" });
    expect(await screen.findByTitle(t("quickIdeaKeys"))).toBeTruthy();
    expect(sent("shortcut").slice(-1)[0].args).toEqual({ door: "idea" });
    expect(field.getAttribute("maxlength")).toBe("9");
    win.hidden = 0;
    door("idea", true);
    expect(win.hidden).toBe(1);

    await userEvent.type(field, "one{Enter}");
    await waitFor(() => expect(sent("plugin_capture").length).toBe(1));
    expect(sent("plugin_capture")[0].args).toMatchObject({ plugin: "ideas", mode: "idea" });
    expect(sent("jot")).toEqual([]);
  });

  it("gives the place and the shortcut back once the plugin is off", async () => {
    render(<Quick />);
    await jotMode();
    await userEvent.click(screen.getByRole("button", { name: "Idea" }));

    ipc.modes = [];
    opened();
    await asked(2);

    expect(await screen.findByRole("textbox", { name: t("jotIdea") })).toBeTruthy();
    expect(names()).toEqual(["Task", "Idea", "Diary"]);
    door("task");
    door("idea");
    await userEvent.type(await screen.findByRole("textbox", { name: t("jotIdea") }), "mine{Enter}");
    await waitFor(() => expect(sent("jot").length).toBe(1));
    expect(sent("plugin_capture")).toEqual([]);
  });

  const unsent = async (kind: "idea" | "diary", words = "left") => {
    ipc.capture = { rejects: { code: "captureFailed" } };
    ipc.modes = [ideas(), diary()];
    render(<Quick />);
    await asked(1);
    await userEvent.click(
      await screen.findByRole("button", { name: kind === "idea" ? "Idea" : "Diary" }),
    );
    const hint = kind === "idea" ? "Its idea" : "Its day";
    await userEvent.type(await screen.findByRole("textbox", { name: hint }), `${words}{Enter}`);
    await screen.findByText(t("captureFailed"));
    ipc.modes = [];
    opened();
    await asked(2);
    return waitFor(() => {
      const back = screen.getByRole("textbox", { name: hint }) as HTMLInputElement;
      expect(back.value).toBe(words);
      expect(screen.getByText(t("captureWasHeld"))).toBeTruthy();
      return back;
    });
  };
  const toOwn = (named: "modeIdea" | "modeDiary") =>
    screen.getByRole("button", { name: fill("captureToOwn", t(named)) });

  it("says which words it left unsaved when it is off, apart from Tisty's own mode", async () => {
    await unsent("idea");
    expect(names()).toEqual(["Task", "Idea", "Diary", fill("captureUnsaved", "Idea")]);

    await userEvent.click(screen.getByRole("button", { name: "Idea" }));
    expect(screen.getByRole("textbox", { name: t("jotIdea") })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: fill("captureLeft", "Idea") }));
    const back = await screen.findByRole("textbox", { name: "Its idea" });
    expect((back as HTMLInputElement).value).toBe("left");
  });

  it.each([
    ["idea", "modeIdea", "jot", { idea: "left" }],
    ["diary", "modeDiary", "diary_write", { text: "left" }],
  ] as const)("hands to Tisty's own %s the words it left", async (kind, named, cmd, args) => {
    await unsent(kind);
    const tried = sent("plugin_capture").length;

    await userEvent.click(toOwn(named));

    await waitFor(() => expect(sent(cmd)).toHaveLength(1));
    expect(sent(cmd)[0].args).toMatchObject(args);
    expect(sent("plugin_capture")).toHaveLength(tried);
    await waitFor(() => expect(heldNow()).toEqual({}));
    expect(await screen.findByText("left")).toBeTruthy();
  });

  it("hands them to Tisty's own with Enter too, as they were mended", async () => {
    const back = await unsent("idea");
    await userEvent.type(back, " it{Enter}");

    await waitFor(() => expect(sent("jot")).toHaveLength(1));
    expect(sent("jot")[0].args).toMatchObject({ idea: "left it" });
    await waitFor(() => expect(heldNow()).toEqual({}));
  });

  it("keeps the words when Tisty's own cannot take them either", async () => {
    await unsent("idea");
    ipc.jot = { rejects: { code: "docLocked" } };

    await userEvent.click(toOwn("modeIdea"));

    await waitFor(() => expect(sent("jot")).toHaveLength(1));
    const back = await screen.findByRole("textbox", { name: "Its idea" });
    expect((back as HTMLInputElement).value).toBe("left");
    expect(Object.values(heldNow())).toHaveLength(1);
    expect(toOwn("modeIdea")).toBeTruthy();
  });

  it("says why when only blanks are left to hand over", async () => {
    fireEvent.change(await unsent("idea"), { target: { value: "   " } });

    await userEvent.click(toOwn("modeIdea"));

    expect(await screen.findByText(t("untitled"))).toBeTruthy();
    expect(sent("jot")).toEqual([]);
  });

  it("copies the words, and leaves them where they are", async () => {
    await unsent("idea");

    await userEvent.click(screen.getByRole("button", { name: t("copyIt") }));

    expect(await screen.findByRole("button", { name: t("asideCopied") })).toBeTruthy();
    expect(clipboard).toEqual(["left"]);
    expect(Object.values(heldNow())).toHaveLength(1);
  });

  it("does not lose what is being typed when the plugin comes in meanwhile", async () => {
    ipc.modes = [];
    render(<Quick />);
    await screen.findByRole("textbox");
    await asked(1);
    let come: (modes: unknown[]) => void = () => undefined;
    ipc.modes = new Promise<unknown[]>((done) => {
      come = done;
    });
    opened();
    door("idea");
    await userEvent.type(await screen.findByRole("textbox", { name: t("jotIdea") }), "half");
    await asked(2);

    await act(async () => come([ideas()]));

    const field = await screen.findByRole("textbox", { name: "Its idea" });
    expect((field as HTMLInputElement).value).toBe("half");
    expect(names()).toEqual(["Task", "Idea", "Diary"]);
  });

  it("is not taken by a plugin that is not Tisty's, whatever its name", async () => {
    ipc.modes = [ideas({ official: false })];
    render(<Quick />);
    await waitFor(() => expect(names()).toEqual(["Task", "Idea", "Diary", "Idea"]));

    door("idea");

    expect(await screen.findByRole("textbox", { name: t("jotIdea") })).toBeTruthy();
  });

  const heldAs = (text: string, over: Record<string, unknown> = {}) => {
    const mode = {
      ...idea,
      key: "plugin:ideas/idea" as const,
      plugin: "ideas",
      name: "Ideas",
      official: true,
      ...over,
    };
    unkept.put({ [mode.key]: { text, mode } });
  };
  const looked = async () => {
    render(<Quick />);
    await waitFor(() => expect(sent("brainstorm_of").length).toBe(1));
    await act(async () => {});
  };

  it("does not offer again an idea that is already the newest on the sheet", async () => {
    ipc.newest = "milk  \nand eggs";
    heldAs("  milk \nand eggs\n");

    await looked();

    expect(heldNow()).toEqual({});
    expect(screen.queryByText(fill("captureLeft", "Idea"))).toBeNull();
  });

  it.each([
    ["is not the newest", "bread"],
    ["was worded otherwise", "milk and more"],
    ["never reached the sheet", null],
  ])("goes on offering an idea that %s", async (_, newest) => {
    ipc.newest = newest;
    heldAs("milk");

    await looked();

    expect(heldNow()["plugin:ideas/idea"].text).toBe("milk");
  });

  it("keeps the words when the sheet cannot be read", async () => {
    ipc.newest = "fail";
    heldAs("milk");

    await looked();

    expect(heldNow()["plugin:ideas/idea"].text).toBe("milk");
  });

  it("leaves what another plugin holds, though the sheet says the same", async () => {
    ipc.newest = "milk";
    heldAs("milk", { key: "plugin:notebook/idea", plugin: "notebook", official: false });

    render(<Quick />);
    await screen.findByRole("textbox");
    await act(async () => {});

    expect(sent("brainstorm_of")).toEqual([]);
    expect(heldNow()["plugin:notebook/idea"].text).toBe("milk");
  });
});

describe("a mode whose official the person turned off or removed", () => {
  const idea = { id: "idea", title: "Idea", icon: "pencil", hint: "An idea", to: "the ideas" };
  const ideas = { plugin: "ideas", name: "Ideas", official: true, captures: [idea], locales: {} };
  const door = (named: string, again = false) =>
    act(() => win.heard.door?.({ payload: { door: named, again } }));

  it("goes with it, one or both, and is there again when it is back on", async () => {
    ipc.modes = [];
    ipc.went = ["ideas"];
    render(<Quick />);
    await waitFor(() => expect(names()).toEqual(["Task", "Diary"]));

    ipc.went = ["ideas", "diary"];
    act(() => win.focus?.({ payload: true }));
    await waitFor(() => expect(names()).toEqual(["Task"]));

    ipc.went = [];
    ipc.modes = [ideas];
    act(() => win.focus?.({ payload: true }));
    await waitFor(() => expect(names()).toEqual(["Task", "Idea", "Diary"]));
  });

  it("lands on a task when its own keys are pressed, and those keys put it away again", async () => {
    ipc.modes = [];
    ipc.went = ["ideas"];
    render(<Quick />);
    await waitFor(() => expect(names()).toEqual(["Task", "Diary"]));

    door("idea");
    expect(pressed()).toEqual(["Task"]);
    door("idea", true);
    expect(win.hidden).toBe(1);
  });

  it("keeps the words it had not written, to be taken from the capture", async () => {
    ipc.modes = [];
    ipc.went = ["ideas"];
    const mode = {
      ...idea,
      key: "plugin:ideas/idea",
      plugin: "ideas",
      name: "Ideas",
      official: true,
    };
    unkept.put({ [mode.key]: { text: "once upon a time", mode } } as never);
    render(<Quick />);
    const left = fill("captureUnsaved", "Idea");
    await waitFor(() => expect(names()).toEqual(["Task", "Diary", left]));

    await userEvent.click(screen.getByRole("button", { name: left }));
    await userEvent.click(screen.getByRole("button", { name: t("copyIt") }));
    expect(clipboard).toEqual(["once upon a time"]);
    await userEvent.click(
      screen.getByRole("button", { name: fill("captureToOwn", t("modeIdea")) }),
    );
    await waitFor(() => expect(sent("jot")).toHaveLength(1));
    await waitFor(() => expect(heldNow()).toEqual({}));
  });
});
