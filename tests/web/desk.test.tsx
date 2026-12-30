// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { emit } from "@tauri-apps/api/event";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { App } from "../../src/App";
import type { FindView, ProfilePreview, TaskView, View } from "../../src/api";
import body from "../fixtures/body.json";
import food from "../fixtures/food.json";
import plan from "../fixtures/plan-menu.json";
import setup from "../fixtures/setup.json";
import sample from "../fixtures/view.json";
import wishes from "../fixtures/wishes.json";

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
  view = structuredClone<unknown>({ ...sample, plan, wishes, ahead: null, hasPlaces: true, inbox: { isShown: false, finds: [] }, suggestion: null, food, ...body, ...setup }) as View;
  calls = [];
  replies = { take_ask: nothing, take_count_question: no, read_updates: updates, read_count: nothing, read_link: alone, read_connections: connections, read_startup: startup, set_startup: startup };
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

function find(change: Partial<FindView>): FindView {
  return {
    id: "f1",
    label: "Job",
    title: "Junior role",
    detail: "Closes soon",
    by: "Duet. Due Fri 20 Sep",
    link: "https://example.com/jobs/1",
    isIdea: false,
    kind: "Job",
    due: "2030-09-20",
    minutes: 90,
    ...change,
  };
}

function no() {
  return false;
}

function updates() {
  return { found: null, isWeekly: false };
}

function nothing() {
  return null;
}

function dropTimers() {
  for (const t of view.day.tasks) t.focus = null;
}

async function openTab(name: string) {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name }));
}

test("ticking pours the task and can be undone", async function run() {
  replies.pour_task = function pour(a) {
    const t = view.day.tasks[1];
    if (!t) throw new Error("no task");
    const on = a.value === 1;
    const n = structuredClone(view);
    n.day.poured = on ? 50 : 20;
    n.day.tasks[1] = { ...t, value: on ? 1 : 0, status: on ? "Poured" : "30 ml" };
    view = n;
    return n;
  };
  render(<App />);
  const t = await screen.findByRole("button", { name: /^One coding problem/ });
  expect(t.getAttribute("aria-pressed")).toBe("false");
  await userEvent.click(t);
  expect(sent("pour_task")).toEqual([{ date: "2030-09-03", task: "code", value: 1 }]);
  expect(t.getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByRole("img", { name: "50 of 100 ml" })).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Undo" }));
  expect(sent("pour_task")[1]).toEqual({ date: "2030-09-03", task: "code", value: 0 });
  expect(t.getAttribute("aria-pressed")).toBe("false");
});

test("the main button pours a task without a timer", async function run() {
  dropTimers();
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: view.day.nextTask?.label }));
  expect(sent("pour_task")[0]).toEqual({
    date: "2030-09-03",
    task: view.day.nextTask?.id,
    value: 1,
  });
});

test("half a pour is sent from Missed", async function run() {
  await openTab("Missed");
  const b = screen.getAllByRole("button", { name: "Did half" });
  await userEvent.click(b[0] as HTMLElement);
  expect(sent("pour_task")[0]?.value).toBe(0.5);
});

