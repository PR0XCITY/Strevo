import type { CSSProperties } from "react";
import styles from "./Bottle.module.css";

const MIST = [
  [-74, -30],
  [-58, -56],
  [-36, -74],
  [-12, -84],
  [14, -84],
  [38, -72],
  [60, -54],
  [76, -28],
] as const;

interface Props {
  size: "today" | "setup" | "rounded" | "round" | "square" | "mini" | "tiny" | "nudge" | "focus";
  tint?: "glassy" | "picked" | "blue" | "orange" | "silver";
  percent: number;
  label: string;
  text?: string;
  poured?: number;
  total?: number;
  drops?: number;
  parties?: number;
  isLifted?: boolean;
}

function renderDot(m: (typeof MIST)[number], i: number) {
  const s = { "--x": `${m[0]}px`, "--y": `${m[1]}px`, "--late": `${0.05 + (i % 4) * 0.1}s` };
  return <span key={i} style={s as CSSProperties} />;
}

export function Bottle({
  size,
  tint = "glassy",
  percent,
  label,
  text,
  poured,
  total,
  drops = 0,
  parties = 0,
  isLifted = false,
}: Props) {
  const c = [styles.bottle, styles[size], styles[tint], isLifted ? styles.lifted : ""];
  const l = [styles.liquid, percent > 0 || size === "focus" ? "" : styles.empty];
  return (
    <div className={c.join(" ")} role="img" aria-label={label}>
      {parties > 0 && (
        <div key={parties} className={styles.mist}>
          {MIST.map(renderDot)}
        </div>
      )}
      <div className={styles.cap} />
      <div className={styles.neck} />
      <div className={styles.glass}>
        <div className={styles.inside}>
          <div className={l.join(" ")} style={{ height: `${percent}%` }}>
            {size !== "mini" && size !== "tiny" && size !== "nudge" && (
              <svg className={styles.wave} viewBox="0 0 240 16" preserveAspectRatio="none">
                <path
                  d="M0 8 Q30 -2 60 8 T120 8 T180 8 T240 8 V16 H0Z"
                  fill="currentColor"
                />
              </svg>
            )}
          </div>
          {drops > 0 && <span key={drops} className={styles.drop} />}
          {text && <div className={styles.text}>{text}</div>}
          {total !== undefined && (
            <div className={styles.label}>
              <span
                key={drops}
                className={`${styles.number} ${drops > 0 ? styles.bump : ""}`}
              >
                {poured}
              </span>
              <span>of {total} ml</span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
