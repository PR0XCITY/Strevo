import { useState } from "react";
import {
  runDayAs,
  toggleClass,
  toggleHoliday,
  type ClassSlot,
  type MonthDay,
  type MonthView,
  type TaskView,
  type WeekDay,
  type Weekday,
} from "../api";
import { Chevron } from "../components/Chevron";
import { ChipRow } from "../components/Chip";
import { ExamCard } from "../components/ExamCard";
import { useDesk } from "../desk";
import styles from "./Timetable.module.css";

const RUNS: Record<string, Weekday | null> = {
  Mon: "mon",
  Tue: "tue",
  Wed: "wed",
  Thu: "thu",
  Fri: "fri",
  "No classes": null,
};

function ClassCard({ slot: c, date }: { slot: ClassSlot; date: string }) {
  const { act } = useDesk();
  function flip() {
    void act(toggleClass(date, c.start, c.course));
  }
  return (
    <button
      className={`${styles.class} ${c.isOff ? styles.off : ""}`}
      title={c.isOff ? "Put this class back" : "Cancel this class"}
      aria-pressed={!c.isOff}
      onClick={flip}
    >
      <span>{c.start.replace(/^0/, "")}</span>
      <b>{c.course}</b>
      <span className={styles.room}>{c.isOff ? "Off" : c.room}</span>
    </button>
  );
}

function DayColumn({ day: d }: { day: WeekDay }) {
  const { act, show } = useDesk();

  function pick() {
    show(d.date);
  }

  function flip() {
    void act(toggleHoliday(d.date));
  }

  function renderClass(c: ClassSlot) {
    return <ClassCard key={c.start + c.course} slot={c} date={d.date} />;
  }

  return (
    <div className={styles.day}>
      <button
        className={`${styles.head} ${d.isPicked ? styles.picked : ""}`}
        aria-pressed={d.isPicked}
        onClick={pick}
      >
        <b>{d.name}</b>
        {d.short}
      </button>
      {d.canClear && (
        <button
          className={`${styles.holiday} ${d.isOff ? styles.holidayOn : ""}`}
          aria-label={`${d.name}, ${d.isOff ? "classes on" : "holiday"}`}
          onClick={flip}
        >
          {d.isOff ? "Classes on" : "Holiday"}
        </button>
      )}
      {d.exam && (
        <button
          className={`${styles.exam} ${d.exam.hasPaper ? "" : styles.noPaper}`}
          onClick={pick}
        >
          <span>{d.exam.exam}</span>
          <span className={styles.slot}>{d.exam.slot}</span>
          <b>{d.exam.hasPaper ? d.exam.name : "No paper"}</b>
        </button>
      )}
      {d.canClear && !d.isOff && d.note && <div className={styles.note}>{d.note}</div>}
      {d.classes.map(renderClass)}
      {!d.exam && !d.canClear && (
        <button className={styles.none} onClick={pick}>
          <b>{d.note}</b>
          <span>Add classes</span>
        </button>
      )}
    </div>
  );
}

function renderDay(d: WeekDay) {
  return <DayColumn key={d.date} day={d} />;
}

function MonthCell({ day: d }: { day: MonthDay }) {
  const { show } = useDesk();
  function pick() {
    show(d.date);
  }
  const c = [
    styles.cell,
    d.kind === "free" ? "" : styles[d.kind],
    d.isChanged ? styles.changed : "",
    d.isPicked ? styles.pickedCell : "",
  ];
  const kind = { free: "no classes", classes: "classes", paper: "paper", lab: "lab exam" }[d.kind];
  return (
    <button
      className={c.join(" ")}
      aria-label={`${d.label}, ${kind}`}
      aria-pressed={d.isPicked}
      onClick={pick}
    >
      {d.number}
      {d.tag && <span>{d.tag}</span>}
    </button>
  );
}

function renderCell(d: MonthDay) {
  return <MonthCell key={d.date} day={d} />;
}

function renderPad(_: unknown, i: number) {
  return <span key={`pad-${i}`} />;
}

function renderMonth(m: MonthView) {
  return (
    <section key={m.name}>
      <h2>{m.name}</h2>
      <div className={styles.month}>
        {Array.from({ length: m.pad }, renderPad)}
        {m.days.map(renderCell)}
      </div>
    </section>
  );
}

function renderTask(t: TaskView) {
  return (
    <div key={t.id} className={styles.task}>
      <b>
        {t.name} {t.isNew && <i>New</i>}
      </b>
      <span>{t.status}</span>
    </div>
  );
}

function DayPanel() {
  const { view, act } = useDesk();
  const d = view.day;

  function pickRun(n: string) {
    void act(runDayAs(d.date, RUNS[n] ?? null));
  }

  function isRun(n: string) {
    return RUNS[n] === d.runsAs;
  }

  return (
    <aside className={styles.aside}>
      <h2>{d.label}</h2>
      <div className={styles.line}>
        <span className={styles.free}>{d.free}</span>
        <span className={styles.right}>{d.note}</span>
      </div>
      {d.reminder && <div className={styles.right}>{d.reminder}</div>}
      {d.exam ? (
        <div className={styles.exams}>
          <ExamCard />
        </div>
      ) : (
        <div className={styles.runs}>
          <p>This day runs as</p>
          <ChipRow
            label="This day runs as"
            names={Object.keys(RUNS)}
            picked={Object.keys(RUNS).filter(isRun)}
            onPick={pickRun}
          />
        </div>
      )}
      {d.newLine && <div className={styles.new}>{d.newLine}</div>}
      {d.tasks.map(renderTask)}
    </aside>
  );
}

export function Timetable() {
  const { view, show } = useDesk();
  const [shown, setShown] = useState("Week");
  const isWeek = shown === "Week";

  function goBack() {
    show(view.previousWeek);
  }

  function goOn() {
    show(view.nextWeek);
  }

  return (
    <>
      <div className={styles.top}>
        <h1>{isWeek ? view.weekTitle : "Your semester"}</h1>
        {isWeek && (
          <>
            <Chevron side="left" label="Previous week" onClick={goBack} />
            <Chevron side="right" label="Next week" onClick={goOn} />
          </>
        )}
        <span className={styles.views}>
          <ChipRow label="View" names={["Week", "Semester"]} picked={shown} onPick={setShown} />
        </span>
      </div>
      <div className={styles.layout}>
        {isWeek ? (
          <div className={styles.week}>{view.week.map(renderDay)}</div>
        ) : (
          <div>
            <div className={styles.months}>{view.months.map(renderMonth)}</div>
            <div className={styles.legend}>
              <span>
                <i className={styles.classes} />
                Classes
              </span>
              <span>
                <i className={styles.paper} />
                Exam paper, with its slot
              </span>
              {view.labLabel && (
                <span>
                  <i className={styles.lab} />
                  {view.labLabel}
                </span>
              )}
              <span>Plain number means no classes</span>
            </div>
          </div>
        )}
        <DayPanel />
      </div>
    </>
  );
}
