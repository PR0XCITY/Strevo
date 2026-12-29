import { pourTask, setWeightsOpen, type SessionView } from "../api";
import { Button } from "../components/Button";
import { useDesk } from "../desk";
import split from "./Split.module.css";
import styles from "./Workout.module.css";

function pillText(s: SessionView) {
  if (s.isRest) return "Off";
  if (s.value === 1) return "Logged";
  if (s.value === 0.5) return "Half";
  return s.isOpen ? "Log it" : "Planned";
}

function SessionRow({ session: s }: { session: SessionView }) {
  const { view, act, show } = useDesk();
  const canLog = s.isOpen && !s.isRest;

  async function log() {
    const back = view.day.date;
    if ((await act(pourTask(s.date, "wrk", s.value === 1 ? 0 : 1))) && back !== s.date) show(back);
  }

  const c = [styles.pill, s.value === 1 ? styles.done : "", canLog ? "" : styles.quiet];
  return (
    <button className={styles.row} disabled={!canLog} aria-pressed={s.value === 1} onClick={log}>
      <span className={`${styles.day} ${s.isPicked ? styles.picked : ""}`}>{s.short}</span>
      <span className={styles.text}>
        <b>{s.name}</b>
        <span>{s.detail}</span>
      </span>
      <span className={c.join(" ")}>{pillText(s)}</span>
    </button>
  );
}

function renderSession(s: SessionView) {
  return <SessionRow key={s.date} session={s} />;
}

export function Workout() {
  const { view, act, open } = useDesk();
  const w = view.workout;
  if (!w) return <h1>No workout plan yet</h1>;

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
    <div className={split.split}>
      <div>
        <h1>{w.title}</h1>
        <p className={split.lead}>
          Sessions sit after your last class, and shrink to a short walk during exams.
        </p>
        {w.sessions.map(renderSession)}
      </div>
      <div className={split.side}>
        <section className={`${split.box} ${w.isLocked ? split.warm : ""}`}>
          <h2>{w.isLocked ? "Weights are locked" : "Weights are open"}</h2>
          {w.isLocked && w.lockNote && <div>{w.lockNote}</div>}
          {w.avoid.length > 0 && (
            <div className={w.isLocked ? split.muted : ""}>
              {w.isLocked ? "When it opens, start light." : "Start light."} Still off the list:{" "}
              {w.avoid.join(", ")}.
            </div>
          )}
          <div className={split.buttons}>
            <Button size="small" onClick={w.isLocked ? openUnlock : lock}>
              {w.isLocked ? "My doctor cleared me" : "Lock them again"}
            </Button>
          </div>
        </section>
        {w.target && (
          <section>
            <h2>{w.target.title}</h2>
            <div className={styles.bar} />
            <div className={styles.ends}>
              <span>{w.target.from}</span>
              <span>{w.target.left}</span>
              <span>{w.target.to}</span>
            </div>
          </section>
        )}
        <section>
          <h2>Your own week</h2>
          <div>Swap any session for something you would rather do. Rest counts too.</div>
          <div className={split.buttons}>
            <Button onClick={openWeek}>Change my week</Button>
          </div>
        </section>
      </div>
    </div>
  );
}
