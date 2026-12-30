import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import styles from "../screens/Setup.module.css";
import { Button } from "./Button";
import { ChipRow } from "./Chip";

interface Props {
  choices: string[];
  picked: string[];
  onChange: (l: string[]) => void;
}

export function HabitPicker({ choices, picked, onChange }: Props) {
  const [draft, setDraft] = useState("");
  const [seen, setSeen] = useState(picked);

  function flip(n: string) {
    function isOther(s: string) {
      return s !== n;
    }
    onChange(picked.includes(n) ? picked.filter(isOther) : [...picked, n]);
  }

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft(e.target.value);
  }

  function add(e: SyntheticEvent) {
    e.preventDefault();
    const n = draft.trim();
    if (n) {
      setSeen([...new Set([...seen, n])]);
      onChange([...new Set([...picked, n])]);
    }
    setDraft("");
  }

  return (
    <>
      <ChipRow
        label="Habits to keep up"
        names={[...new Set([...choices, ...seen])]}
        picked={picked}
        onPick={flip}
      />
      <form className={styles.add} onSubmit={add}>
        <input
          aria-label="Something of your own"
          placeholder="Something of your own"
          maxLength={60}
          value={draft}
          onChange={type}
        />
        <Button type="submit">Add</Button>
      </form>
    </>
  );
}
