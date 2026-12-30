import { bringBackTask, skipTask } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./TaskActions.module.css";

export function TaskActions() {
  const { view, held: t, act, pour, focusOn, say, editTask, removeTask, close } = useDesk();
  if (!t) return null;
  const d = view.day;
  const m = view.plan.menus[t.id];
  const f = m?.form;
  const isHalf = t.value === 0.5;

  function half() {
    if (t) pour(t, isHalf ? 0 : 0.5);
    close();
  }

  function focus() {
    if (t) focusOn(t);
    close();
  }

  async function skip() {
    if (!t || !(await act(skipTask(d.date, t.id)))) return;
    close();
    function undo() {
      if (t) void act(bringBackTask(d.date, t.id));
    }
    say(`Skipped: ${t.name}`, undo);
  }

  function edit() {
    if (f) editTask(f, null);
  }

  function remove() {
    if (f) removeTask(f);
  }

  return (
    <Sheet title={t.name} onClose={close}>
      <div className={styles.first}>
        {d.isOpen && <Button onClick={half}>{isHalf ? "Take the half back" : "Half"}</Button>}
        {t.focus && <Button onClick={focus}>Start a timer</Button>}
      </div>
      <div className={styles.list}>
        {m?.canSkip && (
          <button onClick={skip}>{d.date === view.today ? "Not today" : "Not this day"}</button>
        )}
        {f && <button onClick={edit}>Edit</button>}
        {f && <button onClick={remove}>Remove from my plan</button>}
      </div>
    </Sheet>
  );
}
