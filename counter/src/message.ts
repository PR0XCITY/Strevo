const SYSTEMS = ["windows", "android", "macos", "linux"];
const PARTS = ["deadlines", "focus", "sync", "pack"] as const;
const KEYS = ["version", "system", "installed", "days", ...PARTS];
const VERSION = /^\d{1,3}\.\d{1,3}\.\d{1,3}$/;
const DATE = /^\d{4}-\d{2}-\d{2}$/;
const FIRST_WEEK = "2026-12-28";
const DAY_MS = 86400000;

export type Row = [kind: string, name: string];

export function shiftWeek(week: string, n: number) {
  return new Date(Date.parse(week) + n * 7 * DAY_MS).toISOString().slice(0, 10);
}

export function readWeek(now: Date) {
  const back = (now.getUTCDay() + 6) % 7;
  return new Date(now.getTime() - back * DAY_MS).toISOString().slice(0, 10);
}

function isWeek(s: unknown, now: Date): s is string {
  if (typeof s !== "string" || !DATE.test(s)) return false;
  const t = new Date(s);
  if (Number.isNaN(t.getTime()) || t.toISOString().slice(0, 10) !== s) return false;
  return t.getUTCDay() === 1 && s >= FIRST_WEEK && s <= shiftWeek(readWeek(now), 1);
}

function parse(t: string): unknown {
  try {
    return JSON.parse(t);
  } catch {
    return null;
  }
}

export function readMessage(t: string, now: Date): Row[] | null {
  const v = parse(t);
  if (typeof v !== "object" || v === null || Array.isArray(v)) return null;
  const m = v as Record<string, unknown>;
  if (Object.keys(m).sort().join() !== [...KEYS].sort().join()) return null;
  const { version, system, installed, days } = m;
  if (typeof version !== "string" || !VERSION.test(version)) return null;
  if (typeof system !== "string" || !SYSTEMS.includes(system)) return null;
  if (!isWeek(installed, now)) return null;
  if (typeof days !== "number" || !Number.isInteger(days) || days < 0 || days > 7) return null;
  const rows: Row[] = [
    ["all", ""],
    ["version", version],
    ["system", system],
    ["installed", installed],
    ["days", `${days}`],
  ];
  for (const p of PARTS) {
    if (typeof m[p] !== "boolean") return null;
    if (m[p]) rows.push(["uses", p]);
  }
  return rows;
}
