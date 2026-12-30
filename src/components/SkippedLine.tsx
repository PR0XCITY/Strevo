import { bringBackTask, type SkippedView } from "../api";
import { useDesk } from "../desk";
import styles from "./SkippedLine.module.css";

function SkippedName({ task: t }: { task: SkippedView }) {
  const { view, act } = useDesk();
  function bringBack() {
    void act(bringBackTask(view.day.date, t.id));
  }
  return (
    <span className={styles.item}>
      <span className={styles.name}>{t.name}</span>
      {view.plan.canBringBack && (
        <button className={styles.back} aria-label={`Bring back ${t.name}`} onClick={bringBack}>
          Bring back
        </button>
      )}
    </span>
  );
}

function renderName(t: SkippedView) {
  return <SkippedName key={t.id} task={t} />;
}

export function SkippedLine() {
  const { view } = useDesk();
  const p = view.plan;
  if (!p.skipped.length) return null;
  return (
    <div className={styles.line}>
      <span>Skipped</span>
      {p.skipped.map(renderName)}
      {p.skipNote && <span>{p.skipNote}</span>}
    </div>
  );
}
