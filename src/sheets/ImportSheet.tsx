import { useState } from "react";
import { importFile, pickFile, type Preview } from "../api";
import { Button } from "../components/Button";
import { ImportPreview, startingParts } from "../components/ImportPreview";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import styles from "./sheets.module.css";

export function ImportSheet() {
  const { view, act, close, say } = useDesk();
  const [file, setFile] = useState<Preview | null>(null);
  const [parts, setParts] = useState<Record<string, number>>({});
  const [error, setError] = useState("");

  async function choose() {
    try {
      const p = await pickFile();
      if (!p) return;
      setFile(p);
      setParts(p.kind === "profile" ? startingParts(p.series) : {});
      setError("");
    } catch (e) {
      setFile(null);
      setError(errorText(e));
    }
  }

  async function bringIn() {
    if (await act(importFile(view.day.date, parts))) {
      close();
      say("Imported. Your logs are still here.");
    }
  }

  return (
    <Sheet title="Import a file" closeLabel="Cancel" width={640} onClose={close}>
      <p className={styles.muted}>
        A profile replaces your timetable, exams and habits. An export brings back your own data.
        Your logs are never removed.
      </p>
      {file && <ImportPreview preview={file} parts={parts} onParts={setParts} />}
      {error && <p role="alert">{error}</p>}
      <div className={styles.buttons}>
        {file && (
          <Button kind="primary" onClick={bringIn}>
            Import it
          </Button>
        )}
        <Button kind={file ? "outline" : "primary"} onClick={choose}>
          {file ? "Choose another" : "Choose file"}
        </Button>
      </div>
    </Sheet>
  );
}
