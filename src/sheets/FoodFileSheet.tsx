import { useState, type ChangeEvent } from "react";
import {
  applyFood,
  checkFoodText,
  exportFoodText,
  pickFoodFile,
  readFoodFormat,
  readFoodText,
  type FoodChange,
} from "../api";
import { Button } from "../components/Button";
import { ChangeList } from "../components/ChangeList";
import { ChipRow } from "../components/Chip";
import { FileProblem } from "../components/FileProblem";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import { useFoodAct } from "../food";
import styles from "./FoodFileSheet.module.css";
import sheets from "./sheets.module.css";

const LOGS = [
  { name: "No logs", days: 0 },
  { name: "Last 7 days", days: 7 },
  { name: "Last 30 days", days: 30 },
];

function nameOf(x: { name: string }) {
  return x.name;
}

export function FoodFileSheet() {
  const { view, close, say } = useDesk();
  const change = useFoodAct();
  const [text, setText] = useState("");
  const [changes, setChanges] = useState<FoodChange[] | null>(null);
  const [problem, setProblem] = useState("");
  const [isBusy, setBusy] = useState(false);
  const [logs, setLogs] = useState("No logs");

  function type(e: ChangeEvent<HTMLTextAreaElement>) {
    setText(e.target.value);
    setProblem("");
  }

  async function read(p: Promise<{ changes: FoodChange[] } | null>) {
    setBusy(true);
    setProblem("");
    try {
      const r = await p;
      if (r) setChanges(r.changes);
    } catch (e) {
      setProblem(errorText(e));
    }
    setBusy(false);
  }

  function check() {
    void read(checkFoodText(text));
  }

  function choose() {
    void read(pickFoodFile());
  }

  function goBack() {
    setChanges(null);
  }

  async function save() {
    if (await change(applyFood(view.day.date), "Your food is updated")) close();
    else setChanges(null);
  }

  function daysOf() {
    for (const x of LOGS) if (x.name === logs) return x.days;
    return 0;
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(await readFoodText(daysOf()));
      say("Copied.");
    } catch (e) {
      say(errorText(e));
    }
  }

  async function saveFile() {
    try {
      const n = await exportFoodText(daysOf());
      if (n !== null) say(n ? `Saved as ${n}` : "Saved.");
    } catch (e) {
      say(errorText(e));
    }
  }

  async function copyFormat() {
    try {
      await navigator.clipboard.writeText(await readFoodFormat());
      say("Copied. Paste it into any chat.");
    } catch (e) {
      say(errorText(e));
    }
  }

  if (changes) {
    return (
      <Sheet key="look" title="What changes" closeLabel="Cancel" width={500} isTall={changes.length > 6} onClose={goBack}>
        {changes.length ? (
          <>
            <ChangeList changes={changes} />
            <Button kind="main" isWide onClick={save}>
              Save
            </Button>
          </>
        ) : (
          <p className={sheets.muted}>Everything in it is already here. Nothing changes.</p>
        )}
      </Sheet>
    );
  }

  return (
    <Sheet key="paste" title="Update with JSON" width={500} onClose={close}>
      <span className={sheets.muted}>
        Any part can be in it: foods, meals, targets, rules or logs. You see every change before it
        is saved.
      </span>
      <textarea
        className={styles.paste}
        aria-label="Your JSON"
        placeholder="Paste it here"
        spellCheck={false}
        autoCapitalize="none"
        value={text}
        onChange={type}
      />
      <div className={sheets.buttons}>
        <Button kind="main" disabled={!text.trim() || isBusy} onClick={check}>
          See the changes
        </Button>
        <Button disabled={isBusy} onClick={choose}>
          Choose a file
        </Button>
      </div>
      <FileProblem problem={problem} />
      <div className={styles.out}>
        <h2>Take it with you</h2>
        <span className={sheets.muted}>
          Your foods, meals, targets and rules. It goes straight back in.
        </span>
        <ChipRow label="Logs to add" names={LOGS.map(nameOf)} picked={logs} onPick={setLogs} />
        <div className={sheets.buttons}>
          <Button onClick={copy}>Copy as JSON</Button>
          <Button onClick={saveFile}>Save as a file</Button>
          <Button kind="plain" onClick={copyFormat}>
            Copy the format
          </Button>
        </div>
      </div>
    </Sheet>
  );
}
