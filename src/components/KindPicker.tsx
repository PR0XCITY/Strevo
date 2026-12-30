import { setKind, type DayKind } from "../api";
import { useDesk } from "../desk";
import { Chip } from "./Chip";
import styles from "./KindPicker.module.css";

const KINDS: { id: DayKind; name: string }[] = [
  { id: "busy", name: "Busy" },
  { id: "free", name: "Free" },
  { id: "light", name: "Light" },
];

interface ChipsProps {
  date: string;
  kind: DayKind;
  canChange: boolean;
  label: string;
  isStacked?: boolean;
}

export function KindChips({ date, kind, canChange, label, isStacked = false }: ChipsProps) {
  const { act } = useDesk();

  function renderKind(k: (typeof KINDS)[number]) {
    function pick() {
      if (k.id !== kind) void act(setKind(date, k.id));
    }
    return (
      <Chip key={k.id} name={k.name} isOn={k.id === kind} isDisabled={!canChange} onPick={pick} />
    );
  }

  return (
    <div className={isStacked ? styles.stack : styles.row} role="group" aria-label={label}>
      {KINDS.map(renderKind)}
    </div>
  );
}

export function KindPicker() {
  const { view } = useDesk();
  const k = view.kinds;
  if (!k) return null;
  return (
    <section className={styles.picker}>
      <h2>What kind of day is it?</h2>
      <KindChips
        date={view.day.date}
        kind={k.kind}
        canChange={k.canChange}
        label="What kind of day is it?"
      />
      <p>{k.line}</p>
    </section>
  );
}
