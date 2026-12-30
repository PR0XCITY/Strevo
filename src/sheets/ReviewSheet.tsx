import { saveReview, type WeekDay } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { measureShelf } from "../shapes";
import styles from "./ReviewSheet.module.css";

const SCALE = 0.4;

function renderDay(d: WeekDay) {
  return (
    <div key={d.date} className={styles.day}>
      <Stand>
        <Bottle
          shape="rounded"
          scale={SCALE}
          percent={d.percent}
          label={`${d.short}, ${d.percent}% full`}
        />
      </Stand>
      <RackLabel>
        <span>{d.name}</span>
      </RackLabel>
    </div>
  );
}

function readName(w: { name: string }) {
  return w.name;
}

export function ReviewSheet() {
  const { view, act, close } = useDesk();
  const r = view.review;

  function pick(why: string) {
    void act(saveReview(view.day.date, why));
  }

  function isPicked(w: { name: string }) {
    return w.name === r.why;
  }

  const fix = r.whys.find(isPicked)?.fix;
  return (
    <Sheet title="Your week" width={500} onClose={close}>
      <Rack height={measureShelf(["rounded"], SCALE)} className={styles.week}>
        {view.week.map(renderDay)}
      </Rack>
      <div className={styles.lines}>
        <b>{r.line}</b>
        <br />
        {r.skipped}
      </div>
      <b>What got in the way?</b>
      <ChipRow
        label="What got in the way?"
        names={r.whys.map(readName)}
        picked={r.why ?? ""}
        onPick={pick}
      />
      {fix && (
        <>
          <div className={styles.fix} role="status">
            <b>Next week</b>
            {fix}
          </div>
          <Button kind="main" isWide onClick={close}>
            Got it, start fresh
          </Button>
        </>
      )}
    </Sheet>
  );
}
