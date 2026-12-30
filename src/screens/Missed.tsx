import type { TaskView, WeekDay } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { GoalList } from "../components/GoalList";
import { useDesk } from "../desk";
import styles from "./Missed.module.css";
import split from "./Split.module.css";

function isStillOpen(t: TaskView) {
  return t.value !== 1;
}

function MissedRow({ task: t }: { task: TaskView }) {
  const { view, pour } = useDesk();
  function pourHalf() {
    pour(t, 0.5);
  }
  function pourFull() {
    pour(t, 1);
  }
  return (
    <div className={styles.row}>
      <span className={styles.text}>
        <b>{t.name}</b>
        <span>{t.cost}</span>
      </span>
      {t.value === 0 && (
        <Button size="small" disabled={!view.day.isOpen} onClick={pourHalf}>
          Did half
        </Button>
      )}
      <Button kind="blue" size="small" disabled={!view.day.isOpen} onClick={pourFull}>
        Did it
      </Button>
    </div>
  );
}

function renderRow(t: TaskView) {
  return <MissedRow key={t.id} task={t} />;
}

function DayBottle({ day: d }: { day: WeekDay }) {
  const { show } = useDesk();
  function pick() {
    show(d.date);
  }
  return (
    <button className={styles.day} aria-pressed={d.isPicked} onClick={pick}>
      <Bottle
        size="mini"
        tint={d.isPicked ? "picked" : "glassy"}
        percent={d.percent}
        label={d.short}
      />
      <b>{d.name}</b>
      <span>{d.percent}%</span>
    </button>
  );
}

function renderDay(d: WeekDay) {
  return <DayBottle key={d.date} day={d} />;
}

export function Missed() {
  const { view, open } = useDesk();
  const d = view.day;
  const l = d.tasks.filter(isStillOpen);

  function lookBack() {
    open("review");
  }

  return (
    <div className={split.split}>
      <div>
        <h1>{l.length ? `If ${d.weekday} ended now` : "Nothing missed"}</h1>
        <p className={split.lead}>What's still open, and what leaving it does.</p>
        {l.map(renderRow)}
        {!l.length && <div className={styles.empty}>{view.plan.skipped.length ? "Nothing here is open." : "Everything here is poured."}</div>}
        <div className={styles.title}>
          <h2>This week</h2>
          <Button size="small" onClick={lookBack}>
            Look back
          </Button>
        </div>
        <div className={styles.week}>{view.week.map(renderDay)}</div>
      </div>
      <div className={split.side}>
        <section className={split.box}>
          <h2>Never miss twice</h2>
          <div>
            One dry day keeps your streak. Two in a row empties it and you start from zero.
          </div>
          {view.streakLine && <div className={split.muted}>{view.streakLine}</div>}
        </section>
        <section>
          <h2>Can't do the full thing?</h2>
          <div>
            Half the time you planned counts as half a pour. It keeps the day from being dry.
          </div>
        </section>
        <section>
          <h2>What this is all for</h2>
          <GoalList goals={view.goals} isRoomy />
        </section>
      </div>
    </div>
  );
}
