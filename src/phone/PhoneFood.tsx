import type { SlotView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { FoodFound, FoodIdeas, FoodList, FoodSums } from "../components/FoodParts";
import { Head } from "../components/Head";
import { Plank } from "../components/Plank";
import { useDesk } from "../desk";
import { picksIn, SLOT_SHAPES, useHadIt } from "../food";
import styles from "./PhoneFood.module.css";

const SCALE = 0.24;

function Slot({ slot: s }: { slot: SlotView }) {
  const { view, openMeal } = useDesk();
  const hadIt = useHadIt();
  const f = view.food;
  const isNext = f?.next === s.slot;

  function look() {
    if (f) openMeal(s.slot, picksIn(f, s.slot));
  }

  function log() {
    if (s.usual) void hadIt(s.slot, s.usual);
  }

  return (
    <div className={`${styles.row} ${isNext ? styles.next : ""}`}>
      <button className={styles.meal} disabled={!f?.isOpen} onClick={look}>
        <span className={styles.bottle}>
          <Bottle shape={SLOT_SHAPES[s.slot]} scale={SCALE} percent={s.isFull ? 100 : 0} isLit={isNext} />
        </span>
        <span className={styles.text}>
          <b>{s.name}</b>
          <span>{s.detail}</span>
        </span>
        {s.energy && <span className={styles.energy}>{s.energy}</span>}
      </button>
      {!s.isFull &&
        f?.isOpen &&
        (s.usual ? (
          <Button aria-label={`Had it, ${s.name}`} onClick={log}>
            Had it
          </Button>
        ) : (
          <Button kind={isNext ? "soft" : "plain"} aria-label={`Log ${s.name}`} onClick={look}>
            Log
          </Button>
        ))}
    </div>
  );
}

function renderSlot(s: SlotView) {
  return <Slot key={s.slot} slot={s} />;
}

export function PhoneFood() {
  const { view } = useDesk();
  const f = view.food;
  if (!f) return <Head title="Food is off" line="You can switch it on in Settings." />;
  return (
    <>
      <Head title={f.title} line={f.line} />
      <FoodFound />
      {f.slots.map(renderSlot)}
      <Plank className={styles.plank} />
      <div className={styles.parts}>
        <FoodSums />
        <FoodIdeas />
        <FoodList />
      </div>
    </>
  );
}
