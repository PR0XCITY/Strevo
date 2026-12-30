import { existsSync, readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import addFormats from "ajv-formats";
import { expect, test } from "vitest";

function readJson(p: string) {
  return JSON.parse(readFileSync(p, "utf8"));
}

const a = new Ajv2020();
addFormats(a);
const v = a.compile(readJson("docs/food.schema.json"));

test("the sample food file matches the documented schema", () => {
  v(readJson("tests/fixtures/food-list.json"));
  expect(v.errors).toBeNull();
});

test("any part alone is enough", () => {
  for (const x of [
    {},
    { foods: [{ id: "toast", kcal: 120 }] },
    { meals: [{ id: "old", remove: true }] },
    { targets: { home: { least: null } }, homeUntil: null },
    { logs: [{ date: "2030-09-03", slot: "lunch", items: [{ name: "Pie", qty: 1, unit: "1 slice", kcal: 300 }] }] },
  ]) {
    expect(v(x)).toBe(true);
  }
});

test("what the app refuses, the schema refuses", () => {
  for (const x of [
    { extra: 1 },
    { schema: 2 },
    { foods: [{ kcal: 1 }] },
    { foods: [{ id: "a b" }] },
    { foods: [{ id: "a", kcal: -1 }] },
    { targets: { college: { kcal: 1400 } } },
    { rules: { yolksPerDay: 1.5 } },
    { logs: [{ date: "2030-09-03", slot: "tea" }] },
    { logs: [{ date: "2030-09-03", slot: "lunch", items: [{ qty: 1 }] }] },
  ]) {
    expect(v(x)).toBe(false);
  }
});

test.skipIf(!existsSync("personal/food.json"))("the personal food file matches too", () => {
  expect(v(readJson("personal/food.json"))).toBe(true);
});
