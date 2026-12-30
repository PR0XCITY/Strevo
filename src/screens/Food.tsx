import type { SlotView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { FoodFound, FoodIdeas, FoodList, FoodSums } from "../components/FoodParts";
import { Head } from "../components/Head";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { useDesk } from "../desk";
import { picksIn, SLOT_SHAPES, slotWord } from "../food";
import { measureShelf } from "../shapes";
import styles from "./Food.module.css";

const SCALE = 0.86;

function SlotBottle({ slot: s }: { slot: SlotView }) {
  const { view, openMeal } = useDesk();
  const f = view.food;
  const isNext = f?.next === s.slot;

  function look() {
    if (f) openMeal(s.slot, picksIn(f, s.slot));
  }

  return (
    <button
      className={`${styles.slot} ${s.isFull ? styles.full : ""} ${isNext ? styles.next : ""}`}
      disabled={!f?.isOpen}
      aria-label={`${s.name}, ${s.detail}${s.energy ? `, ${s.energy}` : ""}`}
      title={s.detail}
      onClick={look}
    >
      <Stand isLit={isNext}>
        <Bottle
          shape={SLOT_SHAPES[s.slot]}
          scale={SCALE}
          percent={s.isFull ? 100 : 0}
          isLit={isNext}
          isWaving
        />
      </Stand>
      <RackLabel>
        <b>{s.name}</b>
        <span>{s.detail}</span>
      </RackLabel>
    </button>
  );
}

function renderSlot(s: SlotView) {
  return <SlotBottle key={s.slot} slot={s} />;
}

export function Food() {
  const { view, openMeal, open } = useDesk();
  const f = view.food;
  if (!f) return null;

  function isNext(s: SlotView) {
    return s.slot === f?.next;
  }

  const next = f.slots.find(isNext);

  const hasIdeas = f.next !== null || f.offer !== null;

  function logNext() {
    if (next) openMeal(next.slot, []);
  }

  function openFile() {
    open("foodfile");
  }

  return (
    <>
      <Head title={f.title} line={f.line}>
        {f.isEmpty ? (
          <Button onClick={openFile}>Bring in a list</Button>
        ) : (
          next && (
            <Button kind="main" onClick={logNext}>
              Log {slotWord(next.slot)}
            </Button>
          )
        )}
      </Head>
      <Rack height={measureShelf(Object.values(SLOT_SHAPES), SCALE)} label="Meals" className={styles.shelf}>
        {f.slots.map(renderSlot)}
      </Rack>
      <div className={styles.parts}>
        <div className={styles.main}>
          <FoodFound />
          {hasIdeas ? <FoodIdeas /> : <FoodList />}
        </div>
        <div className={styles.side}>
          <FoodSums />
        </div>
      </div>
      {hasIdeas && (
        <div className={styles.list}>
          <FoodList />
        </div>
      )}
    </>
  );
}
