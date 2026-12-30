import { useState, type CSSProperties, type MouseEvent } from "react";
import type { TaskView } from "../api";
import type { ShapeName } from "../shapes";
import { Bottle } from "./Bottle";
import { Icon } from "./Icon";
import { Dots, Menu, spotOf, type MenuItem, type MenuSpot } from "./Menu";
import { RackLabel, Stand } from "./Rack";
import styles from "./TaskBottle.module.css";

interface Props {
  task: TaskView;
  shape: ShapeName;
  scale: number;
  isNext: boolean;
  isOpen: boolean;
  freshIndex: number | null;
  drops: number;
  items: MenuItem[];
  onPour: (t: TaskView, v: TaskView["value"]) => void;
  onFocus: (t: TaskView) => void;
}

function listParts(l: string[]) {
  return l.filter(Boolean).join(", ");
}

export function TaskBottle({
  task: t,
  shape,
  scale,
  isNext,
  isOpen,
  freshIndex,
  drops,
  items,
  onPour,
  onFocus,
}: Props) {
  const [spot, setSpot] = useState<MenuSpot | null>(null);
  const isPoured = t.value === 1;
  const isHalf = t.value === 0.5;
  const isFresh = freshIndex !== null;

  function toggle() {
    onPour(t, isPoured ? 0 : 1);
  }

  function toggleHalf() {
    onPour(t, isHalf ? 0 : 0.5);
  }

  function focus() {
    onFocus(t);
  }

  function openHere(e: MouseEvent<HTMLElement>) {
    if (!items.length) return;
    e.preventDefault();
    setSpot(spotOf(e));
  }

  function closeMenu() {
    setSpot(null);
  }

  return (
    <div
      className={`${styles.slot} ${isFresh ? styles.fresh : ""} ${spot ? styles.held : ""}`}
      style={isFresh ? ({ "--late": `${freshIndex * 40}ms` } as CSSProperties) : undefined}
      onContextMenu={openHere}
    >
      <button
        type="button"
        className={styles.main}
        aria-label={listParts([t.name, t.isNew ? "new" : "", t.detail, t.status])}
        aria-pressed={isHalf ? "mixed" : isPoured}
        disabled={!isOpen}
        title={listParts([t.name, t.detail])}
        onClick={toggle}
      >
        <Stand isLit={isNext}>
          <Bottle
            shape={shape}
            scale={scale}
            percent={t.value * 100}
            isLit={isNext}
            isWaving={isNext}
            drops={drops}
          />
        </Stand>
        <RackLabel>
        <span
          className={`${styles.name} ${isNext ? styles.next : ""} ${isPoured ? styles.poured : ""}`}
        >
          {t.name}
          {t.isNew && <span className={styles.new}> New</span>}
        </span>
        <span className={styles.detail}>
          {!isPoured && t.detail && <span className={styles.about}>{t.detail}</span>}
          <span>
            {!isPoured && t.detail && ", "}
            {t.status}
          </span>
        </span>
        </RackLabel>
      </button>
      <div className={styles.actions}>
        {isOpen && (
          <button
            type="button"
            className={styles.half}
            aria-label={`Half of ${t.name}`}
            aria-pressed={isHalf}
            onClick={toggleHalf}
          >
            Half
          </button>
        )}
        {t.focus && (
          <button
            type="button"
            className={styles.round}
            aria-label={`Start a timer for ${t.name}`}
            title="Start a timer"
            onClick={focus}
          >
            <Icon name="timer" />
          </button>
        )}
        {items.length > 0 && <Dots name={t.name} className={styles.round} onOpen={setSpot} />}
      </div>
      {spot && <Menu label={t.name} spot={spot} items={items} onClose={closeMenu} />}
    </div>
  );
}
