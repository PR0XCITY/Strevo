import {
  bringBackTask,
  claimReward,
  skipTask,
  toggleClass,
  toggleHoliday,
  type BottleView,
  type ClassSlot,
  type TaskView,
} from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { Countdown } from "../components/Countdown";
import { DueList } from "../components/DueList";
import { ExamCard } from "../components/ExamCard";
import { GoalList } from "../components/GoalList";
import { Head } from "../components/Head";
import { KindPicker } from "../components/KindPicker";
import { Rack, Stand } from "../components/Rack";
import { SkippedLine } from "../components/SkippedLine";
import { TaskBottle } from "../components/TaskBottle";
import { YearStrip } from "../components/YearStrip";
import { hasNoWish, useDesk } from "../desk";
import { greet } from "../greeting";
import { measureShelf, pickShape, REWARD_SHAPES } from "../shapes";
import { splitShelves } from "../shelves";
import styles from "./Today.module.css";

const TASK_SCALES = { roomy: 1, classes: 0.86, small: 0.62 };
const REWARD_SCALES = { roomy: 0.48, small: 0.4 };

function ClassTag({ slot: c }: { slot: ClassSlot }) {
  const { view, act } = useDesk();
  function flip() {
    void act(toggleClass(view.day.date, c.start, c.course));
  }
  return (
    <button
      className={`${styles.class} ${c.isOff ? styles.off : ""}`}
      title={`${c.course}. ${c.isOff ? "Put this class back" : "Cancel this class"}`}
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
  return <ClassTag key={c.start + c.course} slot={c} />;
}

function College() {
  const { view, act } = useDesk();
  const d = view.day;
  function flip() {
    void act(toggleHoliday(d.date));
  }
  if (view.kinds) {
    return (
      <div className={styles.kinds}>
        <KindPicker />
      </div>
    );
  }
  if (!d.exam && !d.classes.length) return null;
  return (
    <section className={styles.college}>
      <div className={styles.classes}>{d.exam ? <ExamCard /> : d.classes.map(renderClass)}</div>
      <div className={styles.free}>
        {!d.exam && d.note && <div className={styles.note}>{d.note}</div>}
        <div>{d.free}</div>
        {d.canClear && (
          <Button onClick={flip}>{d.isOff ? "Holiday. Put classes back" : "It's a holiday"}</Button>
        )}
      </div>
    </section>
  );
}

function RewardBottle({ bottle: b, scale }: { bottle: BottleView; scale: number }) {
  const { view, parties, openWishes } = useDesk();
  const d = view.day;
  const isDay = b.tier === "day";
  const isEmpty = hasNoWish(view.wishes, b.tier);

  function openList() {
    openWishes(b.tier);
  }

  const amount = `${d.poured} of ${d.total} ml`;
  const progress = !isDay
    ? b.when
    : !d.isOpen
      ? "This day has not started yet."
      : isEmpty || !d.isFull
        ? `${amount} today`
        : d.rewardLine;
  return (
    <button
      className={styles.reward}
      aria-label={isEmpty ? b.name : `${b.name}, ${progress}`}
      title={isDay ? d.rewardLine : b.name}
      onClick={openList}
    >
      <Stand>
        <Bottle
          shape={REWARD_SHAPES[b.tier]}
          scale={scale}
          percent={isDay ? d.percent : b.percent}
          label={isDay ? amount : `${b.percent}% full`}
          isWaving
          isLate
          isLit={isDay && d.isFull}
          isLifted={isDay && d.isFull}
          parties={isDay ? parties : 0}
        />
      </Stand>
      <span className={styles.rewardText}>
        <b className={isEmpty ? styles.ask : ""}>{b.name}</b>
        <span>{progress}</span>
      </span>
    </button>
  );
}

export function NextButton() {
  const { view, act, pour, focusOn } = useDesk();
  const d = view.day;
  const b = view.shelf[0];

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

  if (d.nextTask) {
    return d.isOpen ? (
      <Button kind="main" title={d.nextTask.label} onClick={pourNext}>
        {d.nextTask.label}
      </Button>
    ) : null;
  }
  if (b?.isFull && !b.isOpen && !hasNoWish(view.wishes, "day")) {
    return (
      <Button kind="main" onClick={claim}>
        {b.isTimed ? "Start" : "Open"}: {b.name}
      </Button>
    );
  }
  if (!b?.ends) return null;
  return (
    <div className={styles.running}>
      <Countdown key={b.ends} ends={b.ends} />
    </div>
  );
}

function Lines() {
  const { view, open } = useDesk();
  const d = view.day;

  function lookBack() {
    open("review");
  }

  const isBare = !d.exam && !d.classes.length && !view.kinds;
  const says = [d.headline, d.nextTask ? `If you leave it: ${d.cost}` : d.cost];
  const about = isBare && !d.headline.startsWith(d.note || " ") ? `${d.note}. ${d.free}.` : "";
  return (
    <>
      <div>{says.join(" ")}</div>
      {about && <div>{about}</div>}
      {d.reminder && <div className={styles.note}>{d.reminder}</div>}
      {d.newLine && <div className={styles.note}>{d.newLine}</div>}
      {view.review.isDue && (
        <button className={styles.lookBack} onClick={lookBack}>
          Sunday. Take 2 minutes to look back at the week
        </button>
      )}
    </>
  );
}

export function Today() {
  const { view, name, drops, dropTask, isFresh, pour, act, focusOn, say, editTask, removeTask, open } =
    useDesk();
  const d = view.day;
  const isBusy = d.tasks.length > 6;
  const hasTags = d.classes.length > 0 || d.exam !== null || view.kinds !== null;
  const scale = TASK_SCALES[isBusy ? "small" : hasTags ? "classes" : "roomy"];
  const rewardScale = REWARD_SCALES[isBusy || hasTags ? "small" : "roomy"];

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

  function renderTask(t: TaskView) {
    return (
      <TaskBottle
        key={t.id}
        task={t}
        shape={shapeOf(t)}
        scale={scale}
        isNext={d.isOpen && t.id === d.nextTask?.id}
        isOpen={d.isOpen}
        freshIndex={isFresh ? d.tasks.indexOf(t) : null}
        drops={t.id === dropTask ? drops : 0}
        items={menuFor(t)}
        onPour={pour}
        onFocus={focusOn}
      />
    );
  }

  function shapeOf(t: TaskView) {
    return pickShape(t, view.plan);
  }

  function renderShelf(l: TaskView[], i: number) {
    return (
      <Rack key={i} height={measureShelf(l.map(shapeOf), scale)} label="Tasks">
        {l.map(renderTask)}
      </Rack>
    );
  }

  function renderReward(b: BottleView) {
    return <RewardBottle key={b.tier} bottle={b} scale={rewardScale} />;
  }

  function openAdd() {
    open("add");
  }

  const title = d.date === view.today ? greet(new Date().getHours(), name) : d.label;

  return (
    <>
      <Head title={title} line={<Lines />}>
        <NextButton />
      </Head>
      {splitShelves(d.tasks).map(renderShelf)}
      {!d.tasks.length && !view.plan.skipped.length && (
        <div className={styles.empty}>
          Nothing planned. <Button onClick={openAdd}>Put something on the shelf</Button>
        </div>
      )}
      <SkippedLine />
      {d.dropLine && <div className={styles.dropped}>{d.dropLine}</div>}
      <Rack
        height={measureShelf(Object.values(REWARD_SHAPES), rewardScale, d.isFull)}
        label="Rewards"
        className={styles.rewards}
      >
        {view.shelf.map(renderReward)}
      </Rack>
      <College />
      <section className={styles.bottom}>
        <YearStrip year={view.year} />
        <div className={styles.side}>
          <DueList />
          <GoalList goals={view.goals} />
        </div>
      </section>
    </>
  );
}
