import { setTaskState, type HabitView, type TaskState } from "../api";
import { Button } from "../components/Button";
import { Chip } from "../components/Chip";
import { useDesk } from "../desk";
import styles from "./HabitList.module.css";

function HabitRow({ habit: h, isRemoved }: { habit: HabitView; isRemoved: boolean }) {
  const { view, act, editTask } = useDesk();

  function change(s: TaskState) {
    void act(setTaskState(view.day.date, h.form.key, s));
  }

  function flip() {
    change(h.isOn ? "off" : "on");
  }

  function bringBack() {
    change("on");
  }

  function edit() {
    editTask(h.form, "settings");
  }

  return (
    <div className={styles.row}>
      <span className={styles.text}>
        <b className={h.isOn ? "" : styles.quiet}>{h.name}</b>
        <span>{h.detail}</span>
      </span>
      {isRemoved ? (
        <Button size="small" aria-label={`Bring back ${h.name}`} onClick={bringBack}>
          Bring back
        </Button>
      ) : (
        <>
          <Button kind="plain" size="small" aria-label={`Edit ${h.name}`} onClick={edit}>
            Edit
          </Button>
          <div role="group" aria-label={h.name}>
            <Chip name={h.isOn ? "On" : "Off"} isOn={h.isOn} onPick={flip} />
          </div>
        </>
      )}
    </div>
  );
}

function renderHabit(h: HabitView) {
  return <HabitRow key={h.form.key} habit={h} isRemoved={false} />;
}

function renderRemoved(h: HabitView) {
  return <HabitRow key={h.form.key} habit={h} isRemoved />;
}

export function HabitList() {
  const { plan: p } = useDesk().view;
  if (!p.habits.length && !p.removed.length) return null;
  return (
    <section className={styles.list}>
      <b className={styles.title}>Your habits</b>
      {p.habits.map(renderHabit)}
      {p.removed.length > 0 && <span className={styles.removed}>Removed from your plan</span>}
      {p.removed.map(renderRemoved)}
    </section>
  );
}
