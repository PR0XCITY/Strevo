import { existsSync, readFileSync } from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import addFormats from "ajv-formats";
import { expect, test } from "vitest";

function readJson(p: string) {
  return JSON.parse(readFileSync(p, "utf8"));
}

const a = new Ajv2020();
addFormats(a);
const v = a.compile(readJson("docs/profile.schema.json"));

test("the sample profile matches the documented schema", () => {
  v(readJson("tests/fixtures/profile.json"));
  expect(v.errors).toBeNull();
});

test("an unknown field is refused", () => {
  expect(v({ ...readJson("tests/fixtures/profile.json"), extra: 1 })).toBe(false);
});

test.skipIf(!existsSync("personal/seed.json"))("the personal profile matches too", () => {
  expect(v(readJson("personal/seed.json"))).toBe(true);
});