test("a holiday can be switched on and off", async function run() {
  replies.toggle_holiday = function flip() {
    const n = structuredClone(view);
    n.day.isOff = !n.day.isOff;
    view = n;
    return n;
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: /It's a holiday/ }));
  await userEvent.click(screen.getByRole("button", { name: "Holiday. Put classes back" }));
  expect(sent("toggle_holiday")).toEqual([{ date: "2030-09-03" }, { date: "2030-09-03" }]);
  expect(screen.getByRole("button", { name: /It's a holiday/ })).toBeTruthy();
});

test("one class can be cancelled in the timetable", async function run() {
  await openTab("Timetable");
  const c = view.week[0]?.classes[0];
  const b = screen.getAllByRole("button", { name: new RegExp(c?.course ?? "none") });
  await userEvent.click(b[0] as HTMLElement);
  expect(sent("toggle_class")).toEqual([
    { date: "2030-09-02", start: c?.start, course: c?.course },
  ]);
});

test("a future day cannot be ticked", async function run() {
  view.day.isOpen = false;
  render(<App />);
  const t = await screen.findByRole("button", { name: /^One coding problem/ });
  await userEvent.click(t);
  expect(sent("pour_task")).toEqual([]);
  expect(screen.getByText("This day has not started yet.")).toBeTruthy();
});

test("a failed save says so in plain words", async function run() {
  replies.pour_task = function fail() {
    throw "Your data could not be saved.";
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: /^One coding problem/ }));
  expect(await screen.findByText("Your data could not be saved.")).toBeTruthy();
});

test("a failed start can be tried again", async function run() {
  replies.load_view = function fail() {
    throw "Strevo could not open your data.";
  };
  render(<App />);
  expect(await screen.findByRole("alert")).toBeTruthy();
  delete replies.load_view;
  await userEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByRole("button", { name: /^One coding problem/ })).toBeTruthy();
});

test("the add sheet saves a task with its size and day", async function run() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Add" }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Task" }));
  await userEvent.type(d.getByRole("textbox", { name: "Name" }), "Water the plants");
  await userEvent.click(d.getByRole("button", { name: "Just this day" }));
  await userEvent.click(d.getByRole("button", { name: "10 ml, small" }));
  await userEvent.click(d.getByRole("button", { name: "Add to my plan" }));
  expect(sent("add_task")).toEqual([
    { date: "2030-09-03", name: "Water the plants", when: "just_this_day", ml: 10 },
  ]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("setup picks rewards, asks about parts and imports the file", async function run() {
  const file: ProfilePreview = {
    kind: "profile",
    semester: "Autumn",
    days: [{ name: "Mon", courses: "Maths", free: "Free from 11:00" }],
    series: [{ id: "course", name: "Online course", done: 2, total: 12 }],
    enjoy: [],
    rewards: {},
    dates: [{ title: "Midterm", lines: [{ when: "Tue 15 Oct", what: "Maths" }] }],
    isPack: false,
    hasHabits: true,
  };
  view.isReady = false;
  view.hasProfile = false;
  view.enjoy = [];
  view.rewards = {};
  replies.pick_file = function pick() {
    return file;
  };
  replies.finish_setup = function finish() {
    return { ...view, isReady: true };
  };
  render(<App />);
  const next = await screen.findByRole("button", { name: "Next" });
  expect(next).toHaveProperty("disabled", true);
  await userEvent.click(screen.getByRole("button", { name: "I have a Strevo file or class pack" }));
  await userEvent.click(screen.getByRole("button", { name: "Music" }));
  await userEvent.click(next);
  await userEvent.click(screen.getByRole("button", { name: "One album, no skipping" }));
  await userEvent.click(screen.getByRole("button", { name: "Next" }));
  expect(screen.getByText("Step 3 of 3")).toBeTruthy();
  expect(screen.getByText("Tue 15 Oct")).toBeTruthy();
  await userEvent.click(await screen.findByRole("button", { name: "One more, Online course" }));
  await userEvent.click(screen.getByRole("button", { name: "Start" }));
  expect(await screen.findByRole("button", { name: /^One coding problem/ })).toBeTruthy();
  expect(sent("set_enjoy")[0]?.items).toEqual(["Music"]);
  expect(sent("set_rewards")[0]?.rewards).toMatchObject({ day: "One album, no skipping" });
  expect(sent("import_file")[0]).toEqual({ date: null, parts: { course: 3 } });
  expect(sent("save_week")).toEqual([]);
});

test("the header drags the window but its buttons do not", async function run() {
  render(<App />);
  const t = await screen.findByRole("button", { name: "Timetable" });
  fireEvent.mouseDown(t, { detail: 1 });
  expect(sent("plugin:window|start_dragging")).toHaveLength(0);
  fireEvent.mouseDown(screen.getByText("Strevo"), { detail: 1 });
  expect(sent("plugin:window|start_dragging")).toHaveLength(1);
  fireEvent.mouseDown(screen.getByText("Strevo"), { detail: 2 });
  expect(sent("plugin:window|toggle_maximize")).toHaveLength(1);
});

test("window buttons work in the header, in a sheet and in setup", async function run() {
  view.isReady = false;
  const r = render(<App />);
  await screen.findByText("Step 1 of 2");
  await userEvent.click(await screen.findByRole("button", { name: "Close window" }));
  expect(sent("plugin:window|close")).toHaveLength(1);
  r.unmount();
  view.isReady = true;
  render(<App />);
  await screen.findByRole("button", { name: "Settings" });
  await userEvent.click(await screen.findByRole("button", { name: "Minimize window" }));
  expect(sent("plugin:window|minimize")).toHaveLength(1);
  await userEvent.click(screen.getByRole("button", { name: "Settings" }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Close window" }));
  expect(sent("plugin:window|close")).toHaveLength(2);
});

function runFocus(startedAgo: number, minutes: number) {
  const a = Date.now() - startedAgo * 60000;
  view.focus = {
    id: "f1",
    date: view.day.date,
    task: "code",
    name: "One coding problem",
    doneLabel: "Finished it",
    started: a,
    halfAt: a + minutes * 30000,
    ends: a + minutes * 60000,
  };
}

test("the main button asks for a length, then starts the timer", async function run() {
  replies.start_focus = function start() {
    runFocus(0, 50);
    view = structuredClone(view);
    return view;
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: view.day.nextTask?.label }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: /^45 min/ }));
  await userEvent.click(d.getByRole("button", { name: "5 minutes more" }));
  await userEvent.click(d.getByRole("button", { name: "Start" }));
  expect(sent("start_focus")).toEqual([
    { task: view.day.nextTask?.id, minutes: 50, level: null },
  ]);
  expect(await d.findByRole("timer", { name: "50:00" })).toBeTruthy();
  expect(d.getByRole("button", { name: "Stop, count it as half" })).toHaveProperty(
    "disabled",
    true,
  );
});

test("a running focus follows the clock, not the ticks", async function run() {
  runFocus(30, 50);
  render(<App />);
  const d = within(await screen.findByRole("dialog"));
  expect(d.getByRole("timer", { name: /^(20:00|19:59)$/ })).toBeTruthy();
  const b = d.getByRole("button", { name: "Stop, count it as half" });
  expect(b).toHaveProperty("disabled", false);
  const wake = Date.now() + 40 * 60000;
  vi.spyOn(Date, "now").mockReturnValue(wake);
  fireEvent(document, new Event("visibilitychange"));
  expect(await d.findByRole("timer", { name: "0:00" })).toBeTruthy();
  expect(d.getByText("Time. Stop here or keep going, both count.")).toBeTruthy();
  vi.restoreAllMocks();
  await userEvent.click(d.getByRole("button", { name: "Stop here, count it as half" }));
  expect(sent("end_focus")).toEqual([{ id: "f1", result: "half" }]);
});

test("a deadline shows its verdict and is saved", async function run() {
  replies.judge_deadline = function judge() {
    return {
      fit: "fits",
      title: "Fits",
      detail: "Tue 1h. Nothing gets dropped.",
      already: "Already short: Lab report, Optics, 4h.",
    };
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Add" }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.type(d.getByRole("textbox", { name: "Name" }), "Physics");
  await userEvent.click(d.getByRole("button", { name: "Quiz" }));
  await userEvent.click(d.getByRole("button", { name: "4 h" }));
  expect(await d.findByText("Fits")).toBeTruthy();
  expect(d.getByText("Already short: Lab report, Optics, 4h.")).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "Add deadline" }));
  const draft = {
    id: null,
    kind: "Quiz",
    name: "Physics",
    due: view.deadlineForm.due,
    minutes: 240,
  };
  expect(sent("save_deadline")).toEqual([{ date: "2030-09-03", draft }]);
});

