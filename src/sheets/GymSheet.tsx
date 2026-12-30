import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import {
  addExercise,
  moveExercise,
  removeExercise,
  renameExercise,
  type ExerciseView,
} from "../api";
import { Button } from "../components/Button";
import { Dots, Menu, type MenuItem, type MenuSpot } from "../components/Menu";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import body from "./BodySheets.module.css";
import styles from "./sheets.module.css";

const MOST_NAME = 60;

interface RowProps {
  exercise: ExerciseView;
  isFirst: boolean;
  isLast: boolean;
}

function ListedRow({ exercise: x, isFirst, isLast }: RowProps) {
  const { view, act, say } = useDesk();
  const [spot, setSpot] = useState<MenuSpot | null>(null);
  const [name, setName] = useState<string | null>(null);
  const date = view.day.date;

  function rename() {
    setName(x.name);
  }

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function stop() {
    setName(null);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (name?.trim() && (await act(renameExercise(date, x.id, name)))) stop();
  }

  function moveUp() {
    void act(moveExercise(date, x.id, true));
  }

  function moveDown() {
    void act(moveExercise(date, x.id, false));
  }

  async function remove() {
    if (!(await act(removeExercise(date, x.id)))) return;
    function undo() {
      void act(addExercise(date, x.name));
    }
    say(`${x.name} is off the list. Its sets are kept.`, undo);
  }

  function closeMenu() {
    setSpot(null);
  }

  const items: MenuItem[] = [{ name: "Rename", onPick: rename }];
  if (!isFirst) items.push({ name: "Move up", onPick: moveUp });
  if (!isLast) items.push({ name: "Move down", onPick: moveDown });
  items.push({ name: "Remove", onPick: remove });

  if (name !== null) {
    return (
      <form className={styles.address} onSubmit={save}>
        <input
          autoFocus
          aria-label={`New name for ${x.name}`}
          maxLength={MOST_NAME}
          value={name}
          onChange={type}
        />
        <Button type="submit" disabled={!name.trim()}>
          Save
        </Button>
        <Button kind="plain" onClick={stop}>
          Cancel
        </Button>
      </form>
    );
  }
  return (
    <div className={body.row}>
      <b>{x.name}</b>
      <Dots name={x.name} onOpen={setSpot} />
      {spot && <Menu label={x.name} spot={spot} items={items} onClose={closeMenu} />}
    </div>
  );
}

export function GymSheet() {
  const { view, act, close } = useDesk();
  const [name, setName] = useState("");
  const l = view.gym.exercises;

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  async function add(e: SyntheticEvent) {
    e.preventDefault();
    if (name.trim() && (await act(addExercise(view.day.date, name)))) setName("");
  }

  function renderRow(x: ExerciseView, k: number) {
    return <ListedRow key={x.id} exercise={x} isFirst={k === 0} isLast={k === l.length - 1} />;
  }

  return (
    <Sheet title="Your exercises" isTall={l.length > 6} onClose={close}>
      <form className={styles.address} onSubmit={add}>
        <input
          data-first
          aria-label="New exercise"
          placeholder="Name an exercise"
          maxLength={MOST_NAME}
          value={name}
          onChange={type}
        />
        <Button type="submit" disabled={!name.trim()}>
          Add
        </Button>
      </form>
      {l.length > 0 ? (
        <div>{l.map(renderRow)}</div>
      ) : (
        <span className={styles.muted}>Nothing here yet.</span>
      )}
      {view.gym.isLocked && (
        <span className={styles.muted}>
          You can keep the list ready. Sets wait until you unlock weights.
        </span>
      )}
    </Sheet>
  );
}
