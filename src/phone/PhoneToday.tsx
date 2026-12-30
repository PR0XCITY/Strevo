import type { SlotView, TaskView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { DueList } from "../components/DueList";
import { ExamCard } from "../components/ExamCard";
import { Head } from "../components/Head";
import { Icon } from "../components/Icon";
import { KindPicker } from "../components/KindPicker";
import { Rack } from "../components/Rack";
import { SkippedLine } from "../components/SkippedLine";
import { hasNoWish, useDesk } from "../desk";
import { greet } from "../greeting";
import { measureShelf, pickShape } from "../shapes";
import { PhoneTask } from "./PhoneTask";
import styles from "./PhoneToday.module.css";

const SCALE = 0.78;
const REWARD_SCALE = 0.36;
const ON_SHELF = 3;

function Reward() {
  const { view, parties, openWishes } = useDesk();
  const d = view.day;
  const b = view.shelf[0];
  if (!b) return null;

  function openList() {
    openWishes("day");
  }

  const isEmpty = hasNoWish(view.wishes, "day");
  return (
    <div className={styles.reward}>
      <button className={styles.wish} onClick={openList}>
        <Bottle
          shape="rounded"
          scale={REWARD_SCALE}
          percent={d.percent}
          isWaving
          isLate
          isLit={d.isFull}
          isLifted={d.isFull}
          parties={parties}
        />
        <span>
          <b className={isEmpty ? styles.nextName : ""}>{b.name}</b>
          <span className={styles.detail}>
            {d.isFull && !isEmpty ? d.rewardLine : `${d.poured} of ${d.total} ml`}
          </span>
        </span>
      </button>
      {view.ahead && <span className={styles.ahead}>{view.ahead}</span>}
    </div>
  );
}

function FoodLine({ onPick }: { onPick: () => void }) {
  const { view } = useDesk();
  const f = view.food;
  const s = f?.slots.find(isNext);
  if (!f || !s || view.day.date !== view.today) return null;

  function isNext(x: SlotView) {
    return x.slot === f?.next;
  }

  return (
    <button className={styles.food} onClick={onPick}>
      <span>
        <b>{s.name}</b>
        <span className={styles.detail}>{f.line || s.detail}</span>
      </span>
      <Icon name="right" />
    </button>
  );
}

export function PhoneToday({ goTo }: { goTo: (id: string) => void }) {
  const { view, name, open } = useDesk();
  const d = view.day;

  function shapeOf(t: TaskView) {
    return pickShape(t, view.plan);
  }

  function renderTask(t: TaskView) {
    return <PhoneTask key={t.id} task={t} shape={shapeOf(t)} scale={SCALE} />;
  }

  function openAdd() {
    open("add");
  }

  function goFood() {
    goTo("food");
  }

  function lookBack() {
    open("review");
  }

  const shelves = [];
  for (let k = 0; k < d.tasks.length; k += ON_SHELF) {
    const l = d.tasks.slice(k, k + ON_SHELF);
    shelves.push(
      <Rack
        key={k}
        className={styles.rack}
        height={measureShelf(l.map(shapeOf), SCALE)}
        label="Tasks"
      >
        {l.map(renderTask)}
      </Rack>,
    );
  }

  const title = d.date === view.today ? greet(new Date().getHours(), name) : d.label;
  const line = (
    <>
      <div>{d.headline}</div>
      {d.reminder && <div className={styles.mark}>{d.reminder}</div>}
      {d.newLine && <div className={styles.mark}>{d.newLine}</div>}
      {view.review.isDue && (
        <button className={styles.lookBack} onClick={lookBack}>
          Take 2 minutes to look back at the week
        </button>
      )}
    </>
  );
  return (
    <>
      <Head title={title} line={line} />
      {shelves}
      {!d.tasks.length && !view.plan.skipped.length && (
        <div className={styles.empty}>
          <span>Nothing planned.</span>
          <Button onClick={openAdd}>Put something on the shelf</Button>
        </div>
      )}
      <SkippedLine />
      {d.dropLine && <p className={styles.dropped}>{d.dropLine}</p>}
      <Reward />
      <FoodLine onPick={goFood} />
      <KindPicker />
      {d.exam && <ExamCard />}
      {d.due.length > 0 && <DueList />}
    </>
  );
}