test("a deadline is only deleted after a second press", async function run() {
  view.day.due = [
    {
      id: "q1",
      name: "Quiz, Physics",
      when: "Due Fri 6 Sep",
      left: "3h left",
      logged: "1h of 4h logged",
      short: null,
      tone: "calm",
      kind: "Quiz",
      title: "Physics",
      due: "2030-09-06",
      minutes: 240,
    },
  ];
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: /^Quiz, Physics/ }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Delete" }));
  expect(sent("delete_deadline")).toHaveLength(0);
  await userEvent.click(d.getByRole("button", { name: "Yes, delete it" }));
  expect(sent("delete_deadline")).toEqual([{ date: "2030-09-03", id: "q1" }]);
});

test("a full bottle is opened from the shelf and time is called", async function run() {
  const b = view.shelf[0];
  if (!b) throw new Error("no bottle");
  b.isFull = true;
  replies.claim_reward = function claim() {
    const n = structuredClone(view);
    n.shelf[0] = { ...b, isOpen: true, ends: Date.now() - 1 };
    n.timer = { tier: "day", period: "2030-09-03", name: b.name, ends: Date.now() - 1 };
    return n;
  };
  await openTab("Shelf");
  await userEvent.click(screen.getByRole("button", { name: "Open it" }));
  expect(sent("claim_reward")).toEqual([{ date: "2030-09-03", tier: "day" }]);
  expect(screen.queryByRole("button", { name: "Open it" })).toBeNull();
  await userEvent.click(await screen.findByRole("button", { name: "Got it" }));
  expect(sent("end_reward")).toEqual([
    { date: "2030-09-03", tier: "day", period: "2030-09-03" },
  ]);
});

test("the look back saves one answer and shows one change", async function run() {
  replies.save_review = function save(a) {
    const n = structuredClone(view);
    n.review.why = a.why as string;
    return n;
  };
  await openTab("Missed");
  await userEvent.click(screen.getByRole("button", { name: "Look back" }));
  await userEvent.click(screen.getByRole("button", { name: "Tired" }));
  expect(sent("save_review")).toEqual([{ date: "2030-09-03", why: "Tired" }]);
  expect(await screen.findByText("Next week")).toBeTruthy();
});

test("Start on a nudge opens the timer of the first task", async function run() {
  const t = view.day.tasks[1];
  replies.take_ask = function take() {
    return { kind: "focus", task: t?.id };
  };
  render(<App />);
  const d = within(await screen.findByRole("dialog"));
  expect(d.getByText(t?.name ?? "")).toBeTruthy();
});

test("Add in the tray menu opens the add sheet in an open window", async function run() {
  render(<App />);
  await screen.findByRole("button", { name: "Add" });
  replies.take_ask = function take() {
    return { kind: "add" };
  };
  await emit("asked");
  expect(await screen.findByRole("dialog", { name: "Put something on the shelf" })).toBeTruthy();
});

test("start-up settings show and change", async function run() {
  replies.set_nudge_minutes = function set(a) {
    return { isOn: true, isMuted: false, minutes: a.minutes, choices: [5, 10, 15], name: "Sam", colour: "amber" };
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
  const b = await screen.findByRole("button", { name: "5 min" });
  expect(b.getAttribute("aria-pressed")).toBe("false");
  await userEvent.click(b);
  expect(b.getAttribute("aria-pressed")).toBe("true");
  expect(sent("set_nudge_minutes")).toEqual([{ minutes: 5 }]);
  const g = within(screen.getByRole("group", { name: /^Start with Windows/ }));
  await userEvent.click(g.getByRole("button", { name: "On" }));
  expect(sent("set_startup")).toEqual([{ on: false }]);
});

test("a click on a nudge goes back to Today", async function run() {
  await openTab("Shelf");
  replies.take_ask = function take() {
    return { kind: "today" };
  };
  await emit("asked");
  await waitFor(function moved() {
    expect(screen.getByRole("button", { name: "Today" }).getAttribute("aria-current")).toBe("page");
  });
});

test("settings say when Windows keeps nudges quiet", async function run() {
  let isMuted = true;
  replies.read_startup = function read() {
    return { isOn: true, isMuted, minutes: 10, choices: [5, 10, 15], name: "Sam", colour: "amber" };
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
  await userEvent.click(await screen.findByRole("button", { name: "Open Windows settings" }));
  expect(sent("open_notification_settings")).toHaveLength(1);
  isMuted = false;
  window.dispatchEvent(new Event("focus"));
  await waitFor(function cleared() {
    expect(screen.queryByRole("button", { name: "Open Windows settings" })).toBeNull();
  });
});

async function openMenu(name: string) {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: `More for ${name}` }));
  return within(screen.getByRole("menu", { name }));
}

test("Not today skips a task and can be undone", async function run() {
  replies.skip_task = function skip() {
    const n = structuredClone(view);
    n.day.tasks.splice(1, 1);
    n.plan.skipped = [{ id: "code", name: "One coding problem" }];
    view = n;
    return n;
  };
  const m = await openMenu("One coding problem");
  await userEvent.click(m.getByRole("menuitem", { name: "Not today" }));
  expect(sent("skip_task")).toEqual([{ date: "2030-09-03", task: "code" }]);
  await userEvent.click(screen.getByRole("button", { name: "Undo" }));
  await userEvent.click(screen.getByRole("button", { name: "Bring back One coding problem" }));
  expect(sent("bring_back_task")).toEqual([
    { date: "2030-09-03", task: "code" },
    { date: "2030-09-03", task: "code" },
  ]);
});

test("a right click opens the same menu, a workout can only be skipped", async function run() {
  render(<App />);
  const t = view.day.tasks.find(function isWorkout(x) {
    return x.id === "wrk";
  });
  fireEvent.contextMenu(await screen.findByRole("button", { name: new RegExp(`^${t?.name}`) }));
  const m = within(screen.getByRole("menu"));
  expect(m.getAllByRole("menuitem")).toHaveLength(1);
  expect(m.getByRole("menuitem", { name: "Not today" })).toBe(document.activeElement);
});

