import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { ENJOY_IDEAS } from "../ideas";
import styles from "../screens/Setup.module.css";
import { Button } from "./Button";
import { ChipRow } from "./Chip";

interface Props {
  picked: string[];
  onChange: (l: string[]) => void;
}

export function EnjoyPicker({ picked, onChange }: Props) {
  const [draft, setDraft] = useState("");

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
    if (n) onChange([...new Set([...picked, n])]);
    setDraft("");
  }

  const names = [...new Set([...Object.keys(ENJOY_IDEAS), ...picked])];
  return (
    <>
      <ChipRow label="Things you enjoy" names={names} picked={picked} onPick={flip} />
      <form className={styles.add} onSubmit={add}>
        <input
          aria-label="Something else you enjoy"
          placeholder="Something else you enjoy"
          maxLength={60}
          value={draft}
          onChange={type}
        />
        <Button type="submit">Add</Button>
      </form>
    </>
  );
}
