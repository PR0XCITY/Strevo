// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { View } from "../../src/api";
import body from "../fixtures/body.json";
import food from "../fixtures/food.json";
import own from "../fixtures/public.json";
import plan from "../fixtures/plan-menu.json";
import setup from "../fixtures/setup.json";
import sample from "../fixtures/view.json";
import wishes from "../fixtures/wishes.json";

vi.mock("../../src/window", async function phoneWindow(load) {
  return { ...(await load<object>()), isDesktop: false, thisDevice: "this phone" };
});

const { App } = await import("../../src/App");

type Args = Record<string, unknown>;

let view: View;
let calls: [string, Args][];
let replies: Record<string, unknown>;

function link(change: object) {
  return { line: "Only on this phone", devices: [], problem: null, offer: null, guest: null, code: null, ...change };
}

function phone(change: object) {
  return {
    name: "Sam",
    colour: "amber",
    reminder: "Evening",
    choices: ["Off", "Morning", "Afternoon", "Evening"],
    isMuted: false,
    top: 24,
    ...change,
  };
}

function answer(c: string, a: unknown) {
  calls.push([c, (a ?? {}) as Args]);
  return c in replies ? replies[c] : view;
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
  view = structuredClone<unknown>({ ...sample, plan, wishes, ahead: "Midterm in 9 days", hasPlaces: true, inbox: { isShown: false, finds: [] }, suggestion: null, food, ...body, ...setup }) as View;
  calls = [];
  replies = { read_link: link({}), read_phone: phone({}), set_phone: phone({}), sync_now: null, read_connections: { leetcode: { username: null, line: "Pours by itself when you solve one." } } };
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

test("the phone opens on Today with the status line and asks for a sync", async function run() {
  replies.read_link = link({ line: "2 logs waiting for your PC" });
  render(<App />);
  expect(await screen.findByText("2 logs waiting for your PC")).toBeTruthy();
  expect(screen.getByText("Midterm in 9 days")).toBeTruthy();
  await waitFor(function asked() {
    expect(sent("sync_now").length).toBeGreaterThan(0);
  });
  await waitFor(function inset() {
    expect(document.documentElement.style.getPropertyValue("--safe-top")).toBe("24px");
  });
});

test("a tap pours and a long press opens the sheet with Half", async function run() {
  render(<App />);
  const b = await screen.findByRole("button", { name: /^One coding problem/ });
  await userEvent.click(b);
  expect(sent("pour_task")).toEqual([{ date: "2030-09-03", task: "code", value: 1 }]);
  fireEvent.contextMenu(b);
  await userEvent.click(await screen.findByRole("button", { name: "Half" }));
  expect(sent("pour_task").at(-1)).toEqual({ date: "2030-09-03", task: "code", value: 0.5 });
});

test("the bottom bar reaches every screen", async function run() {
  render(<App />);
  const names = { Week: "On the shelf that day", Workout: "Your own week", Shelf: "Your shelf", More: "Settings" };
  for (const [n, text] of Object.entries(names)) {
    await userEvent.click(await screen.findByRole("button", { name: n }));
    expect(await screen.findByText(text)).toBeTruthy();
  }
});

test("without a timetable the phone asks for the kind of day and has no semester", async function run() {
  view = structuredClone<unknown>(own) as View;
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Light" }));
  expect(sent("set_kind")).toEqual([{ date: "2030-09-03", kind: "light" }]);
  await userEvent.click(screen.getByRole("button", { name: "Week" }));
  expect(await screen.findByText("What kind of day is it?")).toBeTruthy();
  expect(screen.queryByText(/class|holiday/i)).toBeNull();
  await userEvent.click(screen.getByRole("button", { name: "More" }));
  expect(screen.queryByRole("button", { name: /^Semester/ })).toBeNull();
});

test("choosing a reminder asks for notifications only when they are off", async function run() {
  replies.read_phone = phone({ isMuted: true, reminder: "Off" });
  replies.ask_notifications = phone({});
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "More" }));
  await userEvent.click(await screen.findByRole("button", { name: /^Settings/ }));
  await userEvent.click(await screen.findByRole("button", { name: "Morning" }));
  expect(sent("set_phone")).toEqual([{ reminder: "Morning" }]);
  await waitFor(function asked() {
    expect(sent("ask_notifications")).toHaveLength(1);
  });
});

test("connecting stops with a sentence when the network is refused", async function run() {
  replies.ask_network = false;
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "More" }));
  await userEvent.click(await screen.findByRole("button", { name: /^Settings/ }));
  await userEvent.click(await screen.findByRole("button", { name: "Connect" }));
  await userEvent.click(await screen.findByRole("button", { name: "Scan the code" }));
  expect((await screen.findByRole("alert")).textContent).toMatch(/network permission/);
});

test("the inbox sits under More, and only LeetCode connects on a phone", async function run() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "More" }));
  await userEvent.click(screen.getByRole("button", { name: /^Inbox/ }));
  expect(screen.getByText("Found for you")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "More" }));
  await userEvent.click(screen.getByRole("button", { name: /^Settings/ }));
  expect(await screen.findByRole("button", { name: "Connect LeetCode" })).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Connect Claude" })).toBeNull();
});

test("weight and the gym log are on the phone too", async function run() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "Workout" }));
  await userEvent.click(screen.getByRole("button", { name: "Log weight" }));
  await userEvent.click(screen.getByRole("button", { name: "Save" }));
  expect(sent("save_weight")).toEqual([{ date: "2030-09-03", on: "2030-09-03", kg: 79.4 }]);
  await userEvent.click(screen.getByRole("button", { name: /^Leg press/ }));
  expect(screen.getByText("No sets yet.")).toBeTruthy();
});

test("Today shows the open meal and leads to Food", async function run() {
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: /^Dinner.*protein to go/ }));
  expect(screen.getByRole("heading", { name: "Dinner and your night cocoa are left" })).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Had it, Night" }));
  expect(sent("save_food_log")).toEqual([
    { date: "2030-09-03", slot: "night", items: [{ key: "cocoa", qty: 1 }] },
  ]);
  await userEvent.click(screen.getByRole("button", { name: "Log Dinner" }));
  expect(screen.getByRole("dialog", { name: "Log dinner" })).toBeTruthy();
});

test("Food is not on the phone while it is off", async function run() {
  view.food = null;
  render(<App />);
  await userEvent.click(await screen.findByRole("button", { name: "More" }));
  expect(screen.queryByRole("button", { name: /^Food/ })).toBeNull();
});
