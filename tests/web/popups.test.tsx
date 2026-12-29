// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { Glance, Popup } from "../../src/api";
import { Nudge } from "../../src/popups/Nudge";
import { Panel } from "../../src/popups/Panel";

let calls: [string, unknown][];
let popup: Popup;
let glance: Glance;

function answer(c: string, a: unknown) {
  calls.push([c, a]);
  if (c === "load_nudge") return popup;
  if (c === "load_panel") return glance;
  return null;
}

beforeEach(function start() {
  calls = [];
  popup = { kind: "work", title: "Hi, we have work to do", text: "Study is all that is left. Ready?" };
  glance = {
    isReady: true,
    poured: 20,
    total: 130,
    isFull: false,
    lines: [
      { name: "Quiz, Optics", due: "Due Thu 5 Sep" },
      { name: "Easy run", due: null },
    ],
    more: 2,
  };
  mockWindows("nudge");
  mockIPC(answer);
  Object.defineProperty(document, "fonts", {
    value: { ready: Promise.resolve() },
    configurable: true,
  });
});

afterEach(function stop() {
  cleanup();
  clearMocks();
});

test("a nudge offers Start and In 30 min", async function run() {
  render(<Nudge />);
  await userEvent.click(await screen.findByRole("button", { name: "Start" }));
  await userEvent.click(screen.getByRole("button", { name: "In 30 min" }));
  expect(calls).toContainEqual(["answer_nudge", { answer: "start" }]);
  expect(calls).toContainEqual(["answer_nudge", { answer: "later" }]);
  await waitFor(function sized() {
    expect(calls).toContainEqual(["popup_ready", { height: 0 }]);
  });
});

test("time up has one button", async function run() {
  popup = { kind: "time", title: "Time's up", text: "Study. Stop here." };
  render(<Nudge />);
  await userEvent.click(await screen.findByRole("button", { name: "Open Strevo" }));
  expect(calls).toContainEqual(["answer_nudge", { answer: "open" }]);
  expect(screen.queryByRole("button", { name: "In 30 min" })).toBeNull();
});

test("the panel lists today", async function run() {
  render(<Panel />);
  expect(await screen.findByText("20 of 130 ml")).toBeTruthy();
  expect(screen.getByText("Due Thu 5 Sep")).toBeTruthy();
  expect(screen.getByText("and 2 more")).toBeTruthy();
  await userEvent.click(screen.getByRole("button", { name: "Open Strevo" }));
  expect(calls).toContainEqual(["open_main", {}]);
});

test("a full day says so", async function run() {
  glance = { ...glance, isFull: true, lines: [], more: 0 };
  render(<Panel />);
  expect(await screen.findByText("Full. Tonight is yours.")).toBeTruthy();
});