test("an edit sends only what changed", async function run() {
  const m = await openMenu("One coding problem");
  await userEvent.keyboard("{ArrowDown}{Enter}");
  expect(m).toBeTruthy();
  const d = within(screen.getByRole("dialog", { name: "Edit task" }));
  const n = d.getByRole("textbox", { name: "Name" });
  await userEvent.clear(n);
  await userEvent.type(n, "Two problems");
  await userEvent.click(d.getByRole("button", { name: "5 ml more" }));
  await userEvent.click(d.getByRole("button", { name: "Save" }));
  expect(sent("edit_task")).toEqual([
    {
      date: "2030-09-03",
      key: "code",
      edit: { name: "Two problems", detail: null, ml: 35, minutes: null },
    },
  ]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

test("removing asks once and can be undone", async function run() {
  const m = await openMenu("Review classes");
  await userEvent.click(m.getByRole("menuitem", { name: "Remove from my plan" }));
  expect(sent("set_task_state")).toHaveLength(0);
  const d = within(screen.getByRole("dialog"));
  expect(d.getByText(/will stop from today on/)).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "Remove it" }));
  await userEvent.click(screen.getByRole("button", { name: "Undo" }));
  expect(sent("set_task_state")).toEqual([
    { date: "2030-09-03", key: "rev", state: "removed" },
    { date: "2030-09-03", key: "rev", state: "on" },
  ]);
});

test("settings switch habits, edit them and bring removed ones back", async function run() {
  const h = view.plan.habits.splice(2, 1);
  view.plan.removed = h;
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.getByText("5 on, 1 removed.")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Open your habits" }));
  const g = within(screen.getByRole("group", { name: "One coding problem" }));
  await userEvent.click(g.getByRole("button", { name: "On" }));
  await userEvent.click(screen.getByRole("button", { name: "Bring back Review classes" }));
  expect(sent("set_task_state")).toEqual([
    { date: "2030-09-03", key: "code", state: "off" },
    { date: "2030-09-03", key: "rev", state: "on" },
  ]);
  await userEvent.click(screen.getByRole("button", { name: "Edit One coding problem" }));
  await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
  expect(screen.getByRole("dialog", { name: "Settings" })).toBeTruthy();
});

async function openBottle() {
  await openTab("Shelf");
  await userEvent.click(screen.getByRole("button", { name: "Wishes, One episode" }));
  return within(screen.getByRole("dialog", { name: "After a full day" }));
}

test("a bottle opens its list, where one wish is picked", async function run() {
  const d = await openBottle();
  const a = d.getByRole("button", { name: /^One episode/ });
  expect(a.getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(d.getByRole("button", { name: /^Game night/ }));
  expect(sent("pick_wish")).toEqual([{ date: "2030-09-03", id: "wish-0-1" }]);
});

test("wishes can be moved, edited and deleted after one question", async function run() {
  const d = await openBottle();
  await userEvent.click(d.getByRole("button", { name: "More for Game night" }));
  await userEvent.click(screen.getByRole("menuitem", { name: "Move up" }));
  expect(sent("move_wish")).toEqual([{ date: "2030-09-03", id: "wish-0-1", up: true }]);
  await userEvent.click(d.getByRole("button", { name: "More for Game night" }));
  await userEvent.click(screen.getByRole("menuitem", { name: "Delete" }));
  expect(sent("delete_wish")).toHaveLength(0);
  await userEvent.click(d.getByRole("button", { name: "Delete it" }));
  expect(sent("delete_wish")).toEqual([{ date: "2030-09-03", id: "wish-0-1" }]);
  await userEvent.click(d.getByRole("button", { name: "More for One episode" }));
  await userEvent.click(screen.getByRole("menuitem", { name: "Edit" }));
  const f = within(screen.getByRole("dialog", { name: "Edit wish" }));
  await userEvent.click(f.getByRole("button", { name: "Just once" }));
  await userEvent.click(f.getByRole("button", { name: "Save" }));
  expect(sent("save_wish")[0]?.draft).toEqual({
    id: "wish-0-0",
    tier: "day",
    name: "One episode",
    place: "away",
    timer_minutes: 40,
    once: true,
  });
});

test("a full bottle holds the picked wish", async function run() {
  const l = view.wishes[0];
  if (!l?.wishes[0]) throw new Error("no wish");
  l.lockNote = "This bottle is full. Open it, then you can pick another.";
  l.wishes[0].isHeld = true;
  const d = await openBottle();
  expect(d.getByText(l.lockNote)).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "More for One episode" }));
  expect(screen.queryByRole("menuitem", { name: "Edit" })).toBeNull();
  expect(screen.queryByRole("menuitem", { name: "Delete" })).toBeNull();
});

test("+ Add saves a reward with all its answers", async function run() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Add" }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Reward" }));
  await userEvent.type(d.getByRole("textbox", { name: "Name" }), "Concert");
  await userEvent.click(d.getByRole("button", { name: "At home" }));
  await userEvent.click(d.getByRole("button", { name: "Just once" }));
  await userEvent.click(d.getByRole("button", { name: "With a timer" }));
  await userEvent.click(d.getByRole("button", { name: "5 minutes more" }));
  await userEvent.click(d.getByRole("button", { name: "Add to my shelf" }));
  expect(sent("save_wish")[0]?.draft).toEqual({
    id: null,
    tier: "day",
    name: "Concert",
    place: "home",
    timer_minutes: 35,
    once: true,
  });
});

test("an empty list asks for a wish and shows no open button", async function run() {
  const [b, l] = [view.shelf[0], view.wishes[0]];
  if (!b || !l) throw new Error("no bottle");
  b.isFull = true;
  b.name = "Add something worth filling this for";
  view.day.rewardLine = b.name;
  l.isEmpty = true;
  l.wishes = [];
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: b.name }));
  const d = within(screen.getByRole("dialog", { name: "After a full day" }));
  expect(d.getByRole("button", { name: "+ Add a wish" })).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "Close" }));
  await userEvent.click(screen.getByRole("button", { name: "Shelf" }));
  expect(screen.queryByRole("button", { name: "Open it" })).toBeNull();
});

