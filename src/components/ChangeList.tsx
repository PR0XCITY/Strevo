import type { FoodChange } from "../api";
import styles from "./ChangeList.module.css";

const WORDS = { new: "New", changed: "", removed: "Removed" };

function renderPart(p: FoodChange["parts"][number], k: number) {
  return (
    <span key={k} className={styles.part}>
      {p.label && <span>{p.label}</span>}
      <s>{p.old}</s>
      <i>to</i>
      <b>{p.new}</b>
    </span>
  );
}

function renderChange(c: FoodChange, k: number) {
  return (
    <li key={k} className={styles.change}>
      <b>{c.name}</b>
      {WORDS[c.kind] && <em className={styles[c.kind]}>{WORDS[c.kind]}</em>}
      {c.detail && <span className={styles.detail}>{c.detail}</span>}
      {c.parts.map(renderPart)}
    </li>
  );
}

export function ChangeList({ changes }: { changes: FoodChange[] }) {
  const groups = new Map<string, FoodChange[]>();
  for (const c of changes) groups.set(c.group, [...(groups.get(c.group) ?? []), c]);

  function renderGroup([name, l]: [string, FoodChange[]]) {
    return (
      <div key={name}>
        <h2>{name}</h2>
        <ul className={styles.list}>{l.map(renderChange)}</ul>
      </div>
    );
  }

  return <>{[...groups].map(renderGroup)}</>;
}
