import { useId } from "react";
import type { TaskView } from "../api";
import styles from "./TaskRow.module.css";

interface Props {
  task: TaskView;
  isOpen: boolean;
  freshIndex: number | null;
  onPour: (t: TaskView, v: TaskView["value"]) => void;
}

const FILLS = { 0: "M0 24h18v0H0Z", 0.5: "M0 14h18v10H0Z", 1: "M0 0h18v24H0Z" };
const DROP = "M9 1 C9 1 17 11 17 16 A8 7 0 0 1 1 16 C1 11 9 1 9 1Z";

export function TaskRow({ task: t, isOpen, freshIndex, onPour }: Props) {
  function toggle() {
    onPour(t, t.value === 1 ? 0 : 1);
  }
  const isFresh = freshIndex !== null;
  const clip = useId();
  return (
    <button
      className={`${styles.row} ${isFresh ? styles.fresh : ""}`}
      style={isFresh ? { animationDelay: `${freshIndex * 40}ms` } : undefined}
      aria-pressed={t.value === 0.5 ? "mixed" : t.value === 1}
      disabled={!isOpen}
      onClick={toggle}
    >
      <svg
        className={`${styles.drop} ${t.value === 1 ? styles.poured : ""}`}
        width="18"
        height="24"
        viewBox="0 0 18 24"
        aria-hidden="true"
      >
        <clipPath id={clip}>
          <path d={FILLS[t.value]} />
        </clipPath>
        <path d={DROP} fill="var(--liquid)" clipPath={`url(#${clip})`} />
        <path d={DROP} fill="none" stroke="currentColor" strokeWidth="1.6" />
      </svg>
      <span className={styles.text}>
        <span className={styles.name}>
          {t.name} {t.isNew && <span className={styles.tag}>New</span>}
        </span>
        {t.detail && <span className={styles.detail}>{t.detail}</span>}
      </span>
      <span className={styles.status}>{t.status}</span>
    </button>
  );
}
