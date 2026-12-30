import { useEffect, useState } from "react";
import { loadPanel, openMain, type Glance } from "../api";
import { Button } from "../components/Button";
import { showColour } from "../colour";
import { errorText } from "../desk";
import { closeWindow } from "../window";
import styles from "./popups.module.css";
import { usePopup } from "./usePopup";

function renderLine(l: Glance["lines"][number], i: number) {
  return (
    <li key={i}>
      <span>{l.name}</span>
      {l.due && <b>{l.due}</b>}
    </li>
  );
}

function open() {
  void openMain();
}

export function Panel() {
  const [glance, setGlance] = useState<Glance | null>(null);
  const [error, setError] = useState("");
  const box = usePopup(glance !== null || error !== "");

  useEffect(function load() {
    function fail(e: unknown) {
      setError(errorText(e));
    }
    function show(g: Glance) {
      showColour(g.colour);
      setGlance(g);
    }
    loadPanel().then(show, fail);
  }, []);

  useEffect(function closeOnEscape() {
    function press(e: KeyboardEvent) {
      if (e.key === "Escape") void closeWindow();
    }
    window.addEventListener("keydown", press);
    return function stop() {
      window.removeEventListener("keydown", press);
    };
  }, []);

  if (!glance && !error) return null;
  const g = glance;
  let note = error;
  if (g && !g.isReady) note = "Open Strevo to set it up.";
  else if (g?.isFull) note = "Full. Tonight is yours.";
  else if (g && g.lines.length === 0) note = "Nothing planned today.";
  return (
    <main ref={box} className={`${styles.box} ${styles.panel}`} aria-label="Today">
      <div className={styles.head}>
        <h1>Today</h1>
        {g?.isReady && (
          <span>
            {g.poured} of {g.total} ml
          </span>
        )}
      </div>
      {note ? <p>{note}</p> : <ul>{g?.lines.map(renderLine)}</ul>}
      {!note && g !== null && g.more > 0 && <p>and {g.more} more</p>}
      {g?.isReady && g.inbox && <p className={styles.inbox}>{g.inbox}</p>}
      <Button kind="main" isWide onClick={open}>Open Strevo</Button>
    </main>
  );
}
