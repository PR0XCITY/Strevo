import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { editTask, type TaskEdit, type TaskForm } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { Stepper } from "../components/Stepper";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

const LEAST = 5;

export function TaskSheet({ form: f, onDone }: { form: TaskForm; onDone: () => void }) {
  const { view, act } = useDesk();
  const [name, setName] = useState(f.name);
  const [detail, setDetail] = useState(f.detail);
  const [ml, setMl] = useState(f.ml);
  const [minutes, setMinutes] = useState(f.minutes);

  function typeName(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function typeDetail(e: ChangeEvent<HTMLInputElement>) {
    setDetail(e.target.value);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    const x: TaskEdit = {
      name: name === f.name ? null : name,
      detail: detail === f.detail ? null : detail,
      ml: ml === f.ml ? null : ml,
      minutes: minutes === f.minutes ? null : minutes,
    };
    if (await act(editTask(view.day.date, f.key, x))) onDone();
  }

  return (
    <Sheet title="Edit task" closeLabel="Cancel" onClose={onDone}>
      <form className={styles.form} onSubmit={save}>
        <div className={styles.group}>
          <input
            data-first
            className={styles.name}
            aria-label="Name"
            placeholder="Give it a name"
            maxLength={200}
            value={name}
            onChange={typeName}
          />
          {f.tail && <span className={styles.muted}>Strevo adds "{f.tail}" after it.</span>}
        </div>
        <input
          aria-label="Detail"
          placeholder={f.writesDetail ? "Leave empty and Strevo writes this line" : "A short note"}
          maxLength={200}
          value={detail}
          onChange={typeDetail}
        />
        <div className={styles.amount}>
          <b>How much it pours</b>
          <Stepper
            what="ml"
            unit="ml"
            value={ml}
            least={LEAST}
            most={100}
            step={5}
            onChange={setMl}
          />
          <b>How long it takes</b>
          <Stepper
            what="minutes"
            unit="min"
            value={minutes}
            least={LEAST}
            most={600}
            step={5}
            onChange={setMinutes}
          />
        </div>
        <span className={styles.muted}>Counts from today on. Past days stay as they are.</span>
        <Button kind="primary" size="large" type="submit" disabled={!name.trim()}>
          Save
        </Button>
      </form>
    </Sheet>
  );
}
