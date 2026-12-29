// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import { App } from "../../src/App";
import type { ProfilePreview, View } from "../../src/api";
import sample from "../fixtures/view.json";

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
  view = structuredClone(sample) as View;
  calls = [];
  replies = {};
  mockWindows("main");
  mockIPC(answer);
  HTMLDialogElement.prototype.showModal = function open(this: HTMLDialogElement) {
    this.open = true;
  };
});

afterEach(function stop() {
  cleanup();
  clearMocks();
});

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

test("the main button pours the next task", async function run() {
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
  await userEvent.click(await screen.findByRole("button", { name: "+ Add" }));
  const d = within(screen.getByRole("dialog"));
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
  await userEvent.click(screen.getByRole("button", { name: "Music" }));
  await userEvent.click(next);
  await userEvent.click(screen.getByRole("button", { name: "One album, no skipping" }));
  await userEvent.click(screen.getByRole("button", { name: "Next" }));
  expect(screen.getByRole("button", { name: "Start" })).toHaveProperty("disabled", true);
  await userEvent.click(screen.getByRole("button", { name: "Choose file" }));
  await userEvent.click(await screen.findByRole("button", { name: "One more, Online course" }));
  await userEvent.click(screen.getByRole("button", { name: "Start" }));
  expect(await screen.findByRole("button", { name: /^One coding problem/ })).toBeTruthy();
  expect(sent("set_enjoy")[0]?.items).toEqual(["Music"]);
  expect(sent("set_rewards")[0]?.rewards).toMatchObject({ day: "One album, no skipping" });
  expect(sent("import_file")[0]).toEqual({ date: null, parts: { course: 3 } });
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
  await screen.findByText("Step 1 of 3");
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
