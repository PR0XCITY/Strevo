import { Head } from "../components/Head";
import { useDesk } from "../desk";
import { describeMonths, renderMonth } from "../screens/Timetable";
import styles from "./PhoneSemester.module.css";

export function PhoneSemester({ goTo }: { goTo: (id: string) => void }) {
  const { view } = useDesk();
  function openDay() {
    goTo("week");
  }
  return (
    <>
      <Head title="Your semester" line={describeMonths(view)} />
      <div className={styles.months}>{view.months.map(renderMonth)}</div>
      <button className={styles.link} onClick={openDay}>
        Open {view.day.label}
      </button>
    </>
  );
}
