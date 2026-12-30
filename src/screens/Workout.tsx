import { pourTask, type SessionView } from "../api";
import { GymPart, WeightPart } from "../components/BodyParts";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Head } from "../components/Head";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import { PlanWithClaude } from "./PlanWithClaude";
import { measureShelf, pickSessionShapes, type ShapeName } from "../shapes";
import styles from "./Workout.module.css";

const SCALE = 0.72;

export function useLog() {
  const { view, act, show } = useDesk();
  return async function log(s: SessionView) {
    const back = view.day.date;
    if ((await act(pourTask(s.date, "wrk", s.value === 1 ? 0 : 1))) && back !== s.date) show(back);
  };
}

function stateOf(s: SessionView) {
  if (s.value === 1) return "Logged";
  return s.value === 0.5 ? "Half" : s.detail;
}

function SessionBottle({ session: s, shape }: { session: SessionView; shape: ShapeName }) {
  const log = useLog();
  const isLit = s.isPicked && !s.isRest;

  function flip() {
    void log(s);
  }

  return (
    <button
      className={`${styles.slot} ${s.isRest ? styles.rest : ""}`}
      disabled={!s.isOpen || s.isRest}
      aria-pressed={s.value === 0.5 ? "mixed" : s.value === 1}
      title={`${s.name}. ${s.detail}`}
      onClick={flip}
    >
      <Stand isLit={isLit}>
        <Bottle shape={shape} scale={SCALE} percent={s.value * 100} isLit={isLit} />
      </Stand>
      <RackLabel>
        <span className={`${styles.day} ${s.isPicked ? styles.picked : ""}`}>{s.short}</span>
        <b>{s.name}</b>
        <span className={styles.detail}>{stateOf(s)}</span>
      </RackLabel>
    </button>
  );
}

export function NoWorkouts() {
  const { view, open } = useDesk();

  function openWeek() {
    open("week");
  }

  return (
    <>
      <Head
        title="No workouts in your plan"
        line={view.setup.hasFileHabits ? "" : "Pick Work out as a habit and your week shows up here."}
      >
        {!view.setup.hasFileHabits && <Button onClick={openWeek}>Change my habits</Button>}
      </Head>
      <div className={styles.parts}>
        <section>
          <WeightPart />
        </section>
        <section>
          <GymPart />
        </section>
      </div>
    </>
  );
}

export function Workout() {
  const { view } = useDesk();
  const log = useLog();
  const w = view.workout;
  if (!w) return <NoWorkouts />;

  const shapes = pickSessionShapes(w.sessions);

  function renderSession(s: SessionView, i: number) {
    return <SessionBottle key={s.date} session={s} shape={shapes[i] ?? "oval"} />;
  }

  function isWaiting(s: SessionView) {
    return s.date === view.today && s.isOpen && !s.isRest && s.value !== 1;
  }

  const next = w.sessions.find(isWaiting);

  function logNext() {
    if (next) void log(next);
  }

  return (
    <>
      <Head
        title={w.title}
        line={
          view.setup.hasFileHabits
            ? "Sessions sit after your last class, and shrink to a short walk during exams."
            : "Change any day until it fits your life. Consistent beats impressive."
        }
      >
        {next && (
          <Button kind="main" onClick={logNext}>
            Log: {next.name}
          </Button>
        )}
      </Head>
      <Rack height={measureShelf(shapes, SCALE)} label="This week">
        {w.sessions.map(renderSession)}
      </Rack>
      <div className={styles.parts}>
        {w.target && !view.weight.goal && (
          <section>
            <h2>{w.target.title}</h2>
            <p>{w.target.left}</p>
            <div className={styles.bar} />
            <div className={styles.ends}>
              <span>{w.target.from}</span>
              <span>{w.target.to}</span>
            </div>
          </section>
        )}
        <section>
          <WeightPart />
        </section>
        <section>
          <GymPart />
        </section>
        <section>
          <PlanWithClaude hasEdit />
        </section>
      </div>
    </>
  );
}
