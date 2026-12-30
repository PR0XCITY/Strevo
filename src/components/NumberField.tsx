import type { ChangeEvent } from "react";
import styles from "../sheets/BodySheets.module.css";

interface Props {
  name: string;
  unit: string;
  value: string;
  onChange: (s: string) => void;
}

export function NumberField({ name, unit, value, onChange }: Props) {
  function type(e: ChangeEvent<HTMLInputElement>) {
    onChange(e.target.value);
  }
  return (
    <label className={styles.field}>
      <span>{name}</span>
      <input
        aria-label={name}
        inputMode="decimal"
        autoComplete="off"
        maxLength={7}
        value={value}
        onChange={type}
      />
      <i>{unit}</i>
    </label>
  );
}