function fillDay(n: number) {
  const t = view.day.tasks[0];
  if (!t) throw new Error("no task");
  const l: TaskView[] = [];
  for (let i = 0; i < n; i++) {
    l.push({ ...t, id: `task-${i}`, name: `Task number ${i}`, value: 0, status: "10 ml" });
  }
  view.day.tasks = l;
}

test.each([
  [0, []],
  [1, [1]],
  [6, [6]],
  [7, [4, 3]],
  [12, [6, 6]],
  [13, [5, 5, 3]],
])("%i tasks stand on their shelves", async function run(n, want) {
  fillDay(n);
  render(<App />);
  await screen.findByRole("group", { name: "Rewards" });
  const l = screen.queryAllByRole("group", { name: "Tasks" });
  function countBottles(e: HTMLElement) {
    return within(e).getAllByRole("button", { name: /^Task number/ }).length;
  }
  expect(l.filter(hasBottles).map(countBottles)).toEqual(want);
  expect(screen.queryAllByText(/^Nothing planned/)).toHaveLength(n ? 0 : 1);
});

function hasBottles(e: HTMLElement) {
  return e.querySelector("button") !== null;
}

test("a long name is shown and kept in full in the tooltip", async function run() {
  fillDay(1);
  const name = "Read the whole chapter about waves and write a short summary".slice(0, 60);
  expect(name).toHaveLength(60);
  Object.assign(view.day.tasks[0] ?? {}, { name, detail: "One sitting" });
  render(<App />);
  const b = await screen.findByRole("button", { name: `${name}, One sitting, 10 ml` });
  expect(b.title).toBe(`${name}, One sitting`);
});

test("half and full are told in words and can be taken back", async function run() {
  fillDay(2);
  Object.assign(view.day.tasks[0] ?? {}, { value: 0.5, status: "Half" });
  Object.assign(view.day.tasks[1] ?? {}, { value: 1, status: "Poured" });
  render(<App />);
  const a = await screen.findByRole("button", { name: /^Task number 0.*Half$/ });
  const b = screen.getByRole("button", { name: /^Task number 1.*Poured$/ });
  expect(a.getAttribute("aria-pressed")).toBe("mixed");
  expect(b.getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(screen.getByRole("button", { name: "Half of Task number 0" }));
  await userEvent.click(screen.getByRole("button", { name: "Half of Task number 1" }));
  await userEvent.click(b);
  const l = sent("pour_task");
  expect(l.map(valueOf)).toEqual([
    ["task-0", 0],
    ["task-1", 0.5],
    ["task-1", 0],
  ]);
});

function valueOf(a: Args) {
  return [a.task, a.value];
}

test("the greeting has the name only on the real day", async function run() {
  const r = render(<App />);
  expect(await screen.findByRole("heading", { name: /^Good \w+, Sam$/ })).toBeTruthy();
  r.unmount();
  view.today = "2030-09-02";
  render(<App />);
  expect(await screen.findByRole("heading", { name: view.day.label })).toBeTruthy();
});

test("the colour is picked in Settings and shown at once", async function run() {
  replies.set_startup = function set(a) {
    return { ...startup(), colour: a.colour };
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
  const g = within(await screen.findByRole("group", { name: "Colour" }));
  expect(g.getAllByRole("button")).toHaveLength(4);
  expect(g.getByRole("button", { name: "Amber" }).getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(g.getByRole("button", { name: "Sage" }));
  expect(sent("set_startup")).toEqual([{ colour: "sage" }]);
  expect(g.getByRole("button", { name: "Sage" }).getAttribute("aria-pressed")).toBe("true");
  expect(document.documentElement.dataset.colour).toBe("sage");
});

test("the inbox tab shows only when there is something behind it", async function run() {
  render(<App />);
  await screen.findByRole("button", { name: "Parked" });
  expect(screen.queryByRole("button", { name: /^Inbox/ })).toBeNull();
});

test("a find becomes a deadline after its verdict", async function run() {
  view.inbox = { isShown: true, finds: [find({})] };
  replies.judge_deadline = function judge() {
    return { fit: "fits", title: "It fits", detail: "Room on Friday.", already: null };
  };
  await openTab("Inbox 1");
  await userEvent.click(screen.getByRole("button", { name: "Add to my plan: Junior role" }));
  expect(await screen.findByText("It fits")).toBeTruthy();
  expect(screen.getByRole("button", { name: "1.5 h" }).getAttribute("aria-pressed")).toBe("true");
  expect(screen.getByRole("button", { name: "Job" }).getAttribute("aria-pressed")).toBe("true");
  await userEvent.click(screen.getByRole("button", { name: "Add to my plan" }));
  expect(sent("add_find")).toEqual([
    {
      date: "2030-09-03",
      id: "f1",
      draft: { id: null, kind: "Job", name: "Junior role", due: "2030-09-20", minutes: 90 },
    },
  ]);
});

test("finds are plain text and a link shows its address first", async function run() {
  view.inbox = { isShown: true, finds: [find({ title: "<img src=x onerror=alert(1)>" })] };
  await openTab("Inbox 1");
  expect(screen.getByText("<img src=x onerror=alert(1)>")).toBeTruthy();
  expect(document.querySelector("main img[src]")).toBeNull();
  expect(document.querySelector("main a")).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: /^Open the page/ }));
  expect(screen.getByText("https://example.com/jobs/1")).toBeTruthy();
  expect(sent("open_find_link")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "Open it" }));
  expect(sent("open_find_link")).toEqual([{ id: "f1" }]);
});

test("not for me hides, and an idea is parked", async function run() {
  view.inbox = { isShown: true, finds: [find({}), find({ id: "f2", title: "Whittle", isIdea: true, link: null })] };
  await openTab("Inbox 2");
  await userEvent.click(screen.getByRole("button", { name: "Not for me: Junior role" }));
  await userEvent.click(screen.getByRole("button", { name: "Park it: Whittle" }));
  expect(sent("hide_find")[0]?.id).toBe("f1");
  expect(sent("park_find")[0]?.id).toBe("f2");
});

