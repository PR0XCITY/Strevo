import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import {
  deleteWish,
  moveWish,
  pickWish,
  saveWish,
  type BottleView,
  type EnjoyedView,
  type WishDraft,
  type WishView,
} from "../api";
import { Button } from "../components/Button";
import { Dots, Menu, type MenuItem, type MenuSpot } from "../components/Menu";
import { Sheet } from "../components/Sheet";
import { emptyWish, WishFields } from "../components/WishFields";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";
import list from "./WishesSheet.module.css";

interface RowProps {
  wish: WishView;
  isFirst: boolean;
  isLast: boolean;
  onEdit: (w: WishView) => void;
}

function WishRow({ wish: w, isFirst, isLast, onEdit }: RowProps) {
  const { view, act } = useDesk();
  const [spot, setSpot] = useState<MenuSpot | null>(null);
  const [isAsking, setAsking] = useState(false);
  const date = view.day.date;

  function pick() {
    void act(pickWish(date, w.id));
  }

  function edit() {
    onEdit(w);
  }

  function moveUp() {
    void act(moveWish(date, w.id, true));
  }

  function moveDown() {
    void act(moveWish(date, w.id, false));
  }

  function ask() {
    setAsking(true);
  }

  function keep() {
    setAsking(false);
  }

  async function remove() {
    if (!(await act(deleteWish(date, w.id)))) setAsking(false);
  }

  function closeMenu() {
    setSpot(null);
  }

  const items: MenuItem[] = [];
  if (!w.isHeld) items.push({ name: "Edit", onPick: edit });
  if (!isFirst) items.push({ name: "Move up", onPick: moveUp });
  if (!isLast) items.push({ name: "Move down", onPick: moveDown });
  if (!w.isHeld) items.push({ name: "Delete", onPick: ask });

  if (isAsking) {
    return (
      <div className={list.row}>
        <span className={list.text}>
          <b>Delete {w.name}?</b>
        </span>
        <Button kind="plain" size="small" onClick={keep}>
          Keep it
        </Button>
        <Button size="small" onClick={remove}>
          Delete it
        </Button>
      </div>
    );
  }

  return (
    <div className={list.row}>
      <button type="button" className={list.pick} aria-pressed={w.picked !== null} onClick={pick}>
        <span className={list.mark} aria-hidden="true" />
        <span className={list.text}>
          <b>{w.name}</b>
          <span>
            {w.detail}
            {w.picked && <span className={list.picked}>{w.picked}</span>}
          </span>
        </span>
      </button>
      {items.length > 0 && <Dots name={w.name} onOpen={setSpot} />}
      {spot && <Menu label={w.name} spot={spot} items={items} onClose={closeMenu} />}
    </div>
  );
}

function renderEnjoyed(e: EnjoyedView) {
  return (
    <div key={e.id} className={list.done}>
      <span>{e.name}</span>
      <span>{e.date}</span>
    </div>
  );
}

interface FormProps {
  first: WishDraft;
  onDone: () => void;
}

function WishForm({ first, onDone }: FormProps) {
  const { view, act } = useDesk();
  const [draft, setDraft] = useState(first);

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft({ ...draft, name: e.target.value });
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (await act(saveWish(view.day.date, draft))) onDone();
  }

  return (
    <form className={styles.form} onSubmit={save}>
      <input
        data-first
        className={styles.name}
        aria-label="Name"
        placeholder="What is it?"
        maxLength={200}
        value={draft.name}
        onChange={type}
      />
      <WishFields draft={draft} enjoy={first.id ? null : view.enjoy} onChange={setDraft} />
      <div className={styles.buttons}>
        <Button kind="primary" type="submit" disabled={!draft.name.trim()}>
          Save
        </Button>
        <Button onClick={onDone}>Back</Button>
      </div>
    </form>
  );
}

export function WishesSheet({ tier }: { tier: BottleView["tier"] }) {
  const { view, close } = useDesk();
  const [draft, setDraft] = useState<WishDraft | null>(null);

  function isShown(x: { tier: string }) {
    return x.tier === tier;
  }
  const l = view.wishes.find(isShown);
  if (!l) return null;
  const count = l.wishes.length;

  function edit(w: WishView) {
    setDraft({
      id: w.id,
      tier,
      name: w.name,
      place: w.place,
      timer_minutes: w.timerMinutes,
      once: w.once,
    });
  }

  function add() {
    setDraft(emptyWish(tier));
  }

  function leaveForm() {
    setDraft(null);
  }

  function renderWish(w: WishView, k: number) {
    return (
      <WishRow
        key={w.id}
        wish={w}
        isFirst={k === 0}
        isLast={k === count - 1}
        onEdit={edit}
      />
    );
  }

  if (draft) {
    return (
      <Sheet key="form" title={draft.id ? "Edit wish" : "Add a wish"} onClose={close}>
        <WishForm first={draft} onDone={leaveForm} />
      </Sheet>
    );
  }
  return (
    <Sheet key="list" title={l.title} onClose={close}>
      {l.lockNote && <p className={list.note}>{l.lockNote}</p>}
      {count > 0 ? (
        <div>{l.wishes.map(renderWish)}</div>
      ) : (
        <p className={styles.muted}>Add something worth filling this for</p>
      )}
      <div className={styles.buttons}>
        <Button kind={count ? "blue" : "primary"} data-first onClick={add}>
          + Add a wish
        </Button>
      </div>
      {l.enjoyed.length > 0 && (
        <section className={list.enjoyed}>
          <b>Enjoyed</b>
          {l.enjoyed.map(renderEnjoyed)}
        </section>
      )}
    </Sheet>
  );
}
