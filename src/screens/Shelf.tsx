import { setAtHome, setEnjoy, type BottleView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { useDesk } from "../desk";
import styles from "./Shelf.module.css";

const SHAPES = {
  day: { size: "rounded", tint: "blue" },
  week: { size: "round", tint: "orange" },
  month: { size: "square", tint: "silver" },
} as const;

const PLACES = ["Away from home", "At home"];

function renderBottle(b: BottleView) {
  return (
    <div key={b.tier} className={styles.item}>
      <Bottle {...SHAPES[b.tier]} percent={b.percent} label={`${b.name}, ${b.percent}% full`} />
      <b>{b.name}</b>
      <span>{b.when}</span>
      <span className={`${styles.fill} ${b.isFull ? styles.full : ""}`}>
        {b.isFull ? "Full" : `${b.percent}% full`}
      </span>
    </div>
  );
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
    open("add");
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
