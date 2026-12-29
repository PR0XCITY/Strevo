import type { GoalView } from "../api";
import styles from "./GoalList.module.css";

function renderGoal(g: GoalView, i: number) {
  return (
    <div key={`${g.name}-${i}`} className={styles.goal}>
      <span title={g.name}>{g.name}</span>
      <b>{g.value}</b>
    </div>
  );
}

const NONE = [{ name: "No goals yet", value: "Use + Add" }];

export function GoalList({ goals, isRoomy = false }: { goals: GoalView[]; isRoomy?: boolean }) {
  return (
    <div className={isRoomy ? styles.roomy : ""}>
      {(goals.length ? goals : NONE).map(renderGoal)}
    </div>
  );
}
