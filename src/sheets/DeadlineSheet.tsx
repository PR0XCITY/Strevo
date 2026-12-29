import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import {
  closeDeadline,
  deleteDeadline,
  saveDeadline,
  type DeadlineDraft,
  type DueView,
} from "../api";
import { Button } from "../components/Button";
import { DeadlineFields } from "../components/DeadlineFields";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function DeadlineSheet({ due: q }: { due: DueView }) {
  const { view, act, close, say } = useDesk();
  const [isSure, setSure] = useState(false);
  const [draft, setDraft] = useState<DeadlineDraft>({
    id: q.id,
    kind: q.kind,
    name: q.title,
    due: q.due,
    minutes: q.minutes,
  });
  const date = view.day.date;

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft({ ...draft, name: e.target.value });
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (await act(saveDeadline(date, draft))) close();
  }

  function reopen() {
    void act(closeDeadline(date, q.id, false));
  }

  async function finish() {
    if (!(await act(closeDeadline(date, q.id, true)))) return;
    close();
    say(`Done: ${q.name}`, reopen);
  }

  async function remove() {
    if (!isSure) {
      setSure(true);
      return;
    }
    if (await act(deleteDeadline(date, q.id))) close();
  }

  return (
    <Sheet title="Edit deadline" closeLabel="Cancel" onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <span className={styles.muted}>{q.logged}</span>
        <input
          data-first
          className={styles.name}
          aria-label="Name"
          maxLength={200}
          value={draft.name}
          onChange={type}
        />
        <DeadlineFields draft={draft} onChange={setDraft} />
        <Button kind="primary" size="large" type="submit" disabled={!draft.name.trim()}>
          Save
        </Button>
        <div className={styles.buttons}>
          <Button kind="blue" onClick={finish}>
            It is done
          </Button>
          <Button onClick={remove}>{isSure ? "Yes, delete it" : "Delete"}</Button>
        </div>
      </form>
    </Sheet>
  );
}
