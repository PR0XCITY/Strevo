import type { KindDay, TaskView, WeekDay } from "../api";
import { Bottle } from "../components/Bottle";
import { Head } from "../components/Head";
import { IconButton } from "../components/IconButton";
import { KindChips } from "../components/KindPicker";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import { measureShelf } from "../shapes";
import { DayHead, renderTask } from "./Timetable";
import styles from "./Week.module.css";

const SCALE = 0.62;

function DaySlot({ day: d, kind: k }: { day: WeekDay; kind: KindDay }) {
  const { show } = useDesk();

  function pick() {
    show(d.date);
  }

  return (
    <div className={styles.slot}>
      <button className={styles.day} aria-label={`${d.short}, ${k.amount}`} onClick={pick}>
        <Stand isLit={d.isPicked}>
          <Bottle shape="rounded" scale={SCALE} percent={d.percent} isLit={d.isPicked} />
        </Stand>
        <RackLabel>
          <b>{k.amount}</b>
          <span className={styles.session}>{k.session}</span>
        </RackLabel>
      </button>
      <KindChips
        date={d.date}
        kind={k.kind}
        canChange={k.canChange}
        label={`${d.name}, what kind of day`}
        isStacked
      />
    </div>
  );
}

function renderHead(d: WeekDay) {
  return <DayHead key={d.date} day={d} />;
}

export function Week() {
  const { view, show } = useDesk();
  const k = view.kinds;
  const d = view.day;
  if (!k) return null;

  function goBack() {
    show(view.previousWeek);
  }

  function goOn() {
    show(view.nextWeek);
  }

  function renderSlot(w: WeekDay, i: number) {
    const x = k?.week[i];
    return x && <DaySlot key={w.date} day={w} kind={x} />;
  }

  const list: TaskView[] = d.tasks;
  return (
    <>
      <Head
        title={view.weekTitle}
        line="Plans change. Tell Strevo what kind of day it is and the plan follows."
      >
        <IconButton icon="left" label="Previous week" onClick={goBack} />
        <IconButton icon="right" label="Next week" onClick={goOn} />
      </Head>
      <div className={styles.layout}>
        <div>
          <div className={styles.heads}>{view.week.map(renderHead)}</div>
          <Rack className={styles.rack} height={measureShelf(["rounded"], SCALE)} label="This week">
            {view.week.map(renderSlot)}
          </Rack>
        </div>
        <aside>
          <h2>{d.label}</h2>
          <p className={styles.line}>{k.line}</p>
          {d.newLine && <p className={styles.mark}>{d.newLine}</p>}
          <h3 className={styles.title}>On the shelf that day</h3>
          {list.map(renderTask)}
          {!list.length && <p className={styles.line}>Nothing planned.</p>}
        </aside>
      </div>
    </>
  );
}
