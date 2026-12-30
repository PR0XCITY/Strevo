import { togglePaper } from "../api";
import { useDesk } from "../desk";
import { Button } from "./Button";
import styles from "./ExamCard.module.css";

export function ExamCard() {
  const { view, act } = useDesk();
  const { exam, date } = view.day;
  if (!exam) return null;

  function flip() {
    void act(togglePaper(date));
  }

  return (
    <div className={styles.card}>
      <div>
        <b className={styles.name}>{exam.hasPaper ? exam.name : "No paper"}</b>
        <span>
          {exam.exam}
          {exam.slot && `, slot ${exam.slot}`}
        </span>
      </div>
      <Button onClick={flip}>
        {exam.hasPaper ? "No paper for this one" : "There is a paper"}
      </Button>
    </div>
  );
}
