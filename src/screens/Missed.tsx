import type { TaskView, WeekDay } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { GoalList } from "../components/GoalList";
import { Head } from "../components/Head";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import { measureShelf, pickShape } from "../shapes";
import { isDesktop } from "../window";
import styles from "./Missed.module.css";

const ROW_SCALE = 0.3;
const WEEK_SCALE = isDesktop ? 0.52 : 0.42;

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
      <span className={styles.bottle}>
        <Bottle shape={pickShape(t, view.plan)} scale={ROW_SCALE} percent={t.value * 100} />
      </span>
      <span className={styles.text}>
        <b title={t.name}>{t.name}</b>
        <span>{t.cost}</span>
      </span>
      {t.value === 0 && (
        <Button
          kind="plain"
          aria-label="Did half"
          disabled={!view.day.isOpen}
          onClick={pourHalf}
        >
          Half
        </Button>
      )}
      <Button disabled={!view.day.isOpen} onClick={pourFull}>
        Did it
      </Button>
    </div>
  );
}

function renderRow(t: TaskView) {
  return <MissedRow key={t.id} task={t} />;
}

function DayBottle({ day: d }: { day: WeekDay }) {
  const { view, show } = useDesk();
  const isAhead = d.date > view.today;
  function pick() {
    show(d.date);
  }
  return (
    <button
      className={`${styles.day} ${d.isPicked ? styles.picked : ""} ${isAhead ? styles.ahead : ""}`}
      aria-pressed={d.isPicked}
      onClick={pick}
    >
      <Stand isLit={d.isPicked}>
        <Bottle
          shape="rounded"
          scale={WEEK_SCALE}
          isLit={d.isPicked}
          percent={d.percent}
          label={d.short}
        />
      </Stand>
      <RackLabel>
        <b>{d.name}</b>
        <span>{d.percent === 100 ? "Full" : isAhead ? " " : `${d.percent}%`}</span>
      </RackLabel>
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

  const title = d.date === view.today ? "Still empty today" : `Still empty on ${d.label}`;
  return (
    <>
      <Head
        title={l.length ? title : "Nothing missed"}
        line="Half of something beats none of it. Half the time you planned counts as half a pour."
      />
      <div className={styles.top}>
        <div className={styles.rows}>
          {l.map(renderRow)}
          {!l.length && (
            <div className={styles.empty}>
              {view.plan.skipped.length ? "Nothing here is open." : "Everything here is poured."}
            </div>
          )}
        </div>
        <section className={styles.goals}>
          <h2>What this is all for</h2>
          <GoalList goals={view.goals} />
        </section>
      </div>
      <div className={styles.title}>
        <h2>This week</h2>
        <Button kind="plain" onClick={lookBack}>
          Look back
        </Button>
      </div>
      <Rack height={measureShelf(["rounded"], WEEK_SCALE)} label="This week">
        {view.week.map(renderDay)}
      </Rack>
      <p className={styles.streak}>
        {view.streakLine} One dry day keeps your streak. Two in a row and it starts again from zero.
      </p>
    </>
  );
}
