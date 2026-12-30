import { useState, type ChangeEvent, type SyntheticEvent } from "react";
import { setEnjoy } from "../api";
import { Button } from "../components/Button";
import { Sheet } from "../components/Sheet";
import { useDesk } from "../desk";
import styles from "./sheets.module.css";

export function EnjoySheet() {
  const { view, act, close } = useDesk();
  const [name, setName] = useState("");

  function type(e: ChangeEvent<HTMLInputElement>) {
    setName(e.target.value);
  }

  async function save(e: SyntheticEvent) {
    e.preventDefault();
    if (await act(setEnjoy(view.day.date, [...view.enjoy, name]))) close();
  }

  return (
    <Sheet title="Something you enjoy" closeLabel="Cancel" onClose={close}>
      <form className={styles.form} onSubmit={save}>
        <input
          data-first
          className={styles.name}
          aria-label="Name"
          placeholder="What would you enjoy?"
          maxLength={200}
          value={name}
          onChange={type}
        />
        <Button kind="primary" size="large" type="submit" disabled={!name.trim()}>
          Add to things I enjoy
        </Button>
      </form>
    </Sheet>
  );
}
