import { expect, test } from "vitest";
import type { View } from "../../src/api";
import { insideOf, pickSessionShapes, pickShape, SHAPES, shineOf, surfaceOf } from "../../src/shapes";
import sample from "../fixtures/plan-menu.json";

const plan = sample as View["plan"];

test("a habit keeps the shape of its place in the list", function run() {
  function shapeOf(id: string) {
    return pickShape({ id }, plan);
  }
  expect(["course", "code", "rev", "proj:2030-12-14"].map(shapeOf)).toEqual([
    "rounded",
    "round",
    "tall",
    "small",
  ]);
  expect(shapeOf("lang")).toBe("rounded");
  const later = { ...plan, menus: {} };
  expect(pickShape({ id: "code" }, later)).toBe("round");
});

test("deadlines, workouts and one off tasks have their own shape", function run() {
  expect(pickShape({ id: "dl01a2" }, plan)).toBe("flask");
  expect(pickShape({ id: "wrk" }, plan)).toBe("oval");
  expect(pickShape({ id: "01a2c546" }, plan)).toBe("rounded");
});

test("the same session has the same shape all week", function run() {
  const l = [
    { name: "Rest", isRest: true },
    { name: "Easy run", isRest: false },
    { name: "Walk", isRest: false },
    { name: "Easy run", isRest: false },
  ];
  expect(pickSessionShapes(l)).toEqual(["small", "tall", "oval", "tall"]);
});

test("liquid stays inside the glass from empty to full", function run() {
  for (const s of Object.values(SHAPES)) {
    const n = insideOf(s);
    expect(surfaceOf(s, 0)).toBeCloseTo(n.top + n.height);
    expect(surfaceOf(s, 100)).toBeGreaterThan(n.top);
    expect(surfaceOf(s, 50)).toBeLessThan(surfaceOf(s, 0));
    expect(surfaceOf(s, 140)).toBe(surfaceOf(s, 100));
  }
});

test("the highlight stays between the glass and the liquid, in the top left", function run() {
  for (const s of Object.values(SHAPES)) {
    const n = insideOf(s);
    const e = shineOf(s);
    expect(e.x).toBeLessThan(n.x);
    expect(e.y).toBeLessThan(n.top);
    expect(e.x + e.rx).toBeLessThanOrEqual(e.right);
    expect(e.y + e.ry).toBeLessThanOrEqual(e.bottom);
    expect(e.right).toBeLessThanOrEqual(s.width / 2);
    expect(e.bottom).toBeLessThanOrEqual(n.top + n.height / 2);
  }
});
