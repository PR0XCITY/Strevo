import { claimReward, setAtHome, setEnjoy, type BottleView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { Countdown } from "../components/Countdown";
import { useDesk } from "../desk";
import styles from "./Shelf.module.css";

const SHAPES = {
  day: { size: "rounded", tint: "blue" },
  week: { size: "round", tint: "orange" },
  month: { size: "square", tint: "silver" },
} as const;

const PLACES = ["Away from home", "At home"];

function Slot({ bottle: b }: { bottle: BottleView }) {
  const { view, act } = useDesk();
  function claim() {
    void act(claimReward(view.day.date, b.tier));
  }
  return (
    <div className={`${styles.item} ${styles[b.tier]}`}>
      <Bottle {...SHAPES[b.tier]} percent={b.percent} label={`${b.name}, ${b.percent}% full`} isLifted={b.isOpen} />
      <b>{b.name}</b>
      <span>{b.when}</span>
      {b.isFull && !b.isOpen ? (
        <button className={styles.open} onClick={claim}>
          Open it
        </button>
      ) : (
        <span className={`${styles.fill} ${b.isOpen ? styles.full : ""}`}>
          {b.ends ? <Countdown key={b.ends} ends={b.ends} /> : slotText(b)}
        </span>
      )}
    </div>
  );
}

function slotText(b: BottleView) {
  return b.isOpen ? "Opened" : `${b.percent}% full`;
}

function renderBottle(b: BottleView) {
  return <Slot key={b.tier} bottle={b} />;
}

function Liked({ name }: { name: string }) {
  const { view, act } = useDesk();
  function isOther(s: string) {
    return s !== name;
  }
  function remove() {
    void act(setEnjoy(view.day.date, view.enjoy.filter(isOther)));
  }
  return (
    <span className={styles.liked}>
      {name}
      <button className={styles.remove} aria-label={`Remove ${name}`} onClick={remove}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M1 1 L9 9 M9 1 L1 9" stroke="currentColor" strokeWidth="1.5" />
        </svg>
      </button>
    </span>
  );
}

function renderLiked(n: string) {
  return <Liked key={n} name={n} />;
}

export function Shelf() {
  const { view, act, open } = useDesk();

  function pickPlace(n: string) {
    void act(setAtHome(view.day.date, n === PLACES[1]));
  }

  function openRewards() {
    open("rewards");
  }

  function openAdd() {
    open("enjoy");
  }

  return (
    <>
      <div className={styles.top}>
        <div>
          <h1>Your shelf</h1>
          <div className={styles.lead}>A bottle opens when it's full. Not before.</div>
        </div>
        <div className={styles.places}>
          {view.rewards.day_home && (
            <ChipRow
              label="Where you are"
              names={PLACES}
              picked={PLACES[view.atHome ? 1 : 0] ?? ""}
              onPick={pickPlace}
            />
          )}
          <Button size="small" onClick={openRewards}>
            Change rewards
          </Button>
        </div>
      </div>
      <div className={styles.shelf}>{view.shelf.map(renderBottle)}</div>
      <div className={styles.enjoy}>
        <b>Things you enjoy</b>
        {view.enjoy.map(renderLiked)}
        <button className={styles.more} onClick={openAdd}>
          + Add another
        </button>
      </div>
    </>
  );
}
