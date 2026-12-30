import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { deleteSet, saveSet, type ExerciseView, type GymDay, type SetView } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { readNumber, writeNumber } from "../numbers";
import body from "./BodySheets.module.css";
import styles from "./sheets.module.css";

interface FormProps {
  exercise: ExerciseView;
  edited: SetView | null;
  onDone: () => void;
}

function SetForm({ exercise: x, edited, onDone }: FormProps) {
  const { view, act } = useDesk();
  const [kgText, setKgText] = useState(writeNumber(edited?.kg ?? x.nextKg));
  const [repsText, setRepsText] = useState(writeNumber(edited?.reps ?? x.nextReps));
  const [kg, reps] = [readNumber(kgText || "0"), readNumber(repsText)];
  const isWhole = reps !== null && Number.isInteger(reps);

  function typeKg(e: ChangeEvent<HTMLInputElement>) {
    setKgText(e.target.value);
  }

  function typeReps(e: ChangeEvent<HTMLInputElement>) {
    setRepsText(e.target.value);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (kg === null || reps === null) return;
    const date = view.day.date;
    const id = edited?.id ?? null;
    if (await act(saveSet(date, { id, date, exercise: x.id, kg, reps }))) onDone();
  }

  return (
    <form className={body.entry} onSubmit={save}>
      <label className={body.field}>
        <span>Weight</span>
        <input
          data-first
          inputMode="decimal"
          autoComplete="off"
          maxLength={6}
          placeholder="0"
          value={kgText}
          onChange={typeKg}
        />
        <i>kg</i>
      </label>
      <label className={body.field}>
        <span>Reps</span>
        <input
          inputMode="numeric"
          autoComplete="off"
          maxLength={3}
          value={repsText}
          onChange={typeReps}
        />
      </label>
      <Button kind="main" type="submit" disabled={kg === null || !isWhole}>
        {edited ? "Save set" : "Add set"}
      </Button>
      {edited && (
        <Button kind="plain" className={body.cancel} onClick={onDone}>
          Cancel
        </Button>
      )}
    </form>
  );
}

function renderDay(d: GymDay) {
  return (
    <div key={d.label} className={body.past}>
      <span className={body.date}>{d.label}</span>
      <span>{d.text}</span>
    </div>
  );
}

export function ExerciseSheet({ id }: { id: string }) {
  const { view, act, say, close } = useDesk();
  const [edited, setEdited] = useState<SetView | null>(null);
  const g = view.gym;

  function isShown(e: ExerciseView) {
    return e.id === id;
  }

  const x = g.exercises.find(isShown);
  if (!x) return null;
  const exercise = x;

  function stopEditing() {
    setEdited(null);
  }

  function renderSet(s: SetView, k: number) {
    function edit() {
      setEdited(s);
    }
    async function remove() {
      const date = view.day.date;
      if (!(await act(deleteSet(date, s.id)))) return;
      stopEditing();
      function undo() {
        const { kg, reps } = s;
        void act(saveSet(date, { id: null, date, exercise: exercise.id, kg, reps }));
      }
      say("The set is removed", undo);
    }
    return (
      <div key={s.id} className={`${body.row} ${edited?.id === s.id ? body.picked : ""}`}>
        <span className={body.number}>{k + 1}</span>
        <b>{s.text}</b>
        {g.isOpen && (
          <>
            <Button kind="plain" aria-label={`Edit set ${k + 1}`} onClick={edit}>
              Edit
            </Button>
            <Button kind="plain" aria-label={`Delete set ${k + 1}`} onClick={remove}>
              Delete
            </Button>
          </>
        )}
      </div>
    );
  }

  const isEmpty = x.sets.length === 0 && x.history.length === 0;
  return (
    <Sheet title={x.name} isTall={x.history.length > 4} onClose={close}>
      {g.isLocked && <p className={body.mark}>{g.note}</p>}
      {!g.isLocked && !g.isOpen && <p className={body.guide}>This day has not started yet.</p>}
      {g.isOpen && (
        <>
          {x.plan && (
            <p className={body.guide}>
              Your plan: <b>{x.plan}</b>
            </p>
          )}
          {x.last && (
            <p className={body.guide}>
              Last time, {x.last.label}: <b>{x.last.text}</b>
            </p>
          )}
          <SetForm
            key={edited?.id ?? `new-${x.sets.length}`}
            exercise={x}
            edited={edited}
            onDone={stopEditing}
          />
        </>
      )}
      {x.sets.length > 0 && (
        <section className={body.part}>
          <b>{g.day}</b>
          <div>{x.sets.map(renderSet)}</div>
        </section>
      )}
      {x.history.length > 0 && (
        <section className={body.part}>
          <b>Before</b>
          <div>{x.history.map(renderDay)}</div>
        </section>
      )}
      {isEmpty && <span className={styles.muted}>No sets yet.</span>}
    </Sheet>
  );
}
