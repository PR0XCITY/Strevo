import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { addGoal, addIdea, addTask, setEnjoy, type When } from "../api";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

const KINDS: Record<string, { hint: string; save: string }> = {
  Task: { hint: "What do you want to do?", save: "Add to my plan" },
  Goal: { hint: "What are you aiming for?", save: "Add goal" },
  Reward: { hint: "What would you enjoy?", save: "Add to things I enjoy" },
  Idea: { hint: "What is the idea?", save: "Park it for later" },
};

const WHENS: Record<string, When> = {
  "Every day": "every_day",
  "Class days": "work_days",
  "Free days": "free_days",
  "Just this day": "just_this_day",
};

const SIZES: Record<string, number> = {
  "10 ml, small": 10,
  "20 ml, normal": 20,
  "30 ml, big": 30,
};

export function AddSheet() {
  const { view, act, close } = useDesk();
  const [kind, setKind] = useState("Task");
  const [name, setName] = useState("");
  const [when, setWhen] = useState("Every day");
  const [size, setSize] = useState("20 ml, normal");
  const date = view.day.date;

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function send() {
    if (kind === "Goal") return addGoal(date, name);
    if (kind === "Idea") return addIdea(date, name);
    if (kind === "Reward") return setEnjoy(date, [...view.enjoy, name]);
    return addTask(date, name, WHENS[when] ?? "every_day", SIZES[size] ?? 20);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (name.trim() && (await act(send()))) close();
  }

  return (
    <Sheet title="Add something" closeLabel="Cancel" onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <ChipRow label="Kind" names={Object.keys(KINDS)} picked={kind} onPick={setKind} />
        <input
          data-first
          className={styles.name}
          aria-label="Name"
          placeholder={KINDS[kind]?.hint}
          maxLength={200}
          value={name}
          onChange={type}
        />
        {kind === "Task" && (
          <>
            <div className={styles.group}>
              <b>When</b>
              <ChipRow label="When" names={Object.keys(WHENS)} picked={when} onPick={setWhen} />
            </div>
            <div className={styles.group}>
              <b>How big</b>
              <ChipRow label="How big" names={Object.keys(SIZES)} picked={size} onPick={setSize} />
            </div>
          </>
        )}
        <Button kind="primary" size="large" type="submit" disabled={!name.trim()}>
          {KINDS[kind]?.save}
        </Button>
      </form>
    </Sheet>
  );
}
