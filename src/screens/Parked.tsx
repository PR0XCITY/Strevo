import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { addIdea, dropIdea, type IdeaView } from "../api";
import { Button } from "../components/Button";
import { useDesk } from "../desk";
import styles from "./Parked.module.css";

function IdeaRow({ idea: i }: { idea: IdeaView }) {
  const { view, act } = useDesk();
  function drop() {
    void act(dropIdea(view.day.date, i.id));
  }
  return (
    <div className={styles.idea}>
      <span>
        <b>{i.name}</b>
        <span>{i.detail}</span>
      </span>
      <Button size="small" aria-label={`Drop ${i.name}`} onClick={drop}>
        Drop it
      </Button>
    </div>
  );
}

function renderIdea(i: IdeaView) {
  return <IdeaRow key={i.id} idea={i} />;
}

export function Parked() {
  const { view, act } = useDesk();
  const [draft, setDraft] = useState("");

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft(e.target.value);
  }

  async function park(e: SyntheticEvent) {
    e.preventDefault();
    if (draft.trim() && (await act(addIdea(view.day.date, draft)))) setDraft("");
  }

  return (
    <>
      <div>
        <h1>Good ideas, not now</h1>
        <div className={styles.lead}>{view.ideasLine}</div>
      </div>
      <form className={styles.form} onSubmit={park}>
        <input
          aria-label="New idea"
          placeholder="Got a new idea? Drop it here and go back to work"
          maxLength={200}
          value={draft}
          onChange={type}
        />
        <Button kind="primary" type="submit">
          Park it
        </Button>
      </form>
      <div className={styles.ideas}>{view.ideas.map(renderIdea)}</div>
      {!view.ideas.length && <div className={styles.lead}>Nothing parked yet.</div>}
    </>
  );
}
