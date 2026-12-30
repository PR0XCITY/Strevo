import { useId, useState, type MouseEvent } from "react";
import type { TaskView } from "../api";
import { Dots, Menu, spotOf, type MenuItem, type MenuSpot } from "./Menu";
import styles from "./TaskRow.module.css";

interface Props {
  task: TaskView;
  isOpen: boolean;
  freshIndex: number | null;
  items: MenuItem[];
  onPour: (t: TaskView, v: TaskView["value"]) => void;
  onFocus: (t: TaskView) => void;
}

const FILLS = { 0: "M0 24h18v0H0Z", 0.5: "M0 14h18v10H0Z", 1: "M0 0h18v24H0Z" };
const DROP = "M9 1 C9 1 17 11 17 16 A8 7 0 0 1 1 16 C1 11 9 1 9 1Z";

export function TaskRow({ task: t, isOpen, freshIndex, items, onPour, onFocus }: Props) {
  function toggle() {
    onPour(t, t.value === 1 ? 0 : 1);
  }
  function focus() {
    onFocus(t);
  }
  const [spot, setSpot] = useState<MenuSpot | null>(null);

  function openHere(e: MouseEvent<HTMLElement>) {
    if (!items.length) return;
    e.preventDefault();
    setSpot(spotOf(e));
  }

  function closeMenu() {
    setSpot(null);
  }

  const isFresh = freshIndex !== null;
  const clip = useId();
  return (
    <div
      className={`${styles.row} ${isFresh ? styles.fresh : ""}`}
      style={isFresh ? { animationDelay: `${freshIndex * 40}ms` } : undefined}
      onContextMenu={openHere}
    >
      <button
        className={styles.main}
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
        {t.focus && <span className={styles.gap} />}
        <span className={styles.status}>{t.status}</span>
      </button>
      {t.focus && (
        <button
          className={styles.focus}
          aria-label={`Start a timer for ${t.name}`}
          title="Start a timer"
          onClick={focus}
        >
          <svg width="16" height="16" viewBox="0 0 16 16" aria-hidden="true">
            <path
              d="M8 5.5 V9 L10 10.5 M6 1 H10 M8 3 A6 6 0 1 1 7.99 3"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.3"
              strokeLinecap="round"
            />
          </svg>
        </button>
      )}
      {items.length > 0 && (
        <Dots
          name={t.name}
          className={`${styles.more} ${spot ? styles.held : ""}`}
          onOpen={setSpot}
        />
      )}
      {spot && <Menu label={t.name} spot={spot} items={items} onClose={closeMenu} />}
    </div>
  );
}
