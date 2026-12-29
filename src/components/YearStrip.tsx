import type { CSSProperties } from "react";
import type { YearDay, YearView } from "../api";
import styles from "./YearStrip.module.css";

function renderMonth(m: YearView["months"][number]) {
  return (
    <span key={m.name} style={{ "--column": m.column } as CSSProperties}>
      {m.name}
    </span>
  );
}

function renderPad(_: unknown, i: number) {
  return <span key={`pad-${i}`} />;
}

function renderDay(d: YearDay) {
  const c = [
    styles.box,
    d.mark === "none" ? "" : styles[d.mark],
    d.percent > 0 ? styles.wet : "",
    d.isPicked ? styles.picked : "",
  ];
  return (
    <span key={d.label} className={c.join(" ")} title={`${d.label}, ${d.percent}%`}>
      {d.percent > 0 && <i style={{ height: `${d.percent}%` }} />}
    </span>
  );
}

function isWet(d: YearDay) {
  return d.percent > 0;
}

export function YearStrip({ year }: { year: YearView }) {
  const n = year.days.filter(isWet).length;
  return (
    <div className={styles.strip}>
      <div className={styles.top}>
        <h2>{year.title}</h2>
        <span className={styles.hint}>Boxes fill as you pour. Orange is a deadline.</span>
      </div>
      <div className={styles.months} aria-hidden="true">
        {year.months.map(renderMonth)}
      </div>
      <div className={styles.grid} role="img" aria-label={`${n} days with a pour this year`}>
        {Array.from({ length: year.pad }, renderPad)}
        {year.days.map(renderDay)}
      </div>
    </div>
  );
}
