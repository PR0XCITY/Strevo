import type { Section, SectionLine } from "../api";
import styles from "./DateSections.module.css";

function renderLine(l: SectionLine, i: number) {
  return (
    <div key={i} className={styles.line}>
      <span>{l.when}</span>
      <span>{l.what}</span>
    </div>
  );
}

function renderSection(s: Section, i: number) {
  return (
    <section key={i} className={styles.section}>
      <b>{s.title}</b>
      <div>{s.lines.map(renderLine)}</div>
    </section>
  );
}

export function DateSections({ sections }: { sections: Section[] }) {
  return <div>{sections.map(renderSection)}</div>;
}