test("a suggested week shows before and after", async function run() {
  view.suggestion = {
    id: "p1",
    more: 0,
    rows: [
      { short: "Mon", before: "Rest", beforeDetail: "", after: "Easy swim", afterDetail: "20 min", beforeExercises: [], afterExercises: ["Row, 3 x 10 at 40 kg"], isChanged: true },
      { short: "Tue", before: "Walk", beforeDetail: "Any pace", after: "Walk", afterDetail: "Any pace", beforeExercises: [], afterExercises: [], isChanged: false },
    ],
  };
  await openTab("Workout");
  await userEvent.click(screen.getByRole("button", { name: "See the week" }));
  expect(screen.getByRole("row", { name: /^Mon ?Rest ?Easy swim ?20 min/ })).toBeTruthy();
  expect(screen.getByText("Row, 3 x 10 at 40 kg")).toBeTruthy();
  expect(screen.getByRole("row", { name: /^Tue ?Walk ?Any pace ?Same/ })).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Use this week" }));
  expect(sent("answer_proposal")).toEqual([{ date: "2030-09-03", id: "p1", accept: true }]);
});

test("connections are off until asked for in Settings", async function run() {
  await openTab("Settings");
  await userEvent.click(await screen.findByRole("button", { name: "Connect LeetCode" }));
  replies.set_leetcode = function connect() {
    return { ...connections(), leetcode: { username: "sample", line: "Checking now." } };
  };
  await userEvent.type(screen.getByRole("textbox", { name: /LeetCode username/ }), "sample{enter}");
  expect(sent("set_leetcode")).toEqual([{ username: "sample" }]);
  expect(await screen.findByText("Checking now.")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Connect Claude" }));
  expect(screen.queryByText("{ block }")).toBeNull();
  replies.set_claude = function on() {
    const c = connections();
    return { ...c, claude: { ...c.claude, isOn: true } };
  };
  await userEvent.click(await screen.findByRole("button", { name: "Off" }));
  expect(await screen.findByText("{ block }")).toBeTruthy();
});

test("a weight is saved for the picked day, edited and deleted with undo", async function run() {
  await openTab("Workout");
  expect(screen.getByRole("img", { name: /^6 weights, 79.4 kg now/ })).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Log weight" }));
  let d = within(screen.getByRole("dialog"));
  const box = d.getByRole<HTMLInputElement>("textbox", { name: /^Weight today/ });
  expect(box.value).toBe("79.4");
  await userEvent.clear(box);
  await userEvent.type(box, "abc");
  expect(d.getByRole<HTMLButtonElement>("button", { name: "Save" }).disabled).toBe(true);
  await userEvent.clear(box);
  await userEvent.type(box, "79,1");
  await userEvent.click(d.getByRole("button", { name: "Save" }));
  expect(sent("save_weight")).toEqual([{ date: "2030-09-03", on: "2030-09-03", kg: 79.1 }]);
  await userEvent.click(screen.getByRole("button", { name: "Log weight" }));
  d = within(screen.getByRole("dialog"));
  await userEvent.click(d.getByRole("button", { name: "Edit Tue 27 Aug" }));
  expect(d.getByRole<HTMLInputElement>("textbox").value).toBe("79.6");
  await userEvent.click(d.getByRole("button", { name: "Delete Tue 27 Aug" }));
  expect(sent("delete_weight")).toEqual([{ date: "2030-09-03", on: "2030-08-27" }]);
  await userEvent.click(screen.getByRole("button", { name: "Undo" }));
  expect(sent("save_weight")[1]).toEqual({ date: "2030-09-03", on: "2030-08-27", kg: 79.6 });
});

test("one weight shows a quiet line and no chart", async function run() {
  view.weight = { ...view.weight, chart: null, pace: null, quiet: "One more on another day." };
  await openTab("Workout");
  expect(screen.getByText("One more on another day.")).toBeTruthy();
  expect(screen.queryByRole("img", { name: /weights/ })).toBeNull();
});

test("logging a set shows last time and starts from it", async function run() {
  await openTab("Workout");
  await userEvent.click(screen.getByRole("button", { name: /^Chest press/ }));
  const d = within(screen.getByRole("dialog"));
  expect(d.getByText(/^Last time, Tue 27 Aug/).textContent).toContain("35 kg x 10, 8");
  expect(d.getByRole<HTMLInputElement>("textbox", { name: /^Weight/ }).value).toBe("37.5");
  const reps = d.getByRole("textbox", { name: "Reps" });
  await userEvent.clear(reps);
  await userEvent.type(reps, "9");
  await userEvent.click(d.getByRole("button", { name: "Add set" }));
  expect(sent("save_set")).toEqual([
    { date: "2030-09-03", draft: { id: null, date: "2030-09-03", exercise: "chest press", kg: 37.5, reps: 9 } },
  ]);
  await userEvent.click(d.getByRole("button", { name: "Edit set 1" }));
  await userEvent.click(d.getByRole("button", { name: "Save set" }));
  expect(sent("save_set")[1]).toMatchObject({ draft: { id: "set-0", kg: 37.5, reps: 8 } });
  await userEvent.click(d.getByRole("button", { name: "Delete set 1" }));
  expect(sent("delete_set")).toEqual([{ date: "2030-09-03", id: "set-0" }]);
});

test("a locked gym log shows history and takes no sets", async function run() {
  view.gym = { ...view.gym, isLocked: true, isOpen: false, note: "Locked until your doctor clears you" };
  await openTab("Workout");
  expect(screen.getByText("Locked until your doctor clears you")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: /^Chest press/ }));
  const d = within(screen.getByRole("dialog"));
  expect(d.queryByRole("textbox")).toBeNull();
  expect(d.queryByRole("button", { name: "Edit set 1" })).toBeNull();
  expect(d.getByText("35 kg x 10, 8")).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "Close" }));
  await userEvent.click(screen.getByRole("button", { name: "My doctor cleared me" }));
  expect(sent("set_weights_open")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "Yes, my doctor cleared me" }));
  expect(sent("set_weights_open")).toEqual([{ date: "2030-09-03", on: true }]);
});

