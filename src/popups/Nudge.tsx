import { useEffect, useState } from "react";
import { answerNudge, loadNudge, type Popup } from "../api";
import { Bottle } from "../components/Bottle";
import { Button } from "../components/Button";
import styles from "./popups.module.css";
import { usePopup } from "./usePopup";

function start() {
  void answerNudge("start");
}

function later() {
  void answerNudge("later");
}

function open() {
  void answerNudge("open");
}

export function Nudge() {
  const [popup, setPopup] = useState<Popup | null>(null);
  const box = usePopup(popup !== null);

  useEffect(function load() {
    void loadNudge().then(setPopup);
  }, []);

  if (!popup) return null;
  const isTime = popup.kind === "time";
  return (
    <main ref={box} className={`${styles.box} ${styles.nudge}`} role="alert">
      <div className={styles.top}>
        <Bottle
          size="nudge"
          percent={isTime ? 100 : 0}
          label={isTime ? "Full bottle" : "Empty bottle"}
        />
        <div className={styles.words}>
          <h1>{popup.title}</h1>
          <p>{popup.text}</p>
        </div>
      </div>
      <div className={styles.buttons}>
        <Button kind="primary" onClick={isTime ? open : start}>
          {isTime ? "Open Strevo" : "Start"}
        </Button>
        {!isTime && <Button onClick={later}>In 30 min</Button>}
      </div>
    </main>
  );
}
