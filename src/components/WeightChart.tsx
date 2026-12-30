import { useState, type CSSProperties, type PointerEvent } from "react";
import type { ChartPoint, ChartView } from "../api";
import styles from "./WeightChart.module.css";

const WIDTH = 300;
const HEIGHT = 78;
const SIDE = 8;

function across(x: number) {
  return SIDE + x * (WIDTH - 2 * SIDE);
}

function down(y: number) {
  return SIDE + y * (HEIGHT - 2 * SIDE);
}

function place(x: number, y: number) {
  return `${across(x).toFixed(1)},${down(y).toFixed(1)}`;
}

function placePoint(p: ChartPoint) {
  return place(p.x, p.y);
}

function placeCorner([x, y]: [number, number]) {
  return place(x, y);
}

export function WeightChart({ chart, label }: { chart: ChartView; label: string }) {
  const [near, setNear] = useState<ChartPoint | null>(null);
  const last = chart.points.at(-1);
  const shown = near ?? last;
  if (!shown) return null;

  function look(e: PointerEvent<HTMLElement>) {
    const r = e.currentTarget.getBoundingClientRect();
    const x = ((e.clientX - r.left) / r.width) * WIDTH;
    let b = chart.points[0];
    for (const p of chart.points) {
      if (b && Math.abs(across(p.x) - x) < Math.abs(across(b.x) - x)) b = p;
    }
    setNear(b ?? null);
  }

  function leave() {
    setNear(null);
  }

  const spot = {
    "--x": `${(across(shown.x) / WIDTH) * 100}%`,
    "--y": `${(down(shown.y) / HEIGHT) * 100}%`,
    "--shift": `${shown.x * -100}%`,
  };
  return (
    <div
      className={styles.chart}
      onPointerDown={look}
      onPointerMove={look}
      onPointerLeave={leave}
      onPointerCancel={leave}
    >
      <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} role="img" aria-label={label}>
        {chart.goal.length > 0 && (
          <polyline className={styles.goal} points={chart.goal.map(placeCorner).join(" ")} />
        )}
        <polyline className={styles.line} points={chart.points.map(placePoint).join(" ")} />
        <circle className={styles.dot} cx={across(shown.x)} cy={down(shown.y)} r="4" />
      </svg>
      {near && (
        <span className={styles.tip} style={spot as CSSProperties}>
          {near.text}, {near.label}
        </span>
      )}
    </div>
  );
}
