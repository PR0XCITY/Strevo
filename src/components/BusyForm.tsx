import type { WeekDraft, Weekday } from "../api";
import styles from "./BusyForm.module.css";
import { ChipRow } from "./Chip";

const DAYS: Record<string, Weekday> = {
  Mon: "mon",
  Tue: "tue",
  Wed: "wed",
  Thu: "thu",
  Fri: "fri",
  Sat: "sat",
  Sun: "sun",
};

interface Props {
  week: WeekDraft;
  times: string[];
  onChange: (w: WeekDraft) => void;
}

export function BusyForm({ week: w, times, onChange }: Props) {
  function isBusy(n: string) {
    return w.busy.includes(DAYS[n] ?? "mon");
  }

  function flip(n: string) {
    const d = DAYS[n] ?? "mon";
    function isOther(x: Weekday) {
      return x !== d;
    }
    onChange({ ...w, busy: isBusy(n) ? w.busy.filter(isOther) : [...w.busy, d] });
  }

  function pickTime(n: string) {
    onChange({ ...w, freeFrom: n });
  }

  const names = Object.keys(DAYS);
  return (
    <div className={styles.form}>
      <div>
        <b>Busy days</b>
        <ChipRow label="Busy days" names={names} picked={names.filter(isBusy)} onPick={flip} />
      </div>
      {w.busy.length > 0 && (
        <div>
          <b>On those days, you're free from</b>
          <ChipRow
            label="On those days, you're free from"
            names={[...new Set([...times, w.freeFrom])].sort()}
            picked={w.freeFrom}
            onPick={pickTime}
          />
        </div>
      )}
    </div>
  );
}
