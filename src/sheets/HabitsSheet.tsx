import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { countHabits, HabitRows } from "./HabitList";
import styles from "./sheets.module.css";

export function HabitsSheet() {
  const { view, close } = useDesk();
  return (
    <Sheet title="Your habits" isTall onClose={close}>
      <span className={styles.muted}>{countHabits(view.plan)}</span>
      <HabitRows from="habits" />
    </Sheet>
  );
}
