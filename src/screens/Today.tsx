import { bringBackTask, claimReward, skipTask, toggleClass, toggleHoliday, type ClassSlot, type TaskView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Countdown } from "../components/Countdown";
import { DueList } from "../components/DueList";
import { ExamCard } from "../components/ExamCard";
import { GoalList } from "../components/GoalList";
import { SkippedLine } from "../components/SkippedLine";
import { TaskRow } from "../components/TaskRow";
import { YearStrip } from "../components/YearStrip";
import { hasNoWish, useDesk } from "../desk";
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
  const { view, drops, parties, isFresh, pour, act, open, focusOn, say, editTask, removeTask, openWishes } =
    useDesk();
  const d = view.day;
  const b = view.shelf[0];

  async function skip(t: TaskView) {
    if (!(await act(skipTask(d.date, t.id)))) return;
    function undo() {
      void act(bringBackTask(d.date, t.id));
    }
    say(`Skipped: ${t.name}`, undo);
  }

  function menuFor(t: TaskView) {
    const m = view.plan.menus[t.id];
    const f = m?.form;
    const l = [];
    if (m?.canSkip) {
      l.push({
        name: d.date === view.today ? "Not today" : "Not this day",
        onPick: function skipIt() {
          void skip(t);
        },
      });
    }
    if (f) {
      l.push(
        {
          name: "Edit",
          onPick: function edit() {
            editTask(f, null);
          },
        },
        {
          name: "Remove from my plan",
          onPick: function remove() {
            removeTask(f);
          },
        },
      );
    }
    return l;
  }

  function renderTask(t: TaskView, i: number) {
    return (
      <TaskRow
        key={t.id}
        task={t}
        isOpen={d.isOpen}
        freshIndex={isFresh ? i : null}
        items={menuFor(t)}
        onPour={pour}
        onFocus={focusOn}
      />
    );
  }

  function isNext(t: TaskView) {
    return t.id === d.nextTask?.id;
  }

  function pourNext() {
    const t = d.tasks.find(isNext);
    if (t?.focus) focusOn(t);
    else if (t) pour(t, 1);
  }

  function claim() {
    void act(claimReward(d.date, "day"));
  }

  function openList() {
    openWishes("day");
  }

  function lookBack() {
    open("review");
  }

  const canClaim = b?.isFull && !b.isOpen && !hasNoWish(view.wishes, "day");
  const hasButton = d.isOpen && (d.nextTask !== null || canClaim || Boolean(b?.ends));

  return (
    <>
      <div className={styles.columns}>
        <div className={styles.tasks}>
          <h1>{d.headline}</h1>
          {view.review.isDue && (
            <button className={styles.lookBack} onClick={lookBack}>
              Sunday. Take 2 minutes to look back at the week
            </button>
          )}
          {d.newLine && <div className={styles.new}>{d.newLine}</div>}
          {d.tasks.map(renderTask)}
          <SkippedLine />
          {d.dropLine && <div className={styles.dropped}>{d.dropLine}</div>}
          {!d.tasks.length && !view.plan.skipped.length && (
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
          {!d.nextTask && canClaim && (
            <button className={styles.next} onClick={claim}>
              {b.isTimed ? "Start" : "Open"}: {b.name}
            </button>
          )}
          {!d.nextTask && b?.ends && (
            <div className={styles.running}>
              <Countdown key={b.ends} ends={b.ends} />
            </div>
          )}
          {d.isOpen && !b?.isOpen && hasNoWish(view.wishes, "day") ? (
            <button className={styles.ask} onClick={openList}>
              {d.rewardLine}
            </button>
          ) : (
            <div className={styles.reward}>
              {d.isOpen ? d.rewardLine : "This day has not started yet."}
            </div>
          )}
          {!hasButton && <div className={styles.still} />}
        </div>
        <div className={styles.side}>
          <College />
          <DueList />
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
