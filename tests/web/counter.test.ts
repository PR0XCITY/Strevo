import { readFileSync } from "node:fs";
import { DatabaseSync, type SQLInputValue } from "node:sqlite";
import { beforeEach, expect, test } from "vitest";
import { answer, type Env } from "../../counter/src/index";

const NOW = new Date("2027-03-03T12:00:00Z");
const WEEK = "2027-03-01";
const TOKEN = "a-long-secret-token-for-the-stats-page";
const GOOD = {
  version: "1.0.0",
  system: "windows",
  installed: "2027-02-01",
  days: 5,
  deadlines: true,
  focus: false,
  sync: true,
  pack: false,
};

let db: DatabaseSync;
let env: Env;
let left: number;

class Prepared {
  constructor(
    private q: string,
    private v: SQLInputValue[] = [],
  ) {}

  bind(...v: unknown[]) {
    return new Prepared(this.q, v as SQLInputValue[]);
  }

  first<T>() {
    return Promise.resolve((db.prepare(this.q).get(...this.v) ?? null) as T | null);
  }

  all<T>() {
    return Promise.resolve({ results: db.prepare(this.q).all(...this.v) as T[] });
  }
}

beforeEach(function start() {
  db = new DatabaseSync(":memory:");
  db.exec(readFileSync("counter/schema.sql", "utf8"));
  left = 1000;
  env = {
    STATS_TOKEN: TOKEN,
    LIMIT: {
      limit() {
        left -= 1;
        return Promise.resolve({ success: left >= 0 });
      },
    },
    DB: {
      prepare(q) {
        return new Prepared(q);
      },
      async batch(l) {
        for (const s of l) await s.first();
      },
    },
  };
});

async function send(body: string, now = NOW) {
  const r = new Request("https://c.example/count", { method: "POST", body, headers: { "CF-Connecting-IP": "203.0.113.9" } });
  return (await answer(r, env, now)).status;
}

function stats(password: string | null) {
  const headers: Record<string, string> = password === null ? {} : { Authorization: `Basic ${btoa(`me:${password}`)}` };
  return answer(new Request("https://c.example/stats", { headers }), env, NOW);
}

function rows() {
  return db.prepare("SELECT * FROM total").all();
}

test("a message only raises totals", async function run() {
  expect(await send(JSON.stringify(GOOD))).toBe(204);
  expect(await send(JSON.stringify(GOOD))).toBe(204);
  const l = rows();
  expect(l).toHaveLength(7);
  for (const r of l) expect(r).toMatchObject({ week: WEEK, n: 2 });
  expect(JSON.stringify(l)).not.toContain("203.0.113.9");
});

test("anything that is not exactly the message is refused", async function run() {
  const bad = [
    "",
    "[]",
    "null",
    "not json",
    JSON.stringify({ ...GOOD, name: "Sam" }),
    JSON.stringify({ ...GOOD, pack: undefined }),
    JSON.stringify({ ...GOOD, version: "1.0.0<b>" }),
    JSON.stringify({ ...GOOD, system: "beos" }),
    JSON.stringify({ ...GOOD, days: 8 }),
    JSON.stringify({ ...GOOD, days: 1.5 }),
    JSON.stringify({ ...GOOD, days: "5" }),
    JSON.stringify({ ...GOOD, focus: 1 }),
    JSON.stringify({ ...GOOD, installed: "2027-02-02" }),
    JSON.stringify({ ...GOOD, installed: "2020-01-06" }),
    JSON.stringify({ ...GOOD, installed: "2027-06-07" }),
    JSON.stringify({ ...GOOD, installed: "2027-02-31" }),
  ];
  for (const b of bad) expect(await send(b), b).toBe(400);
  expect(rows()).toHaveLength(0);
});

test("a huge message is refused before it is read", async function run() {
  expect(await send(JSON.stringify(GOOD).padEnd(1025))).toBe(413);
  expect(await send("x".repeat(5_000_000))).toBe(413);
  expect(await send(JSON.stringify(GOOD).padEnd(1024))).toBe(204);
});

test("too many messages are turned away", async function run() {
  left = 1;
  expect(await send(JSON.stringify(GOOD))).toBe(204);
  expect(await send(JSON.stringify(GOOD))).toBe(429);
});

test("made up versions cannot fill the table", async function run() {
  for (let k = 0; k < 60; k += 1) await send(JSON.stringify({ ...GOOD, version: `1.0.${k}` }));
  const l = db.prepare("SELECT name FROM total WHERE kind = 'version'").all();
  expect(l).toHaveLength(41);
});

test("the stats page needs the token", async function run() {
  expect((await stats(null)).status).toBe(401);
  expect((await stats("wrong")).status).toBe(401);
  expect((await stats(TOKEN)).status).toBe(200);
  env.STATS_TOKEN = "short";
  expect((await stats("short")).status).toBe(404);
});

test("groups under five stay hidden and returning people are shown", async function run() {
  const old = new Date("2027-02-03T12:00:00Z");
  for (let k = 0; k < 9; k += 1) await send(JSON.stringify(GOOD), old);
  for (let k = 0; k < 6; k += 1) await send(JSON.stringify(GOOD));
  for (let k = 0; k < 3; k += 1) await send(JSON.stringify({ ...GOOD, system: "android" }));
  const t = await (await stats(TOKEN)).text();
  expect(t).toContain("9 active this week");
  expect(t).toContain("<td>windows</td><td>6</td>");
  expect(t).not.toContain("<td>android</td>");
  expect(t).toContain("Smaller groups together</td><td>under 5");
  expect(t).toContain("<td>2027-02-01</td><td>0</td><td>9</td><td></td>");
  expect(t).toContain("<td>2027-02-01</td><td>9</td><td>9</td>");
});

test("other addresses do not exist", async function run() {
  for (const p of ["/", "/count", "/stats/x"]) {
    expect((await answer(new Request(`https://c.example${p}`), env, NOW)).status).toBe(404);
  }
});
