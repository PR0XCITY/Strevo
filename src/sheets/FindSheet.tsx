import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { addFind, openFindLink, type DeadlineDraft, type FindView } from "../api";
import { Button } from "../components/Button";
import { DeadlineFields } from "../components/DeadlineFields";
import { Sheet } from "../components/Sheet";
import { errorText, useDesk } from "../desk";
import styles from "./sheets.module.css";

export function FindSheet({ find: f }: { find: FindView }) {
  const { view, act, close, say } = useDesk();
  const [draft, setDraft] = useState<DeadlineDraft>({
    id: null,
    kind: f.kind,
    name: f.title,
    due: f.due,
    minutes: f.minutes,
  });

  function type(e: ChangeEvent<HTMLInputElement>) {
    setDraft({ ...draft, name: e.target.value });
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (!(await act(addFind(view.day.date, f.id, draft)))) return;
    close();
    say(`In your plan: ${draft.name}`);
  }

  return (
    <Sheet title="Add to my plan" closeLabel="Cancel" onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <input
          data-first
          aria-label="Name"
          maxLength={200}
          value={draft.name}
          onChange={type}
        />
        <DeadlineFields draft={draft} onChange={setDraft} />
        <Button kind="main" isWide type="submit" disabled={!draft.name.trim()}>
          Add to my plan
        </Button>
      </form>
    </Sheet>
  );
}

export function LinkSheet({ find: f }: { find: FindView }) {
  const { close, say } = useDesk();

  async function visit() {
    try {
      await openFindLink(f.id);
      close();
    } catch (e) {
      say(errorText(e));
    }
  }

  return (
    <Sheet title="Open this address?" closeLabel="Cancel" onClose={close}>
      <p className={styles.link}>{f.link}</p>
      <span className={styles.muted}>
        It opens in your browser. Strevo has not checked the page.
      </span>
      <div className={styles.buttons}>
        <Button kind="main" onClick={visit}>
          Open it
        </Button>
        <Button data-first onClick={close}>
          Not now
        </Button>
      </div>
    </Sheet>
  );
}
