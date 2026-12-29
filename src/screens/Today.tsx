import { toggleClass, toggleHoliday, type ClassSlot, type TaskView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ExamCard } from "../components/ExamCard";
import { GoalList } from "../components/GoalList";
import { TaskRow } from "../components/TaskRow";
import { YearStrip } from "../components/YearStrip";
import { useDesk } from "../desk";
import styles from "./Today.module.css";

function ClassRow({ slot: c }: { slot: ClassSlot }) {
  const { view, act } = useDesk();
  function flip() {
    void act(toggleClass(view.day.date, c.start, c.course));
  }
  return (
    <button
      className={`${styles.class} ${c.isOff ? styles.off : ""}`}
      title={c.isOff ? "Put this class back" : "Cancel this class"}
      aria-pressed={!c.isOff}
      onClick={flip}
    >
      <span className={styles.time}>{c.start.replace(/^0/, "")}</span>
      <b>{c.course}</b>
      <span className={styles.room}>{c.isOff ? "Off" : c.room}</span>
    </button>
  );
}

function renderClass(c: ClassSlot) {
  return <ClassRow key={c.start + c.course} slot={c} />;
}

function College() {
  const { view, act } = useDesk();
  const d = view.day;
  function flip() {
    void act(toggleHoliday(d.date));
  }
  return (
    <section>
      <div className={styles.top}>
        <h2>College</h2>
        <span className={styles.free}>{d.free}</span>
      </div>
      {d.exam ? <ExamCard /> : d.note && <div className={styles.note}>{d.note}</div>}
      {d.reminder && <div className={styles.note}>{d.reminder}</div>}
      {d.classes.map(renderClass)}
      {d.canClear && (
        <Button kind={d.isOff ? "orange" : "outline"} className={styles.toggle} onClick={flip}>
          {d.isOff ? "Holiday. Put classes back" : "It's a holiday, clear classes"}
        </Button>
      )}
    </section>
  );
}

export function Today() {
  const { view, drops, parties, isFresh, pour } = useDesk();
  const d = view.day;

  function renderTask(t: TaskView, i: number) {
    return (
      <TaskRow
        key={t.id}
        task={t}
        isOpen={d.isOpen}
        freshIndex={isFresh ? i : null}
        onPour={pour}
      />
    );
  }

  function isNext(t: TaskView) {
    return t.id === d.nextTask?.id;
  }

  function pourNext() {
    const t = d.tasks.find(isNext);
    if (t) pour(t, 1);
  }

  return (
    <>
      <div className={styles.columns}>
        <div className={styles.tasks}>
          <h1>{d.headline}</h1>
          {d.newLine && <div className={styles.new}>{d.newLine}</div>}
          {d.tasks.map(renderTask)}
          {!d.tasks.length && (
            <div className={styles.empty}>Nothing planned. Add something with + Add.</div>
          )}
        </div>
        <div className={styles.middle}>
          <Bottle
            size="today"
            percent={d.percent}
            label={`${d.poured} of ${d.total} ml`}
            poured={d.poured}
            total={d.total}
            drops={drops}
            parties={parties}
            isLifted={d.isFull}
          />
          {d.nextTask && d.isOpen && (
            <button className={styles.next} onClick={pourNext}>
              {d.nextTask.label}
            </button>
          )}
          <div className={styles.reward}>
            {d.isOpen ? d.rewardLine : "This day has not started yet."}
          </div>
          {!(d.nextTask && d.isOpen) && <div className={styles.still} />}
        </div>
        <div className={styles.side}>
          <College />
          <section>
            <h2>Still due</h2>
            <div className={styles.muted}>Nothing hanging over you.</div>
          </section>
          <section>
            <h2>If you leave it for tomorrow</h2>
            <div>{d.cost}</div>
          </section>
        </div>
      </div>
      <section className={styles.bottom}>
        <YearStrip year={view.year} />
        <GoalList goals={view.goals} />
      </section>
    </>
  );
}
