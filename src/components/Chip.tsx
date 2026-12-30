import type { ReactNode } from "react";
import styles from "./Chip.module.css";

interface Props {
  name: string;
  isOn: boolean;
  isDisabled?: boolean;
  onPick: (name: string) => void;
}

export function Chip({ name, isOn, isDisabled, onPick }: Props) {
  function pick() {
    onPick(name);
  }
  return (
    <button type="button" className={styles.chip} aria-pressed={isOn} disabled={isDisabled} onClick={pick}>
      {name}
    </button>
  );
}

interface RowProps {
  label: string;
  names: readonly string[];
  picked: string | readonly string[];
  onPick: (name: string) => void;
  children?: ReactNode;
}

export function ChipRow({ label, names, picked, onPick, children }: RowProps) {
  function renderChip(n: string) {
    const on = typeof picked === "string" ? picked === n : picked.includes(n);
    return <Chip key={n} name={n} isOn={on} onPick={onPick} />;
  }
  return (
    <div className={styles.row} role="group" aria-label={label}>
      {names.map(renderChip)}
      {children}
    </div>
  );
}
