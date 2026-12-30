import { toggleClass, toggleHoliday, type ClassSlot, type TaskView, type WeekDay } from "../api";
import { Button } from "../components/Button";
import { ExamCard } from "../components/ExamCard";
import { Head } from "../components/Head";
import { KindPicker } from "../components/KindPicker";
import { IconButton } from "../components/IconButton";
import { Plank } from "../components/Plank";
import { useDesk } from "../desk";
import styles from "./PhoneWeek.module.css";

const NAMES = { mon: "Monday", tue: "Tuesday", wed: "Wednesday", thu: "Thursday", fri: "Friday", sat: "Saturday", sun: "Sunday" };

function DayTab({ day: d }: { day: WeekDay }) {
  const { show } = useDesk();
  function pick() {
    show(d.date);
  }
  return (
    <button className={styles.day} aria-pressed={d.isPicked} aria-label={`${d.name} ${d.short}`} onClick={pick}>
      <b>{d.name.slice(0, 3)}</b>
      <span>{Number(d.date.slice(8))}</span>
    </button>
  );
}

function renderDay(d: WeekDay) {
  return <DayTab key={d.date} day={d} />;
}

function ClassRow({ slot: c }: { slot: ClassSlot }) {
  const { view, act } = useDesk();
  function flip() {
    void act(toggleClass(view.day.date, c.start, c.course));
  }
  return (
    <button className={`${styles.class} ${c.isOff ? styles.off : ""}`} aria-pressed={!c.isOff} onClick={flip}>
      <span className={styles.time}>{c.start.replace(/^0/, "")}</span>
      <b>{c.course}</b>
      <span className={styles.room}>{c.isOff ? "Off" : c.room}</span>
    </button>
  );
}

function renderClass(c: ClassSlot) {
  return <ClassRow key={c.start + c.course} slot={c} />;
}

function renderTask(t: TaskView) {
  return (
    <div key={t.id} className={styles.task}>
      <span>
        {t.name} {t.isNew && <i>New</i>}
      </span>
      <span>{t.status}</span>
    </div>
  );
}

function Classes() {
  const { view, act, open } = useDesk();
  const d = view.day;

  function flip() {
    void act(toggleHoliday(d.date));
  }

  function openRuns() {
    open("runs");
  }

  return (
    <>
      <div className={styles.classes}>
        {d.exam ? <ExamCard /> : d.classes.map(renderClass)}
        {!d.exam && !d.classes.length && <p className={styles.none}>{d.note || "No classes"}</p>}
      </div>
      {!d.exam && (
        <div className={styles.actions}>
          {d.canClear && <Button onClick={flip}>{d.isOff ? "Put classes back" : "It's a holiday"}</Button>}
          <button className={styles.runs} onClick={openRuns}>
            {d.runsAs ? `Runs as ${NAMES[d.runsAs]}` : "Runs with no classes"}
          </button>
        </div>
      )}
    </>
  );
}

export function PhoneWeek() {
  const { view, show } = useDesk();
  const d = view.day;

  function goBack() {
    show(view.previousWeek);
  }

  function goOn() {
    show(view.nextWeek);
  }

  return (
    <>
      <Head title={view.weekTitle}>
        <span className={styles.arrows}>
          <IconButton icon="left" label="Previous week" onClick={goBack} />
          <IconButton icon="right" label="Next week" onClick={goOn} />
        </span>
      </Head>
      <div className={styles.week}>{view.week.map(renderDay)}</div>
      <Plank />
      {view.kinds ? <KindPicker /> : <Classes />}
      <h2 className={styles.title}>On the shelf that day</h2>
      {d.newLine && <p className={styles.mark}>{d.newLine}</p>}
      {d.tasks.map(renderTask)}
      {!d.tasks.length && <p className={styles.none}>Nothing planned.</p>}
    </>
  );
}