test("the exercise list can grow, move, rename and shrink", async function run() {
  await openTab("Workout");
  await userEvent.click(screen.getByRole("button", { name: "Exercises" }));
  const d = within(screen.getByRole("dialog"));
  await userEvent.type(d.getByRole("textbox", { name: "New exercise" }), "Row{Enter}");
  expect(sent("add_exercise")).toEqual([{ date: "2030-09-03", name: "Row" }]);
  async function pick(name: string) {
    await userEvent.click(d.getByRole("button", { name: "More for Chest press" }));
    await userEvent.click(d.getByRole("menuitem", { name }));
  }
  await pick("Move up");
  expect(sent("move_exercise")).toEqual([{ date: "2030-09-03", id: "chest press", up: true }]);
  await pick("Rename");
  await userEvent.type(d.getByRole("textbox", { name: "New name for Chest press" }), " machine{Enter}");
  expect(sent("rename_exercise")).toEqual([
    { date: "2030-09-03", id: "chest press", name: "Chest press machine" },
  ]);
  await pick("Remove");
  expect(sent("remove_exercise")).toEqual([{ date: "2030-09-03", id: "chest press" }]);
  expect(screen.getByText(/Its sets are kept/)).toBeTruthy();
});

test("the counting question gives both answers the same weight and closing means no", async function run() {
  replies.take_count_question = function ask() {
    return true;
  };
  render(<App />);
  const d = within(await screen.findByRole("dialog", { name: "Can Strevo count you?" }));
  const yes = d.getByRole("button", { name: "Yes" });
  expect(yes.className).toBe(d.getByRole("button", { name: "No" }).className);
  expect(sent("set_count")).toEqual([]);
  await userEvent.click(d.getByRole("button", { name: "Close" }));
  expect(sent("set_count")).toEqual([{ on: false }]);
  expect(screen.queryByRole("dialog")).toBeNull();
});

async function openSettings() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
}

test("without a counter address nothing about counting shows", async function run() {
  await openSettings();
  await screen.findByRole("button", { name: "Check for updates" });
  expect(screen.queryByText("Count me")).toBeNull();
});

test("settings shows the exact counting message", async function run() {
  const message = '{"version":"1.0.0"}';
  replies.read_count = function read() {
    return { isOn: false, message };
  };
  replies.set_count = function set(a) {
    return { isOn: a.on, message };
  };
  await openSettings();
  expect(await screen.findByText(message)).toBeTruthy();
  const g = within(screen.getByRole("group", { name: /^Count me/ }));
  await userEvent.click(g.getByRole("button", { name: "Off" }));
  expect(sent("set_count")).toEqual([{ on: true }]);
  expect(await g.findByRole("button", { name: "On" })).toBeTruthy();
});

test("updates are asked for only by the user", async function run() {
  replies.check_updates = function check() {
    return { found: "1.1.0", isWeekly: false };
  };
  await openSettings();
  const b = await screen.findByRole("button", { name: "Check for updates" });
  expect(sent("check_updates")).toEqual([]);
  await userEvent.click(b);
  expect(await screen.findByText("Strevo 1.1.0 is ready to install.")).toBeTruthy();
  expect(sent("install_update")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "Install" }));
  expect(sent("install_update")).toHaveLength(1);
});

test("deleting everything waits for its own button", async function run() {
  await openSettings();
  await userEvent.click(await screen.findByRole("button", { name: "Delete everything" }));
  const d = within(await screen.findByRole("dialog", { name: "Delete everything?" }));
  expect(document.activeElement).toBe(d.getByRole("button", { name: "Keep it" }));
  expect(sent("erase_everything")).toEqual([]);
  await userEvent.click(d.getByRole("button", { name: "Delete everything" }));
  expect(sent("erase_everything")).toHaveLength(1);
});

test("feedback shows the details and sends nothing", async function run() {
  replies.read_details = function read() {
    return "Strevo 1.0.0, windows";
  };
  await openSettings();
  await userEvent.click(await screen.findByRole("button", { name: "Send feedback" }));
  expect(await screen.findByText("Strevo 1.0.0, windows")).toBeTruthy();
  expect(sent("open_page")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "Open GitHub" }));
  expect(sent("open_page")).toEqual([{ page: "feedback" }]);
});

test("licences open with their text", async function run() {
  await openSettings();
  await userEvent.click(await screen.findByRole("button", { name: "Licences" }));
  await userEvent.click(await screen.findByText(/^react 19/, {}, { timeout: 4000 }));
  expect(await screen.findByText(/Permission is hereby granted/)).toBeTruthy();
});

function weigh() {
  return { total: "300 kcal, 33 g protein", hint: null };
}

function menu() {
  if (!view.food) throw new Error("no food");
  return view.food;
}

test("a suggested meal is logged in one tap and can be undone", async function run() {
  await openTab("Food");
  expect(screen.getByRole("heading", { name: "Dinner and your night cocoa are left" })).toBeTruthy();
  const x = menu().ideas[0];
  await userEvent.click(screen.getByRole("button", { name: `Had it, ${x?.name}` }));
  expect(sent("save_food_log")).toEqual([{ date: "2030-09-03", slot: "dinner", items: x?.picks }]);
  await userEvent.click(await screen.findByRole("button", { name: "Undo" }));
  expect(sent("undo_food")).toEqual([{ date: "2030-09-03" }]);
});

test("show others moves on and comes back round", async function run() {
  const m = menu();
  const x = m.ideas[0];
  if (x) m.ideas.push({ ...x, id: "extra", name: "Extra" });
  await openTab("Food");
  expect(screen.getAllByRole("button", { name: /^Had it, / })).toHaveLength(3);
  await userEvent.click(screen.getByRole("button", { name: "Show others" }));
  expect(screen.getAllByRole("button", { name: /^Had it, / })).toHaveLength(menu().ideas.length - 3);
  await userEvent.click(screen.getByRole("button", { name: "Show others" }));
  expect(screen.getAllByRole("button", { name: /^Had it, / })).toHaveLength(3);
});

