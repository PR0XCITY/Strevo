import { claimReward, setAtHome, type BottleView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { Countdown } from "../components/Countdown";
import { Head } from "../components/Head";
import { Plank } from "../components/Plank";
import { hasNoWish, useDesk } from "../desk";
import { Enjoyed, PLACES } from "../screens/Shelf";
import { REWARD_SHAPES } from "../shapes";
import styles from "./PhoneShelf.module.css";

const SCALES = { day: 0.78, week: 0.8, month: 0.68 };

function Row({ bottle: b }: { bottle: BottleView }) {
  const { view, act, openWishes } = useDesk();
  const isEmpty = hasNoWish(view.wishes, b.tier);
  const canOpen = b.isFull && !b.isOpen && !isEmpty;

  function openList() {
    openWishes(b.tier);
  }

  function claim() {
    void act(claimReward(view.day.date, b.tier));
  }

  const amount = b.tier === "day" ? `${view.day.poured} of ${view.day.total} ml today` : b.when;
  return (
    <section>
      <div className={styles.row}>
        <button className={styles.bottle} aria-label={`Wishes, ${b.name}`} onClick={openList}>
          <Bottle
            shape={REWARD_SHAPES[b.tier]}
            scale={SCALES[b.tier]}
            percent={b.percent}
            isWaving
            isLit={canOpen || b.isOpen}
            isLifted={b.isOpen}
          />
        </button>
        <div className={styles.text}>
          <b>{b.name}</b>
          <span>
            {b.ends ? <Countdown key={b.ends} ends={b.ends} /> : b.isOpen ? "Opened" : amount}
          </span>
          {canOpen ? (
            <Button onClick={claim}>Open it</Button>
          ) : (
            <button className={styles.link} aria-label={`See wishes, ${b.name}`} onClick={openList}>
              {isEmpty ? "Add a wish" : "See wishes"}
            </button>
          )}
        </div>
      </div>
      <Plank />
    </section>
  );
}

function renderRow(b: BottleView) {
  return <Row key={b.tier} bottle={b} />;
}

export function PhoneShelf() {
  const { view, act } = useDesk();

  function pickPlace(n: string) {
    void act(setAtHome(view.day.date, n === PLACES[0]));
  }

  return (
    <>
      <Head title="Your shelf" line="A bottle opens when it is full." />
      {view.hasPlaces && (
        <ChipRow
          label="Where you are"
          names={PLACES}
          picked={PLACES[view.atHome ? 0 : 1] ?? ""}
          onPick={pickPlace}
        />
      )}
      {view.shelf.map(renderRow)}
      <Enjoyed />
    </>
  );
}
