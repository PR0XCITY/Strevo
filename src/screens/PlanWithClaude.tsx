import { useState } from "react";
import { readConnections } from "../api";
import { Button } from "../components/Button";
import styles from "../sheets/sheets.module.css";
import { errorText, useDesk } from "../desk";

const QUESTION =
  "Read my workouts in Strevo with get_workouts. Suggest my next week from what I logged, keep the lock and the list of what to keep off, and leave it in Strevo with propose_workout_week.";

export function PlanWithClaude({ hasEdit = false }: { hasEdit?: boolean }) {
  const { view, open, say } = useDesk();
  const [isBusy, setBusy] = useState(false);

  function look() {
    open("suggestion");
  }

  function edit() {
    open("workout");
  }

  async function ask() {
    setBusy(true);
    try {
      const c = await readConnections();
      if (!c.claude?.isOn) {
        open("claude");
        return;
      }
      await navigator.clipboard.writeText(QUESTION);
      say("Question copied. Paste it into Claude.");
    } catch (e) {
      say(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  const s = view.suggestion;
  return (
    <>
      <h2>Plan with Claude</h2>
      <p>
        {s
          ? "Claude left a week for you. Nothing changes until you accept it."
          : "Claude reads your logs and suggests a week. Nothing changes until you accept it."}
      </p>
      <div className={styles.buttons}>
        {s ? (
          <Button onClick={look}>See the week</Button>
        ) : (
          <Button disabled={isBusy} onClick={ask}>
            Suggest next week
          </Button>
        )}
        {hasEdit && (
          <Button kind="plain" onClick={edit}>
            Change my plan
          </Button>
        )}
      </div>
    </>
  );
}
