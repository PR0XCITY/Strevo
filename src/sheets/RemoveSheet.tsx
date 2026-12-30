import { setTaskState, type TaskForm } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function RemoveSheet({ form: f }: { form: TaskForm }) {
  const { view, act, close, say } = useDesk();
  const date = view.day.date;

  function undo() {
    void act(setTaskState(date, f.key, "on"));
  }

  async function remove() {
    if (!(await act(setTaskState(date, f.key, "removed")))) return;
    close();
    say(`Removed: ${f.title}`, undo);
  }

  return (
    <Sheet title="Remove from my plan?" closeLabel="Cancel" width={480} onClose={close}>
      <p>{f.removal}</p>
      <div className={styles.buttons}>
        <Button kind="primary" onClick={remove}>
          Remove it
        </Button>
        <Button data-first onClick={close}>
          Keep it
        </Button>
      </div>
    </Sheet>
  );
}
