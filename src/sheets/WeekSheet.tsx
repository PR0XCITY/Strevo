import { useState } from "react";
import { putBackTimetable, removeTimetable, saveWeek, type WeekDraft } from "../api";
import { BusyForm } from "../components/BusyForm";
import { Button } from "../components/Button";
import { HabitPicker } from "../components/HabitPicker";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

function useWeek() {
  const { view } = useDesk();
  const s = view.setup;
  const [week, setWeek] = useState<WeekDraft>({
    habits: s.habits,
    busy: s.busy,
    freeFrom: s.freeFrom,
  });

  function pickHabits(habits: string[]) {
    setWeek({ ...week, habits });
  }

  return { week, setWeek, pickHabits, choices: s.choices, times: s.times };
}

export function WeekSheet() {
  const { view, act, close } = useDesk();
  const w = useWeek();

  async function save() {
    if (await act(saveWeek(view.day.date, w.week))) close();
  }

  return (
    <Sheet
      title={view.hasProfile ? "Your habits" : "Your habits and week"}
      closeLabel="Cancel"
      width={500}
      onClose={close}
    >
      <div className={styles.form}>
        <span className={styles.muted}>
          Three or four is plenty. What you already poured stays as it is.
        </span>
        <HabitPicker choices={w.choices} picked={w.week.habits} onChange={w.pickHabits} />
        {!view.hasProfile && <BusyForm week={w.week} times={w.times} onChange={w.setWeek} />}
        <Button kind="main" isWide disabled={!w.week.habits.length} onClick={save}>
          Save
        </Button>
      </div>
    </Sheet>
  );
}

export function LeaveSheet() {
  const { view, act, close, say } = useDesk();
  const w = useWeek();
  const date = view.day.date;

  function undo() {
    void act(putBackTimetable(date));
  }

  async function remove() {
    if (!(await act(removeTimetable(date, w.week)))) return;
    close();
    say("Timetable removed. Your logs are still here.", undo);
  }

  return (
    <Sheet title="Remove your timetable?" closeLabel="Cancel" width={500} onClose={close}>
      <div className={styles.form}>
        <p>
          Classes, holidays and exams leave your plan. Your logs, rewards and goals stay. Strevo
          plans around this instead:
        </p>
        <HabitPicker choices={w.choices} picked={w.week.habits} onChange={w.pickHabits} />
        <BusyForm week={w.week} times={w.times} onChange={w.setWeek} />
        <div className={styles.buttons}>
          <Button kind="main" disabled={!w.week.habits.length} onClick={remove}>
            Remove it
          </Button>
          <Button data-first onClick={close}>
            Keep it
          </Button>
        </div>
      </div>
    </Sheet>
  );
}
