import type { YearDay, YearView } from "../api";
import styles from "./YearStrip.module.css";

const MARKS = { none: "", paper: ", paper", deadline: ", marked date" };

function renderPad(_: unknown, i: number) {
  return <span key={`pad-${i}`} />;
}

function renderDay(d: YearDay) {
  const c = [
    styles.box,
    d.mark === "none" ? "" : styles[d.mark],
    d.isPicked ? styles.picked : "",
  ];
  return (
    <span key={d.label} className={c.join(" ")} title={`${d.label}, ${d.percent}%${MARKS[d.mark]}`}>
      {d.percent > 0 && <i style={{ height: `${d.percent}%` }} />}
    </span>
  );
}

function isWet(d: YearDay) {
  return d.percent > 0;
}

function splitTitle(s: string) {
  const m = /^(\d+),? (.+)$/.exec(s);
  return m ? [`Your ${m[1]}`, m[2]] : [s, ""];
}

export function YearStrip({ year }: { year: YearView }) {
  const n = year.days.filter(isWet).length;
  const [title, rest] = splitTitle(year.title);
  return (
    <div className={styles.strip}>
      <div className={styles.top}>
        <h2>{title}</h2>
        <span>{rest}</span>
      </div>
      <div className={styles.grid} role="img" aria-label={`${n} days with a pour this year`}>
        {Array.from({ length: year.pad }, renderPad)}
        {year.days.map(renderDay)}
      </div>
    </div>
  );
}
