// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import { App } from "../../src/App";
import type { ProfilePreview, View } from "../../src/api";
import own from "../fixtures/public.json";
import profiled from "../fixtures/setup.json";

type Args = Record<string, unknown>;

let view: View;
let calls: [string, Args][];
let replies: Record<string, (a: Args) => unknown>;

function answer(c: string, a: unknown) {
  calls.push([c, (a ?? {}) as Args]);
  if (c.startsWith("plugin:window")) return false;
  const f = replies[c];
  return f ? f((a ?? {}) as Args) : view;
}

function sent(c: string) {
  function isSame(x: [string, Args]) {
    return x[0] === c;
  }
  return calls.filter(isSame).map(function args(x) {
    return x[1];
  });
}

beforeEach(function start() {
  view = structuredClone<unknown>(own) as View;
  calls = [];
  replies = { take_ask: nothing, read_link: alone, read_connections: connections, read_startup: startup, set_startup: startup };
  mockWindows("main");
  mockIPC(answer, { shouldMockEvents: true });
  HTMLElement.prototype.showPopover = function show(this: HTMLElement) {
    this.removeAttribute("popover");
  };
  HTMLDialogElement.prototype.showModal = function open(this: HTMLDialogElement) {
    this.open = true;
  };
});

afterEach(async function stop() {
  cleanup();
  await new Promise(function settle(done) {
    setTimeout(done, 0);
  });
  clearMocks();
});

function startup() {
  return { isOn: true, isMuted: false, minutes: 10, choices: [5, 10, 15], name: "Sam", colour: "amber" };
}

function alone() {
  return { line: "Only on this computer", devices: [], problem: null, offer: null, guest: null, code: null };
}

function connections() {
  return {
    leetcode: { username: null, line: "Pours by itself when you solve one." },
    inbox: { folder: null, line: "A synced folder where Claude can leave finds for you." },
    claude: { isOn: false, config: "{ block }", file: "C:\\a\\claude_desktop_config.json" },
  };
}

function nothing() {
  return null;
}

function pack(change: Partial<ProfilePreview>): ProfilePreview {
  return {
    kind: "profile",
    semester: "Autumn",
    days: [{ name: "Mon", courses: "Maths", free: "Free from 11:00" }],
    series: [],
    enjoy: [],
    rewards: {},
    dates: [{ title: "Midterm", lines: [{ when: "Tue 15 Oct", what: "Maths" }] }],
    isPack: true,
    hasHabits: false,
    ...change,
  };
}

function startFresh() {
  view.isReady = false;
  view.enjoy = [];
  view.rewards = {};
  view.setup = { ...view.setup, needsHabits: true, habits: [], busy: ["mon", "tue"], freeFrom: "17:00" };
  replies.finish_setup = function finish() {
    view = { ...view, isReady: true };
    return view;
  };
}

async function press(name: string | RegExp) {
  await userEvent.click(await screen.findByRole("button", { name }));
}

async function passRewards() {
  await press("Music");
  await press("Next");
  await press("One album, no skipping");
  await press("Next");
}

function names(c: string[]) {
  function isKnown(x: string) {
    return c.includes(x);
  }
  return calls.map(function name(x) {
    return x[0];
  }).filter(isKnown);
}

function watchCopies() {
  const l: string[] = [];
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: {
      writeText(t: string) {
        l.push(t);
        return Promise.resolve();
      },
    },
  });
  return l;
}

test("setup goes from zero to a plan without a file", async function run() {
  startFresh();
  render(<App />);
  expect(await screen.findByText("Step 1 of 4")).toBeTruthy();
  await passRewards();
  expect(screen.getByRole("button", { name: "Next" })).toHaveProperty("disabled", true);
  await press("Read");
  await userEvent.type(screen.getByRole("textbox", { name: "Something of your own" }), "Call home{Enter}");
  await press("Next");
  await press("Tue");
  await press("Wed");
  await press("19:00");
  await press("Start");
  expect(await screen.findByText("What kind of day is it?")).toBeTruthy();
  expect(sent("save_week")[0]?.week).toEqual({
    habits: ["Read", "Call home"],
    busy: ["mon", "wed"],
    freeFrom: "19:00",
  });
  expect(names(["import_file", "save_week", "finish_setup"])).toEqual(["save_week", "finish_setup"]);
});