test("a meal is searched, changed by its own step and saved", async function run() {
  replies.weigh_meal = weigh;
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: "Log dinner" }));
  const d = within(screen.getByRole("dialog", { name: "Log dinner" }));
  await userEvent.type(d.getByRole("textbox", { name: "Search what you ate" }), "salm");
  await userEvent.click(d.getByRole("button", { name: "Salmon" }));
  await userEvent.click(d.getByRole("button", { name: "0.5 Salmon more" }));
  expect(await d.findByText("300 kcal, 33 g protein")).toBeTruthy();
  await userEvent.click(d.getByRole("button", { name: "Save dinner" }));
  expect(sent("save_food_log")).toEqual([
    { date: "2030-09-03", slot: "dinner", items: [{ key: "salmon", qty: 1.5 }] },
  ]);
});

test("other names find a food, and an unknown one can be added", async function run() {
  replies.weigh_meal = weigh;
  replies.save_food = function save(a) {
    const n = structuredClone(view);
    const x = a.draft as object;
    n.food?.foods.push({ ...x, id: "rye", aka: [], had: true, isEstimate: false, line: "" } as never);
    view = n;
    return n;
  };
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: "Log dinner" }));
  const s = screen.getByRole("textbox", { name: "Search what you ate" });
  await userEvent.type(s, "oatm");
  expect(within(screen.getByRole("dialog")).getByRole("button", { name: "Porridge" })).toBeTruthy();
  await userEvent.clear(s);
  await userEvent.type(s, "Rye");
  await userEvent.click(screen.getByRole("button", { name: "New food" }));
  const b = screen.getByRole("button", { name: "Save" }) as HTMLButtonElement;
  expect(b.disabled).toBe(true);
  await userEvent.type(screen.getByLabelText("One is"), "1 slice");
  await userEvent.type(screen.getByRole("textbox", { name: "Energy in one" }), "85");
  await userEvent.click(b);
  expect(sent("save_food")[0]?.draft).toMatchObject({ id: null, name: "Rye", unit: "1 slice", kcal: 85, protein: 0 });
  await userEvent.click(await screen.findByRole("button", { name: "Save dinner" }));
  expect(sent("save_food_log")[0]?.items).toEqual([{ key: "rye", qty: 1 }]);
});

test("a logged meal opens with its amounts and can be taken back", async function run() {
  replies.weigh_meal = weigh;
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: /^Lunch, porridge bowl/ }));
  await userEvent.click(screen.getByRole("button", { name: "0.5 Porridge less" }));
  await userEvent.click(screen.getByRole("button", { name: "0.5 Porridge less" }));
  await userEvent.click(screen.getByRole("button", { name: "0.5 Porridge less" }));
  await userEvent.click(screen.getByRole("button", { name: "Take lunch back" }));
  expect(sent("save_food_log")).toEqual([{ date: "2030-09-03", slot: "lunch", items: [] }]);
});

test("JSON shows old and new before anything is saved", async function run() {
  replies.check_food_text = function check(a) {
    if (a.text === "oops") throw "Line 1: This should be a block in curly brackets.";
    return {
      changes: [
        { group: "Foods", name: "Toast", kind: "changed", detail: "", parts: [{ label: "Calories", old: "90 kcal", new: "120 kcal" }] },
      ],
    };
  };
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: "Update with JSON" }));
  const t = screen.getByRole("textbox", { name: "Your JSON" });
  await userEvent.type(t, "oops");
  await userEvent.click(screen.getByRole("button", { name: "See the changes" }));
  expect((await screen.findByRole("alert")).textContent).toMatch(/^Line 1:.*Nothing was changed\./);
  await userEvent.type(t, "!");
  await userEvent.click(screen.getByRole("button", { name: "See the changes" }));
  expect(await screen.findByText("90 kcal")).toBeTruthy();
  expect(screen.getByText("120 kcal")).toBeTruthy();
  expect(sent("apply_food")).toEqual([]);
  await userEvent.click(screen.getByRole("button", { name: "Save" }));
  expect(sent("apply_food")).toEqual([{ date: "2030-09-03" }]);
  expect(await screen.findByRole("button", { name: "Undo" })).toBeTruthy();
});

test("food is gone until it is switched on in Settings", async function run() {
  const f = view.food;
  view.food = null;
  replies.set_food = function flip(a) {
    view = { ...view, food: a.on ? f : null };
    return view;
  };
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Settings" }));
  expect(screen.queryByRole("button", { name: "Food" })).toBeNull();
  await userEvent.click(within(screen.getByRole("group", { name: /^Food/ })).getByRole("button"));
  expect(sent("set_food")).toEqual([{ date: "2030-09-03", on: true }]);
  expect(await screen.findByRole("button", { name: "Food" })).toBeTruthy();
});

test("food from Claude waits for an answer", async function run() {
  menu().found = {
    id: "p1",
    title: "Dinner on Tue 3 Sep",
    changes: [{ group: "Logs", name: "Dinner", kind: "new", detail: "1 bowl bean stew", parts: [] }],
    problem: null,
    more: 0,
  };
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: "Look at it" }));
  expect(screen.getByText("1 bowl bean stew")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Leave it out" }));
  expect(sent("answer_food")).toEqual([{ date: "2030-09-03", id: "p1", accept: false }]);
});

test("targets are typed by the user and keep the parts not shown", async function run() {
  await openTab("Food");
  await userEvent.click(screen.getByRole("button", { name: "Your targets" }));
  const e = screen.getByRole("textbox", { name: "Energy" });
  await userEvent.clear(e);
  await userEvent.type(e, "2100");
  await userEvent.click(screen.getByRole("button", { name: "Save" }));
  expect(sent("save_target")).toEqual([
    { date: "2030-09-03", place: "college", target: { kcal: 2100, least: 1800, protein: 100, proteinTop: 120, fat: 60, fibre: 25 } },
  ]);
});
