import { useEffect, useState } from "react";
import { openPage, readDetails } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import styles from "./sheets.module.css";

export function FeedbackSheet() {
  const { open, say } = useDesk();
  const [details, setDetails] = useState("");

  useEffect(function read() {
    function skip() {
      setDetails("");
    }
    readDetails().then(setDetails, skip);
  }, []);

  function goBack() {
    open("settings");
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(details);
      say("Copied.");
    } catch (e) {
      say(errorText(e));
    }
  }

  async function write() {
    try {
      await openPage("feedback");
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <Sheet title="Send feedback" closeLabel="Back" width={500} onClose={goBack}>
      <div className={styles.section}>
        <span>
          <b>Write it on GitHub</b>
          <span>Opens in your browser. Everyone can read it there. Strevo adds nothing.</span>
        </span>
        <div>
          <Button onClick={write}>Open GitHub</Button>
        </div>
      </div>
      <div className={styles.section}>
        <span>
          <b>Something broke?</b>
          <span>These details help. Look at them, then paste them yourself if you want.</span>
        </span>
        <Button kind="plain" onClick={copy}>
          Copy details
        </Button>
      </div>
      <pre className={`${styles.code} ${styles.wrapped}`} tabIndex={0}>
        {details}
      </pre>
    </Sheet>
  );
}
