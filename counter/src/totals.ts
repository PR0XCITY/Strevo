import type { Row } from "./message";

const MOST_VERSIONS = 40;

interface Statement {
  bind(...v: unknown[]): Statement;
  first<T>(): Promise<T | null>;
  all<T>(): Promise<{ results: T[] }>;
}

export interface Database {
  prepare(q: string): Statement;
  batch(l: Statement[]): Promise<unknown>;
}

export interface Total {
  week: string;
  kind: string;
  name: string;
  n: number;
}

const ADD = `INSERT INTO total (week, kind, name, n) VALUES (?1, ?2, ?3, 1)
ON CONFLICT (week, kind, name) DO UPDATE SET n = n + 1`;
const OTHER_VERSIONS = "SELECT COUNT(*) AS n FROM total WHERE week = ?1 AND kind = 'version' AND name <> ?2";

export async function addToTotals(d: Database, week: string, rows: Row[]) {
  const l: Statement[] = [];
  for (const [kind, name] of rows) {
    let s = name;
    if (kind === "version") {
      const c = await d.prepare(OTHER_VERSIONS).bind(week, name).first<{ n: number }>();
      if ((c?.n ?? 0) >= MOST_VERSIONS) s = "other";
    }
    l.push(d.prepare(ADD).bind(week, kind, s));
  }
  await d.batch(l);
}

export async function readTotals(d: Database) {
  return (await d.prepare("SELECT week, kind, name, n FROM total").all<Total>()).results;
}
