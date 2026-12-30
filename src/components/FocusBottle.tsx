import type { CSSProperties } from "react";
import { SHAPES, surfaceOf } from "../shapes";
import { Bottle } from "./Bottle";
import styles from "./FocusBottle.module.css";

const SCALE = 2.3;

function renderSign(c: string, i: number) {
  return (
    <span key={i} className={c === ":" ? styles.colon : styles.digit}>
      {c}
    </span>
  );
}

function Face({ text, line, className = "" }: { text: string; line: string; className?: string }) {
  return (
    <div className={`${styles.face} ${className}`} aria-hidden="true">
      <div className={styles.time}>{[...text].map(renderSign)}</div>
      <div className={styles.line}>{line}</div>
    </div>
  );
}

interface Props {
  percent: number;
  text: string;
  line: string;
  isWaving?: boolean;
}

export function FocusBottle({ percent, text, line, isWaving = false }: Props) {
  const top = percent > 0 ? (surfaceOf(SHAPES.round, percent) / SHAPES.round.height) * 100 : 100;
  return (
    <div
      className={styles.bottle}
      style={{ "--surface": `${top}%` } as CSSProperties}
      role="timer"
      aria-label={text}
    >
      <Bottle shape="round" scale={SCALE} percent={percent} isLit isWaving={isWaving} />
      <Face text={text} line={line} />
      <Face text={text} line={line} className={styles.wet} />
    </div>
  );
}
