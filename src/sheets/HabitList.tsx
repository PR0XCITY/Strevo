import { useState } from "react";
import { setTaskState, type HabitView, type PlanView, type TaskState } from "../api";
import { Button } from "../components/Button";
import { Chip } from "../components/Chip";
import { useDesk, type SheetName } from "../desk";
import styles from "./HabitList.module.css";
import sheets from "./sheets.module.css";

interface RowProps {
  habit: HabitView;
  isRemoved: boolean;
  from: SheetName;
}

function HabitRow({ habit: h, isRemoved, from }: RowProps) {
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
    editTask(h.form, from);
  }

  return (
    <div className={styles.row}>
      <span className={styles.text}>
        <b className={h.isOn ? "" : styles.quiet}>{h.name}</b>
        <span>{h.detail}</span>
      </span>
      {isRemoved ? (
        <Button aria-label={`Bring back ${h.name}`} onClick={bringBack}>
          Bring back
        </Button>
      ) : (
        <>
          <Button kind="plain" aria-label={`Edit ${h.name}`} onClick={edit}>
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

export function HabitRows({ from }: { from: SheetName }) {
  const { view } = useDesk();
  const p = view.plan;

  function renderHabit(h: HabitView) {
    return <HabitRow key={h.form.key} habit={h} isRemoved={false} from={from} />;
  }

  function renderRemoved(h: HabitView) {
    return <HabitRow key={h.form.key} habit={h} isRemoved from={from} />;
  }

  return (
    <div className={styles.list}>
      {p.habits.map(renderHabit)}
      {p.removed.length > 0 && <span className={styles.removed}>Removed from your plan</span>}
      {p.removed.map(renderRemoved)}
    </div>
  );
}

export function countHabits(p: PlanView) {
  let n = 0;
  for (const h of p.habits) if (h.isOn) n += 1;
  return `${n} on, ${p.removed.length || "none"} removed.`;
}

export function HabitList() {
  const { view, formFrom } = useDesk();
  const p = view.plan;
  const [isOpen, setOpen] = useState(formFrom === "settings");
  if (!p.habits.length && !p.removed.length) return null;

  function flip() {
    setOpen(!isOpen);
  }

  return (
    <section>
      <div className={sheets.section}>
        <span>
          <b>Your habits</b>
          <span>{countHabits(p)}</span>
        </span>
        <Button
          kind="plain"
          aria-label={isOpen ? "Close your habits" : "Open your habits"}
          aria-expanded={isOpen}
          onClick={flip}
        >
          {isOpen ? "Close" : "Open"}
        </Button>
      </div>
      {isOpen && <HabitRows from="settings" />}
    </section>
  );
}
