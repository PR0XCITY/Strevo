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
  minimize: "M0 5.5 H10",
  maximize: "M0.5 0.5 H9.5 V9.5 H0.5 Z",
  restore: "M0.5 2.5 H7.5 V9.5 H0.5 Z M2.5 2.5 V0.5 H9.5 V7.5 H7.5",
  close: "M0.5 0.5 L9.5 9.5 M9.5 0.5 L0.5 9.5",
};

function Icon({ name }: { name: keyof typeof ICONS }) {
  return (
    <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
      <path d={ICONS[name]} fill="none" stroke="currentColor" strokeWidth="1" />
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
