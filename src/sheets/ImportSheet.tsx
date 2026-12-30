import { importFile } from "../api";
import { Button } from "../components/Button";
import { FileProblem } from "../components/FileProblem";
import { ImportPreview } from "../components/ImportPreview";
import { MadeForYou } from "../components/MadeForYou";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import { useFile } from "../file";
import styles from "./sheets.module.css";

function useImport() {
  const { view, act, close, say } = useDesk();
  const picked = useFile();

  async function bringIn() {
    if (await act(importFile(view.day.date, picked.parts))) {
      close();
      say("Imported. Your logs are still here.");
    }
  }

  return { picked, bringIn };
}

function describeFiles(hasFileHabits: boolean) {
  if (hasFileHabits) {
    return "A class pack changes only your classes, holidays and exams. A full file replaces your habits too. An export brings back your own data. Your logs are never removed.";
  }
  return "A timetable or a class pack changes how your days are planned and keeps everything you have. An export brings back your own data. Your logs are never removed.";
}

export function ImportSheet() {
  const { view, open, close } = useDesk();
  const { picked: p, bringIn } = useImport();

  function make() {
    open("made");
  }

  return (
    <Sheet
      title={view.hasProfile ? "Import a file" : "Add a timetable"}
      closeLabel="Cancel"
      width={500}
      onClose={close}
    >
      <p className={styles.muted}>{describeFiles(view.setup.hasFileHabits)}</p>
      {p.file && <ImportPreview preview={p.file} parts={p.parts} onParts={p.setParts} />}
      <FileProblem problem={p.problem} />
      <div className={styles.buttons}>
        {p.file && (
          <Button kind="main" disabled={p.isBusy} onClick={bringIn}>
            Import it
          </Button>
        )}
        <Button kind={p.file ? "soft" : "main"} disabled={p.isBusy} onClick={p.choose}>
          {p.file ? "Choose another" : "Choose file"}
        </Button>
        {!p.file && <Button onClick={make}>Make one from photos</Button>}
      </div>
    </Sheet>
  );
}

export function MadeSheet() {
  const { open } = useDesk();
  const { picked: p, bringIn } = useImport();

  function goBack() {
    open("import");
  }

  return (
    <Sheet title="Made for you" closeLabel="Back" width={500} onClose={goBack}>
      <div className={styles.form}>
        <MadeForYou picked={p} />
        {p.file && (
          <Button kind="main" isWide disabled={p.isBusy} onClick={bringIn}>
            Import it
          </Button>
        )}
      </div>
    </Sheet>
  );
}
