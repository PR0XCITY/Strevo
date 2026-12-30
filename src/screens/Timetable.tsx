import { useState, type CSSProperties } from "react";
import {
  runDayAs,
  toggleClass,
  toggleHoliday,
  type ClassSlot,
  type MonthDay,
  type MonthView,
  type TaskView,
  type View,
  type WeekDay,
  type Weekday,
} from "../api";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { ExamCard } from "../components/ExamCard";
import { Head } from "../components/Head";
import { IconButton } from "../components/IconButton";
import { Plank } from "../components/Plank";
import { useDesk } from "../desk";
import styles from "./Timetable.module.css";

export const RUNS: Record<string, Weekday | null> = {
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
      title={`${c.course}. ${c.isOff ? "Put this class back" : "Cancel this class"}`}
      aria-pressed={!c.isOff}
      onClick={flip}
    >
      <span>{c.start.replace(/^0/, "")}</span>
      <b>{c.course}</b>
      <span className={styles.room}>{c.isOff ? "Off" : c.room}</span>
    </button>
  );
}

function hasTags(d: WeekDay) {
  return d.exam !== null || d.classes.length > 0;
}

export function DayHead({ day: d }: { day: WeekDay }) {
  const { show } = useDesk();
  function pick() {
    show(d.date);
  }
  return (
    <button
      className={`${styles.head} ${d.isPicked ? styles.picked : ""}`}
      aria-pressed={d.isPicked}
      onClick={pick}
    >
      <b>{d.name}</b>
      <span>{d.short}</span>
    </button>
  );
}

function renderHead(d: WeekDay) {
  return <DayHead key={d.date} day={d} />;
}

function DayColumn({ day: d }: { day: WeekDay }) {
  const { show } = useDesk();

  function pick() {
    show(d.date);
  }

  function renderClass(c: ClassSlot) {
    return <ClassCard key={c.start + c.course} slot={c} date={d.date} />;
  }

  return (
    <div className={`${styles.day} ${d.isPicked ? styles.pickedDay : ""}`}>
      {d.exam && (
        <button
          className={`${styles.class} ${d.exam.hasPaper ? styles.exam : styles.off}`}
          title={d.exam.name}
          onClick={pick}
        >
          <span>
            {d.exam.exam}
            {d.exam.slot && `, slot ${d.exam.slot}`}
          </span>
          <b>{d.exam.hasPaper ? d.exam.name : "No paper"}</b>
        </button>
      )}
      {d.classes.map(renderClass)}
      {hasTags(d) && d.canClear && d.note && <div className={styles.note}>{d.note}</div>}
      {!hasTags(d) && (
        <button className={styles.none} onClick={pick}>
          <span>{d.note}</span>
          <b>Add</b>
        </button>
      )}
    </div>
  );
}

function renderDay(d: WeekDay) {
  return <DayColumn key={d.date} day={d} />;
}

function WeekShelf({ week }: { week: WeekDay[] }) {
  function widthOf(d: WeekDay, i: number) {
    return `minmax(0, ${i < 5 || hasTags(d) ? 115 : 66}fr)`;
  }
  const s = { "--days": week.map(widthOf).join(" ") } as CSSProperties;
  return (
    <div style={s}>
      <div className={styles.week}>{week.map(renderHead)}</div>
      <Plank />
      <div className={styles.week}>{week.map(renderDay)}</div>
    </div>
  );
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

export function renderMonth(m: MonthView) {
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

export function renderTask(t: TaskView) {
  return (
    <div key={t.id} className={styles.task}>
      <span title={t.name}>
        {t.name} {t.isNew && <i>New</i>}
      </span>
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

  function flip() {
    void act(toggleHoliday(d.date));
  }

  return (
    <aside className={styles.aside}>
      <h2>{d.label}</h2>
      <div className={styles.free}>{d.free}</div>
      {d.note && !d.exam && <div className={styles.right}>{d.note}</div>}
      {d.reminder && <div className={styles.right}>{d.reminder}</div>}
      <div className={styles.runs}>
        {d.exam ? (
          <ExamCard />
        ) : (
          <>
            <p>This day runs as</p>
            <ChipRow
              label="This day runs as"
              names={Object.keys(RUNS)}
              picked={Object.keys(RUNS).filter(isRun)}
              onPick={pickRun}
            />
          </>
        )}
      </div>
      <h3>On the shelf that day</h3>
      {d.newLine && <div className={styles.right}>{d.newLine}</div>}
      {d.tasks.map(renderTask)}
      {!d.tasks.length && <div className={styles.quiet}>Nothing planned.</div>}
      {d.canClear && (
        <Button className={styles.holiday} onClick={flip}>
          {d.isOff ? "Holiday. Put classes back" : "It's a holiday"}
        </Button>
      )}
    </aside>
  );
}

export function describeMonths(v: View) {
  const l = `${v.semester ? `${v.semester}. ` : ""}Papers glow, plain numbers are free days.`;
  return v.labLabel ? `${l} Outlined: ${v.labLabel}.` : l;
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
      <Head
        title={isWeek ? view.weekTitle : "Your semester"}
        line={
          isWeek
            ? "Click a class to cancel it. Clear a day and its time goes back on your shelf."
            : describeMonths(view)
        }
      >
        {isWeek && (
          <>
            <IconButton icon="left" label="Previous week" onClick={goBack} />
            <IconButton icon="right" label="Next week" onClick={goOn} />
          </>
        )}
        <ChipRow label="View" names={["Week", "Semester"]} picked={shown} onPick={setShown} />
      </Head>
      {!isWeek && <Plank className={styles.top} />}
      <div className={styles.layout}>
        {isWeek ? (
          <WeekShelf week={view.week} />
        ) : (
          <div className={styles.months}>{view.months.map(renderMonth)}</div>
        )}
        <DayPanel />
      </div>
    </>
  );
}
