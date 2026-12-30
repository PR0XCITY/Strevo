import type { TaskView, View } from "./api";

export interface Shape {
  width: number;
  height: number;
  corner: number;
  capWidth: number;
  capHeight: number;
}

export const SHAPES = {
  rounded: { width: 92, height: 140, corner: 26, capWidth: 30, capHeight: 26 },
  round: { width: 108, height: 130, corner: 54, capWidth: 30, capHeight: 24 },
  tall: { width: 74, height: 168, corner: 14, capWidth: 32, capHeight: 30 },
  squat: { width: 104, height: 118, corner: 18, capWidth: 46, capHeight: 20 },
  oval: { width: 84, height: 146, corner: 34, capWidth: 26, capHeight: 28 },
  small: { width: 80, height: 112, corner: 22, capWidth: 34, capHeight: 20 },
  flask: { width: 88, height: 150, corner: 8, capWidth: 24, capHeight: 34 },
} satisfies Record<string, Shape>;

export type ShapeName = keyof typeof SHAPES;

export const REWARD_SHAPES = { day: "rounded", week: "round", month: "tall" } as const;

const HABIT_SHAPES: ShapeName[] = ["rounded", "round", "tall", "squat", "small"];
const SESSION_SHAPES: ShapeName[] = ["tall", "oval", "squat", "rounded", "round"];
const DEADLINE = /^dl/;
const WORKOUT = "wrk";

const NECK = 10;
const WALL = 7;
const AIR = 9;
const LIFT = 14;
const SHINE_GAP = 4;

export function shapeAt(l: ShapeName[], k: number): ShapeName {
  return l[k % l.length] ?? "rounded";
}

export function pickShape(t: Pick<TaskView, "id">, p: View["plan"]): ShapeName {
  const key = p.menus[t.id]?.form?.key ?? t.id;
  function isSame(h: { form: { key: string } }) {
    return h.form.key === key;
  }
  const k = p.habits.findIndex(isSame);
  if (k >= 0) return shapeAt(HABIT_SHAPES, k);
  if (t.id === WORKOUT) return "oval";
  return DEADLINE.test(t.id) ? "flask" : "rounded";
}

export function pickSessionShapes(l: { name: string; isRest: boolean }[]): ShapeName[] {
  const seen: string[] = [];
  const r: ShapeName[] = [];
  for (const s of l) {
    if (!s.isRest && !seen.includes(s.name)) seen.push(s.name);
    r.push(s.isRest ? "small" : shapeAt(SESSION_SHAPES, seen.indexOf(s.name)));
  }
  return r;
}

export function measureShelf(l: ShapeName[], scale: number, isLifted = false) {
  let h = 0;
  for (const n of l) h = Math.max(h, SHAPES[n].height);
  return ((h || SHAPES.rounded.height) + (isLifted ? LIFT : 0)) * scale;
}

export function glassOf(s: Shape) {
  const top = s.capHeight + NECK;
  return { top, height: s.height - top };
}

export function insideOf(s: Shape) {
  const g = glassOf(s);
  return {
    x: WALL,
    top: g.top + WALL,
    width: s.width - WALL * 2,
    height: g.height - WALL * 2,
    corner: Math.max(3, s.corner - WALL),
  };
}

export function shineOf(s: Shape) {
  const g = glassOf(s);
  const x = SHINE_GAP;
  const y = g.top + SHINE_GAP;
  const rx = Math.min(s.corner, s.width / 2) - SHINE_GAP;
  const ry = Math.min(s.corner, g.height / 2) - SHINE_GAP;
  const tail = s.width * 0.12;
  return {
    x,
    y,
    rx,
    ry,
    right: Math.min(s.width / 2, x + rx + tail),
    bottom: Math.min(g.top + g.height / 2, y + ry + tail),
  };
}

export function surfaceOf(s: Shape, percent: number) {
  const n = insideOf(s);
  return n.top + n.height - ((n.height - AIR) * Math.min(100, Math.max(0, percent))) / 100;
}
