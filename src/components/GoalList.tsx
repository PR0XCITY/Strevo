import type { GoalView } from "../api";
import styles from "./GoalList.module.css";

const COUNTED = /^(\d+) of (\d+)$/;

function percentOf(value: string) {
  const m = COUNTED.exec(value);
  const n = Number(m?.[2]);
  return n > 0 ? Math.min(100, (Number(m?.[1]) / n) * 100) : null;
}

function renderGoal(g: GoalView, i: number) {
  const p = percentOf(g.value);
  return (
    <div key={`${g.name}-${i}`} className={styles.goal}>
      <span title={g.name}>{g.name}</span>
      <b>{g.value}</b>
      {p !== null && (
        <div className={styles.bar}>
          <i style={{ width: `${p}%` }} />
        </div>
      )}
    </div>
  );
}

const NONE = [{ name: "No goals yet", value: "" }];

export function GoalList({ goals }: { goals: GoalView[] }) {
  return <div>{(goals.length ? goals : NONE).map(renderGoal)}</div>;
}
