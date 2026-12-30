import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { setWorkoutWeek, type SessionView, type WorkoutPlan } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

function toPlan(s: SessionView): WorkoutPlan {
  return { weekday: s.weekday, name: s.planName, detail: s.planDetail };
}

function tidy(p: WorkoutPlan): WorkoutPlan {
  return { ...p, name: p.name.trim() || "Rest", detail: p.detail.trim() };
}

export function WorkoutSheet() {
  const { view, act, close } = useDesk();
  const [week, setWeek] = useState((view.workout?.sessions ?? []).map(toPlan));

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (await act(setWorkoutWeek(view.day.date, week.map(tidy)))) close();
  }

  function renderDay(p: WorkoutPlan, i: number) {
    function change(q: Partial<WorkoutPlan>) {
      setWeek(week.with(i, { ...p, ...q }));
    }
    function typeName(e: ChangeEvent<HTMLInputElement>) {
      change({ name: e.target.value });
    }
    function typeDetail(e: ChangeEvent<HTMLInputElement>) {
      change({ detail: e.target.value });
    }
    const d = view.workout?.sessions[i]?.short ?? "";
    return (
      <div key={p.weekday} className={styles.day}>
        <b>{d}</b>
        <input
          aria-label={`${d}, session`}
          placeholder="Rest"
          maxLength={60}
          value={p.name}
          onChange={typeName}
        />
        <input
          aria-label={`${d}, detail`}
          placeholder="A short note"
          maxLength={80}
          value={p.detail}
          onChange={typeDetail}
        />
      </div>
    );
  }

  return (
    <Sheet title="Your week of workouts" closeLabel="Cancel" width={500} onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <div className={styles.group}>{week.map(renderDay)}</div>
        <span className={styles.muted}>
          Leave a day empty for rest.{view.hasProfile && " Exam days stay a short walk."}
        </span>
        <Button kind="main" isWide type="submit">
          Save my week
        </Button>
      </form>
    </Sheet>
  );
}
