import { useEffect, useState } from "react";
import { exportPack, showPack, type Section } from "../api";
import { Button } from "../components/Button";
import { DateSections } from "../components/DateSections";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import styles from "./sheets.module.css";

export function PackSheet() {
  const { open, close, say } = useDesk();
  const [sections, setSections] = useState<Section[] | null>(null);
  const [error, setError] = useState("");

  useEffect(function look() {
    function fail(e: unknown) {
      setError(errorText(e));
    }
    showPack().then(setSections, fail);
  }, []);

  function goBack() {
    open("settings");
  }

  async function save() {
    try {
      const n = await exportPack();
      if (n === null) return;
      close();
      say(n ? `Saved as ${n}. Send it to your classmates.` : "Saved. Send it to your classmates.");
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <Sheet title="Class pack" closeLabel="Back" width={500} onClose={goBack}>
      <div className={styles.form}>
        <p className={styles.muted}>
          This is everything that goes in. No goals, habits, rewards, workouts, ideas, logs or
          names.
        </p>
        {error && <p role="alert">{error}</p>}
        {sections && <DateSections sections={sections} />}
        <Button kind="main" isWide disabled={!sections} onClick={save}>
          Save the pack
        </Button>
      </div>
    </Sheet>
  );
}