test("setup from photos copies the request and the first problem, then takes the file", async function run() {
  startFresh();
  const l = watchCopies();
  replies.read_request = function request() {
    return "Make a file from my photos";
  };
  replies.pick_file = function fail() {
    throw 'In the timetable, Monday, number 1, "9 am" is not a time like 08:55.';
  };
  render(<App />);
  await press("Make it from photos");
  expect(screen.getByText("The photos go to the AI you pick, not to Strevo.")).toBeTruthy();
  await press("Copy the request");
  expect(l).toEqual(["Make a file from my photos"]);
  await press("Choose file");
  expect((await screen.findByRole("alert")).textContent).toContain('"9 am" is not a time');
  await press("Copy the problem");
  expect(l[1]).toContain('"9 am" is not a time like 08:55.');
  replies.pick_file = function pick() {
    return pack({ isPack: false });
  };
  await press("Choose file");
  expect(await screen.findByText("Tue 15 Oct")).toBeTruthy();
  await press("Use this file");
  await passRewards();
  expect(screen.getByText("Step 3 of 4")).toBeTruthy();
  await press("Next");
  await press("Study");
  await press("Start");
  await waitFor(function done() {
    expect(names(["import_file", "save_week", "finish_setup"])).toEqual([
      "import_file",
      "save_week",
      "finish_setup",
    ]);
  });
});

test("a file can be left behind during setup", async function run() {
  startFresh();
  replies.pick_file = function pick() {
    return pack({});
  };
  render(<App />);
  await press("I have a Strevo file or class pack");
  await passRewards();
  expect(screen.getByText(/A class pack. It holds classes/)).toBeTruthy();
  await press("Go on without it");
  expect(screen.getByText("Step 3 of 4")).toBeTruthy();
  expect(screen.getByText("What do you want to keep up?")).toBeTruthy();
});

test("today and the week change with the kind of day", async function run() {
  render(<App />);
  await press("Free");
  expect(sent("set_kind")).toEqual([{ date: "2030-09-03", kind: "free" }]);
  expect(screen.queryByRole("button", { name: "Timetable" })).toBeNull();
  await press("Week");
  const g = within(screen.getByRole("group", { name: "Thu, what kind of day" }));
  expect(g.getByRole("button", { name: "Light" }).getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(g.getByRole("button", { name: "Busy" }));
  expect(sent("set_kind")[1]).toEqual({ date: "2030-09-05", kind: "busy" });
  const m = within(screen.getByRole("group", { name: "Mon, what kind of day" }));
  expect(m.getByRole("button", { name: "Busy" })).toHaveProperty("disabled", true);
});

test("no college words without a timetable", async function run() {
  render(<App />);
  for (const n of ["Today", "Week", "Workout", "Missed", "Parked", "Shelf"]) {
    await press(n);
    expect(document.body.textContent).not.toMatch(/class|exam|paper|slot|semester|college|lecture|timetable/i);
  }
  await press("Add");
  await press("Task");
  expect(screen.getByRole("button", { name: "Busy days" })).toBeTruthy();
});

test("habits and week are changed from settings", async function run() {
  render(<App />);
  await press("Settings");
  await press("Change your habits and week");
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Meditate" }));
  await userEvent.click(d.getByRole("button", { name: "Save" }));
  expect(sent("save_week")[0]?.week).toMatchObject({
    habits: [...own.setup.habits, "Meditate"],
  });
});

test("a timetable is added from settings with a preview first", async function run() {
  replies.pick_file = function pick() {
    return pack({});
  };
  render(<App />);
  await press("Settings");
  await press("Add one");
  await press("Choose file");
  expect(await screen.findByText(/A class pack. It holds classes/)).toBeTruthy();
  expect(sent("import_file")).toEqual([]);
  await press("Import it");
  expect(sent("import_file")).toEqual([{ date: "2030-09-03", parts: {} }]);
});

test("a timetable is removed after a new week is set, and put back", async function run() {
  view = { ...view, ...(structuredClone<unknown>(profiled) as View), hasProfile: true, semester: "Autumn" };
  render(<App />);
  await press("Settings");
  await press("Remove your timetable");
  expect(sent("remove_timetable")).toEqual([]);
  await press("Remove it");
  expect(sent("remove_timetable")[0]?.week).toEqual({
    habits: profiled.setup.habits,
    busy: profiled.setup.busy,
    freeFrom: profiled.setup.freeFrom,
  });
  await press("Undo");
  expect(sent("put_back_timetable")).toEqual([{ date: "2030-09-03" }]);
});

test("a class pack shows everything before it is saved", async function run() {
  view = { ...view, ...(structuredClone<unknown>(profiled) as View), hasProfile: true, semester: "Autumn" };
  replies.show_pack = function show() {
    return [{ title: "Monday", lines: [{ when: "09:00 to 10:00", what: "Maths, 101" }] }];
  };
  replies.export_pack = function save() {
    return "strevo-class-pack.json";
  };
  render(<App />);
  await press("Settings");
  await press("Look inside");
  expect(await screen.findByText("Maths, 101")).toBeTruthy();
  expect(sent("export_pack")).toEqual([]);
  await press("Save the pack");
  expect(sent("export_pack")).toHaveLength(1);
});
