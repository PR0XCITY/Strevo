import type { ExerciseView } from "../api";
import { useDesk } from "../desk";
import styles from "./BodyParts.module.css";
import { Button } from "./Button";
import { WeightChart } from "./WeightChart";

export function WeightPart() {
  const { view, open } = useDesk();
  const w = view.weight;

  function log() {
    open("weight");
  }

  return (
    <>
      <div className={styles.top}>
        <h2>Your weight</h2>
        <Button onClick={log}>Log weight</Button>
      </div>
      {w.now && (
        <p>
          {w.now} now{w.goal && `, ${w.goal}`}
        </p>
      )}
      {w.chart ? (
        <div className={styles.chart}>
          <WeightChart
            chart={w.chart}
            label={`${w.entries.length} weights, ${w.now ?? ""} now. All of them are under Log weight.`}
          />
        </div>
      ) : (
        <p className={styles.quiet}>{w.quiet}</p>
      )}
      {w.pace && <p>{w.pace}</p>}
    </>
  );
}

function ExerciseRow({ exercise: x }: { exercise: ExerciseView }) {
  const { openExercise } = useDesk();

  function look() {
    openExercise(x.id);
  }

  return (
    <button className={styles.row} title={`${x.name}. ${x.line}`} onClick={look}>
      <span>{x.name}</span>
      <span className={x.sets.length > 0 ? styles.done : ""}>{x.line}</span>
    </button>
  );
}

function renderRow(x: ExerciseView) {
  return <ExerciseRow key={x.id} exercise={x} />;
}

export function GymPart() {
  const { view, open } = useDesk();
  const g = view.gym;

  function edit() {
    open("gym");
  }

  function flip() {
    open("unlock");
  }

  return (
    <>
      <div className={styles.top}>
        <h2>Gym log</h2>
        <Button kind="plain" className={styles.edit} onClick={edit}>
          Exercises
        </Button>
      </div>
      {g.note && <p className={g.isLocked ? styles.mark : ""}>{g.note}</p>}
      {g.exercises.length > 0 && (
        <div className={`${styles.rows} ${g.isLocked ? styles.locked : ""}`}>
          {g.exercises.map(renderRow)}
        </div>
      )}
      <p>
        {g.isLocked
          ? "Sets, weights and reps go here once it opens."
          : g.exercises.length === 0
            ? "Add the exercises you do, then log your sets here."
            : "Tap one to log a set or look back."}
      </p>
      {view.setup.hasLock && (
        <Button kind="plain" className={styles.lock} onClick={flip}>
          {g.isLocked ? "My doctor cleared me" : "Lock weights again"}
        </Button>
      )}
    </>
  );
}
