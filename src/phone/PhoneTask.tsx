import type { MouseEvent } from "react";
import type { TaskView } from "../api";
import { Bottle } from "../components/Bottle";
import { RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import type { ShapeName } from "../shapes";
import styles from "./PhoneToday.module.css";

interface Props {
  task: TaskView;
  shape: ShapeName;
  scale: number;
}

export function PhoneTask({ task: t, shape, scale }: Props) {
  const { view, pour, hold, drops, dropTask } = useDesk();
  const d = view.day;
  const isNext = d.isOpen && t.id === d.nextTask?.id;
  const isPoured = t.value === 1;

  function flip() {
    if (d.isOpen) pour(t, isPoured ? 0 : 1);
  }

  function press(e: MouseEvent) {
    e.preventDefault();
    hold(t);
  }

  const tone = isNext ? styles.nextName : isPoured ? styles.poured : "";
  const about = !isPoured && t.detail ? `${t.detail}, ${t.status}` : t.status;
  return (
    <button
      className={styles.slot}
      aria-label={`${t.name}, ${about}`}
      aria-pressed={t.value === 0.5 ? "mixed" : isPoured}
      aria-description="Hold for more"
      onClick={flip}
      onContextMenu={press}
    >
      <Stand isLit={isNext}>
        <Bottle
          shape={shape}
          scale={scale}
          percent={t.value * 100}
          isLit={isNext}
          isWaving={isNext}
          drops={t.id === dropTask ? drops : 0}
        />
      </Stand>
      <RackLabel>
        <span className={`${styles.name} ${tone}`}>
          {t.name}
          {t.isNew && <span className={styles.new}> New</span>}
        </span>
        <span className={styles.detail}>{about}</span>
      </RackLabel>
    </button>
  );
}
