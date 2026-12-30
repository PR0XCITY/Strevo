import { useEffect, useState } from "react";
import {
  closeWindow,
  isDesktop,
  minimizeWindow,
  readMaximized,
  toggleMaximized,
} from "../window";
import styles from "./TitleBar.module.css";

const ICONS = {
  minimize: "M1 5h8",
  maximize: "M2 1h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H2a1 1 0 0 1-1-1V2a1 1 0 0 1 1-1Z",
  restore: "M1.8 3h4.4a.8.8 0 0 1 .8.8v4.4a.8.8 0 0 1-.8.8H1.8a.8.8 0 0 1-.8-.8V3.8a.8.8 0 0 1 .8-.8ZM3.4 1h4.8a.8.8 0 0 1 .8.8v4.8",
  close: "m1 1 8 8M9 1 1 9",
};

function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
      <path d={ICONS[name]} fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" />
    </svg>
  );
}

export function WindowButtons() {
  const [isMaximized, setMaximized] = useState(false);

  useEffect(function followSize() {
    if (!isDesktop) return;
    function read() {
      void readMaximized().then(setMaximized);
    }
    read();
    window.addEventListener("resize", read);
    return function stop() {
      window.removeEventListener("resize", read);
    };
  }, []);

  if (!isDesktop) return null;
  return (
    <div className={styles.buttons} role="group" aria-label="Window">
      <button
        type="button"
        className={styles.button}
        aria-label="Minimize window"
        onClick={minimizeWindow}
      >
        <Icon name="minimize" />
      </button>
      <button
        type="button"
        className={styles.button}
        aria-label={isMaximized ? "Restore window" : "Maximize window"}
        onClick={toggleMaximized}
      >
        <Icon name={isMaximized ? "restore" : "maximize"} />
      </button>
      <button
        type="button"
        className={`${styles.button} ${styles.close}`}
        aria-label="Close window"
        onClick={closeWindow}
      >
        <Icon name="close" />
      </button>
    </div>
  );
}
