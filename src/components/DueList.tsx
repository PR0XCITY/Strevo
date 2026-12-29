import { useState } from "react";
import type { DueView } from "../api";
import { useDesk } from "../desk";
import styles from "./DueList.module.css";

const SHOWN = 3;

function DueRow({ due: q }: { due: DueView }) {
  const { editDue } = useDesk();
  function edit() {
    editDue(q);
  }
  return (
    <button className={styles.row} title={q.logged} onClick={edit}>
      <span className={styles.text}>
        <b>{q.name}</b>
        <span className={styles[q.tone]}>{q.when}</span>
      </span>
      <span className={styles.left}>
        {q.left}
        {q.short && <span className={styles.late}>{q.short}</span>}
      </span>
    </button>
  );
}

function renderDue(q: DueView) {
  return <DueRow key={q.id} due={q} />;
}

export function DueList() {
  const { view } = useDesk();
  const [isAll, setAll] = useState(false);
  const l = view.day.due;
  const n = l.length - SHOWN;

  function showAll() {
    setAll(true);
  }

  return (
    <section>
      <h2>Still due</h2>
      {(isAll ? l : l.slice(0, SHOWN)).map(renderDue)}
      {!l.length && (
        <div className={styles.muted}>Nothing hanging over you. Add one with + Add.</div>
      )}
      {n > 0 && !isAll ? (
        <button className={styles.more} onClick={showAll}>
          and {n} more
        </button>
      ) : (
        l.length > 0 && (
          <div className={styles.note}>Strevo reminds you every day until these are done.</div>
        )
      )}
    </section>
  );
}
