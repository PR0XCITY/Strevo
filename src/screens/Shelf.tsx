import { claimReward, setAtHome, setEnjoy, type BottleView, type WishList, type WishView } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { Countdown } from "../components/Countdown";
import { Head } from "../components/Head";
import { Icon } from "../components/Icon";
import { Rack, RackLabel, Stand } from "../components/Rack";
import { WishPick } from "../components/WishPick";
import { hasNoWish, useDesk } from "../desk";
import { measureShelf, REWARD_SHAPES } from "../shapes";
import styles from "./Shelf.module.css";

const SCALES = { day: 1.36, week: 1.42, month: 1.2 };
export const PLACES = ["At home", "Away"];
const SHOWN = 4;

function heightOf(b: BottleView) {
  return measureShelf([REWARD_SHAPES[b.tier]], SCALES[b.tier], b.isOpen);
}

function Slot({ bottle: b }: { bottle: BottleView }) {
  const { view, act, openWishes } = useDesk();
  const isEmpty = hasNoWish(view.wishes, b.tier);
  const canOpen = b.isFull && !b.isOpen && !isEmpty;

  function openList() {
    openWishes(b.tier);
  }

  function claim() {
    void act(claimReward(view.day.date, b.tier));
  }

  return (
    <div className={styles.item}>
      <button
        className={styles.bottle}
        aria-label={`Wishes, ${b.name}`}
        title="See the list"
        onClick={openList}
      >
        <Stand isLit={canOpen || b.isOpen}>
          <Bottle
            shape={REWARD_SHAPES[b.tier]}
            scale={SCALES[b.tier]}
            percent={b.percent}
            label={`${b.name}, ${b.percent}% full`}
            isWaving
            isLit={canOpen || b.isOpen}
            isLifted={b.isOpen}
          />
        </Stand>
        <RackLabel>
          <b className={isEmpty && !b.isOpen ? styles.ask : ""}>{b.name}</b>
        </RackLabel>
      </button>
      {canOpen ? (
        <Button className={styles.open} onClick={claim}>
          Open it
        </Button>
      ) : (
        <span className={`${styles.when} ${b.isOpen ? styles.full : ""}`}>
          {b.ends ? <Countdown key={b.ends} ends={b.ends} /> : slotText(b)}
        </span>
      )}
    </div>
  );
}

function slotText(b: BottleView) {
  if (b.isOpen) return "Opened";
  return b.tier === "day" ? `${b.percent}% full` : b.when;
}

function renderBottle(b: BottleView) {
  return <Slot key={b.tier} bottle={b} />;
}

function renderWish(w: WishView) {
  return <WishPick key={w.id} wish={w} isShort />;
}

function Wishes({ list: l }: { list: WishList }) {
  const { addWish, openWishes } = useDesk();

  function add() {
    addWish(l.tier);
  }

  function openList() {
    openWishes(l.tier);
  }

  return (
    <section>
      <h2>{l.title}</h2>
      {l.wishes.slice(0, SHOWN).map(renderWish)}
      {l.lockNote && <p className={styles.note}>{l.lockNote}</p>}
      <div className={styles.links}>
        <button aria-label={`Add a wish, ${l.title}`} onClick={add}>
          Add a wish
        </button>
        {l.wishes.length > SHOWN && (
          <button aria-label={`See all, ${l.title}`} onClick={openList}>
            See all {l.wishes.length}
          </button>
        )}
      </div>
    </section>
  );
}

function renderList(l: WishList) {
  return <Wishes key={l.tier} list={l} />;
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
      <span>{name}</span>
      <button aria-label={`Remove ${name}`} title="Remove" onClick={remove}>
        <Icon name="close" />
      </button>
    </span>
  );
}

function renderLiked(n: string) {
  return <Liked key={n} name={n} />;
}

export function Enjoyed() {
  const { view, open } = useDesk();
  function openAdd() {
    open("enjoy");
  }
  return (
    <div className={styles.enjoy}>
      <span>Things you enjoy</span>
      {view.enjoy.map(renderLiked)}
      <Button onClick={openAdd}>Add another</Button>
    </div>
  );
}

export function Shelf() {
  const { view, act } = useDesk();

  function pickPlace(n: string) {
    void act(setAtHome(view.day.date, n === PLACES[0]));
  }

  return (
    <>
      <Head title="Your shelf" line="A bottle opens when it's full. Not before.">
        {view.hasPlaces && (
          <ChipRow
            label="Where you are"
            names={PLACES}
            picked={PLACES[view.atHome ? 0 : 1] ?? ""}
            onPick={pickPlace}
          />
        )}
      </Head>
      <Rack height={Math.max(...view.shelf.map(heightOf))} label="Rewards">
        {view.shelf.map(renderBottle)}
      </Rack>
      <div className={styles.lists}>{view.wishes.map(renderList)}</div>
      <Enjoyed />
    </>
  );
}
