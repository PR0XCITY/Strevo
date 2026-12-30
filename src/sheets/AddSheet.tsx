import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import {
  addGoal,
  addIdea,
  addTask,
  saveDeadline,
  saveWish,
  type DeadlineDraft,
  type When,
  type WishDraft,
} from "../api";
import { Button } from "../components/Button";
import { ChipRow } from "../components/Chip";
import { DeadlineFields } from "../components/DeadlineFields";
import { Sheet } from "../components/Sheet";
import { emptyWish, WishFields } from "../components/WishFields";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

const KINDS: Record<string, { hint: string; save: string }> = {
  Deadline: { hint: "", save: "Add deadline" },
  Task: { hint: "What do you want to do?", save: "Add to my plan" },
  Goal: { hint: "What are you aiming for?", save: "Add goal" },
  Reward: { hint: "What is it?", save: "Add to my shelf" },
  Idea: { hint: "What is the idea?", save: "Park it for later" },
};

function listWhens(hasProfile: boolean): Record<string, When> {
  return {
    "Every day": "every_day",
    [hasProfile ? "Class days" : "Busy days"]: "work_days",
    "Free days": "free_days",
    "Just this day": "just_this_day",
  };
}

const SIZES: Record<string, number> = {
  "10 ml, small": 10,
  "20 ml, normal": 20,
  "30 ml, big": 30,
};

export function AddReward() {
  const { bottle } = useDesk();
  return <AddSheet first="Reward" tier={bottle} />;
}

interface Props {
  first?: string;
  tier?: WishDraft["tier"];
}

export function AddSheet({ first = "Deadline", tier = "day" }: Props) {
  const { view, act, close } = useDesk();
  const [kind, setKind] = useState(first);
  const [name, setName] = useState("");
  const [when, setWhen] = useState("Every day");
  const [size, setSize] = useState("20 ml, normal");
  const form = view.deadlineForm;
  const [draft, setDraft] = useState<DeadlineDraft>({
    id: null,
    kind: form.kinds[0] ?? "",
    name: "",
    due: form.due,
    minutes: 120,
  });
  const [wish, setWish] = useState(emptyWish(tier));
  const date = view.day.date;
  const whens = listWhens(view.hasProfile);

  function changeWish(w: WishDraft) {
    setWish(w);
    setName(w.name);
  }

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  function send() {
    if (kind === "Deadline") return saveDeadline(date, { ...draft, name });
    if (kind === "Goal") return addGoal(date, name);
    if (kind === "Idea") return addIdea(date, name);
    if (kind === "Reward") return saveWish(date, { ...wish, name });
    return addTask(date, name, whens[when] ?? "every_day", SIZES[size] ?? 20);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (name.trim() && (await act(send()))) close();
  }

  return (
    <Sheet title="Put something on the shelf" closeLabel="Cancel" onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <ChipRow label="Kind" names={Object.keys(KINDS)} picked={kind} onPick={setKind} />
        <input
          data-first
          aria-label="Name"
          placeholder={kind === "Deadline" ? form.hint : KINDS[kind]?.hint}
          maxLength={200}
          value={name}
          onChange={type}
        />
        {kind === "Deadline" && <DeadlineFields draft={draft} onChange={setDraft} />}
        {kind === "Reward" && (
          <WishFields draft={{ ...wish, name }} enjoy={view.enjoy} onChange={changeWish} />
        )}
        {kind === "Task" && (
          <>
            <div className={styles.group}>
              <b>When</b>
              <ChipRow label="When" names={Object.keys(whens)} picked={when} onPick={setWhen} />
            </div>
            <div className={styles.group}>
              <b>How big</b>
              <ChipRow label="How big" names={Object.keys(SIZES)} picked={size} onPick={setSize} />
            </div>
          </>
        )}
        <Button kind="main" isWide type="submit" disabled={!name.trim()}>
          {KINDS[kind]?.save}
        </Button>
      </form>
    </Sheet>
  );
}
