import { readMessage, readWeek } from "./message";
import { showStats } from "./stats";
import { addToTotals, readTotals, type Database } from "./totals";

const MOST_BYTES = 1024;
const LEAST_TOKEN = 32;

export interface Env {
  DB: Database;
  LIMIT: { limit(o: { key: string }): Promise<{ success: boolean }> };
  STATS_TOKEN?: string;
}

function reply(status: number, headers: Record<string, string> = {}) {
  return new Response(null, { status, headers });
}

async function readSmallBody(r: Request) {
  const s = r.body?.getReader();
  if (!s) return "";
  const d = new TextDecoder();
  let n = 0;
  let t = "";
  for (;;) {
    const { done, value } = await s.read();
    if (done) return t + d.decode();
    n += value.byteLength;
    if (n > MOST_BYTES) {
      await s.cancel();
      return null;
    }
    t += d.decode(value, { stream: true });
  }
}

async function count(r: Request, e: Env, now: Date) {
  const key = r.headers.get("CF-Connecting-IP") ?? "none";
  if (!(await e.LIMIT.limit({ key })).success) return reply(429);
  const t = await readSmallBody(r);
  if (t === null) return reply(413);
  const m = readMessage(t, now);
  if (!m) return reply(400);
  await addToTotals(e.DB, readWeek(now), m);
  return reply(204);
}

async function hash(s: string) {
  return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s)));
}

async function isSame(a: string, b: string) {
  const [x, y] = await Promise.all([hash(a), hash(b)]);
  let d = 0;
  for (const [i, v] of x.entries()) d |= v ^ (y[i] ?? 0);
  return d === 0;
}

function readPassword(r: Request) {
  const h = r.headers.get("Authorization") ?? "";
  if (!h.startsWith("Basic ")) return "";
  try {
    const s = atob(h.slice(6));
    return s.slice(s.indexOf(":") + 1);
  } catch {
    return "";
  }
}

async function stats(r: Request, e: Env, now: Date) {
  const token = e.STATS_TOKEN ?? "";
  if (token.length < LEAST_TOKEN) return reply(404);
  const key = `stats ${r.headers.get("CF-Connecting-IP") ?? "none"}`;
  if (!(await e.LIMIT.limit({ key })).success) return reply(429);
  if (!(await isSame(readPassword(r), token))) {
    return reply(401, { "WWW-Authenticate": 'Basic realm="Strevo", charset="UTF-8"' });
  }
  return new Response(showStats(await readTotals(e.DB), readWeek(now)), {
    headers: {
      "Content-Type": "text/html; charset=utf-8",
      "Content-Security-Policy": "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'",
      "Cache-Control": "no-store",
      "Referrer-Policy": "no-referrer",
      "X-Content-Type-Options": "nosniff",
    },
  });
}

export async function answer(r: Request, e: Env, now: Date) {
  const { pathname } = new URL(r.url);
  if (pathname === "/count" && r.method === "POST") return count(r, e, now);
  if (pathname === "/stats" && r.method === "GET") return stats(r, e, now);
  return reply(404);
}

export default {
  fetch(r: Request, e: Env) {
    return answer(r, e, new Date());
  },
};
