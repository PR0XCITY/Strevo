import { setWeightsOpen, type SessionView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Head } from "../components/Head";
import { Plank } from "../components/Plank";
import { useDesk } from "../desk";
import { PlanWithClaude } from "../screens/PlanWithClaude";
import { useLog } from "../screens/Workout";
import { pickSessionShapes, type ShapeName } from "../shapes";
import styles from "./PhoneWorkout.module.css";

const SCALE = 0.25;

function Session({ session: s, shape }: { session: SessionView; shape: ShapeName }) {
  const { view } = useDesk();
  const log = useLog();
  const canLog = s.isOpen && !s.isRest;
  const isToday = s.date === view.today;

  function flip() {
    void log(s);
  }

  return (
    <div className={`${styles.row} ${s.isRest ? styles.rest : ""}`}>
      <span className={`${styles.day} ${isToday ? styles.today : ""}`}>{s.short.slice(0, 3)}</span>
      <span className={styles.bottle}>
        <Bottle shape={shape} scale={SCALE} percent={s.value * 100} />
      </span>
      <span className={styles.text}>
        <b>{s.name}</b>
        <span>{s.detail}</span>
      </span>
      {canLog &&
        (s.value === 1 ? (
          <Button kind="plain" aria-label={`Logged ${s.name}, take it back`} onClick={flip}>
            Logged
          </Button>
        ) : (
          <Button kind={isToday ? "soft" : "plain"} aria-label={`Log ${s.name}, ${s.short}`} onClick={flip}>
            Log it
          </Button>
        ))}
    </div>
  );
}

export function PhoneWorkout() {
  const { view, act, open } = useDesk();
  const w = view.workout;
  if (!w) return <Head title="No workout plan yet" />;

  const shapes = pickSessionShapes(w.sessions);

  function renderSession(s: SessionView, k: number) {
    return <Session key={s.date} session={s} shape={shapes[k] ?? "oval"} />;
  }

  function openWeek() {
    open("workout");
  }

  function openUnlock() {
    open("unlock");
  }

  function lock() {
    void act(setWeightsOpen(view.day.date, false));
  }

  return (
    <>
      <Head title={w.title} />
      {w.sessions.map(renderSession)}
      <Plank className={styles.plank} />
      {w.target && (
        <div className={styles.part}>
          <h2>{w.target.title}</h2>
          <span>{w.target.left}</span>
        </div>
      )}
      <div className={styles.part}>
        <h2>{w.isLocked ? "Weights are locked" : "Weights are open"}</h2>
        {w.isLocked && w.lockNote && <span className={styles.mark}>{w.lockNote}</span>}
        <Button onClick={w.isLocked ? openUnlock : lock}>
          {w.isLocked ? "My doctor cleared me" : "Lock them again"}
        </Button>
      </div>
      <div className={styles.part}>
        <h2>Your own week</h2>
        <span>Swap any session. Rest counts too.</span>
        <Button onClick={openWeek}>Change my week</Button>
      </div>
      {view.suggestion && (
        <div className={styles.part}>
          <PlanWithClaude />
        </div>
      )}
    </>
  );
}
