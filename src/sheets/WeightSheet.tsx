import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { deleteWeight, saveWeight, type WeightEntry } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { readNumber, writeNumber } from "../numbers";
import body from "./BodySheets.module.css";
import styles from "./sheets.module.css";

interface RowProps {
  entry: WeightEntry;
  isPicked: boolean;
  onEdit: (e: WeightEntry) => void;
  onGone: (e: WeightEntry) => void;
}

function EntryRow({ entry: e, isPicked, onEdit, onGone }: RowProps) {
  const { view, act, say } = useDesk();

  function edit() {
    onEdit(e);
  }

  async function remove() {
    const d = view.day.date;
    if (!(await act(deleteWeight(d, e.date)))) return;
    onGone(e);
    function undo() {
      void act(saveWeight(d, e.date, e.kg));
    }
    say(`${e.label} is removed`, undo);
  }

  return (
    <div className={`${body.row} ${isPicked ? body.picked : ""}`}>
      <span className={body.date}>{e.label}</span>
      <b>{e.text}</b>
      <Button kind="plain" aria-label={`Edit ${e.label}`} onClick={edit}>
        Edit
      </Button>
      <Button kind="plain" aria-label={`Delete ${e.label}`} onClick={remove}>
        Delete
      </Button>
    </div>
  );
}

export function WeightSheet() {
  const { view, act, close } = useDesk();
  const { entries, first } = view.weight;

  function kgOn(date: string) {
    for (const e of entries) if (e.date === date) return e.kg;
    return null;
  }

  const [date, setDate] = useState(first);
  const [text, setText] = useState(writeNumber(kgOn(first)));
  const kg = readNumber(text);

  function labelOf(d: string) {
    if (d === view.today) return "today";
    for (const e of entries) if (e.date === d) return e.label;
    return view.day.label;
  }

  function type(e: ChangeEvent<HTMLInputElement>) {
    setText(e.target.value);
  }

  function edit(e: WeightEntry) {
    setDate(e.date);
    setText(writeNumber(e.kg));
    document.getElementById("weight-kg")?.focus();
  }

  function forget(e: WeightEntry) {
    if (e.date !== date) return;
    setDate(first);
    setText(e.date === first ? "" : writeNumber(kgOn(first)));
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (kg !== null && (await act(saveWeight(view.day.date, date, kg)))) close();
  }

  function renderEntry(e: WeightEntry) {
    return (
      <EntryRow
        key={e.date}
        entry={e}
        isPicked={e.date === date}
        onEdit={edit}
        onGone={forget}
      />
    );
  }

  return (
    <Sheet title="Your weight" isTall={entries.length > 6} onClose={close}>
      <form className={body.entry} onSubmit={save}>
        <label className={body.field}>
          <span>Weight {labelOf(date)}</span>
          <input
            id="weight-kg"
            data-first
            inputMode="decimal"
            autoComplete="off"
            maxLength={6}
            value={text}
            onChange={type}
          />
          <i>kg</i>
        </label>
        <Button kind="main" type="submit" disabled={kg === null}>
          Save
        </Button>
      </form>
      {entries.length > 0 ? (
        <div>{entries.map(renderEntry)}</div>
      ) : (
        <span className={styles.muted}>One number a day, whenever you feel like it.</span>
      )}
    </Sheet>
  );
}
