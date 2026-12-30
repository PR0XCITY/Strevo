// @vitest-environment jsdom
import { clearMocks, mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { cleanup, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, test } from "vitest";
import type { Glance } from "../../src/api";
import { Panel } from "../../src/popups/Panel";

let calls: [string, unknown][];
let glance: Glance;

function answer(c: string, a: unknown) {
  calls.push([c, a]);
  if (c === "load_panel") return glance;
  return null;
}

beforeEach(function start() {
  calls = [];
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
    colour: "rose",
    inbox: null,
  };
  mockWindows("panel");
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

test("the panel lists today", async function run() {
  render(<Panel />);
  expect(await screen.findByText("20 of 130 ml")).toBeTruthy();
  expect(screen.getByText("Due Thu 5 Sep")).toBeTruthy();
  expect(screen.getByText("and 2 more")).toBeTruthy();
  expect(document.documentElement.dataset.colour).toBe("rose");
  await waitFor(function sized() {
    expect(calls).toContainEqual(["popup_ready", { height: 0 }]);
  });
  await userEvent.click(screen.getByRole("button", { name: "Open Strevo" }));
  expect(calls).toContainEqual(["open_main", {}]);
});

test("finds in the inbox get one line", async function run() {
  glance = { ...glance, inbox: "2 finds in your inbox" };
  render(<Panel />);
  expect(await screen.findByText("2 finds in your inbox")).toBeTruthy();
});

test("a full day says so", async function run() {
  glance = { ...glance, isFull: true, lines: [], more: 0 };
  render(<Panel />);
  expect(await screen.findByText("Full. Tonight is yours.")).toBeTruthy();
});
